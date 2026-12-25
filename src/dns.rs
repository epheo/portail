//! The data plane's backend names to addresses, and what DNS last said of
//! each.
//!
//! getaddrinfo(3) walks the search list of resolv.conf by itself and reports
//! one error for the whole walk. A Service's name takes three to four steps of
//! it, so that error may be another step's: a timeout on the Service, then "no
//! such name" for the bare name. Here each step is asked alone, as an absolute
//! name, and the one that answered is remembered: only its word empties a
//! backend.
//!
//! The error codes are those of `hosts: files dns`, the image's: a module such
//! as myhostname after dns turns each failure into "no such name".

use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, CString};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};

use crate::logging::warn;
use crate::metrics::METRICS;

/// Why a name has no address. The two are not one: the first empties a
/// backend, the second says nothing of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LookupError {
    /// DNS answered: no such name, or no address under it.
    NoAddress(String),
    /// DNS did not answer: a timeout, SERVFAIL, no server reached.
    NoAnswer(String),
}

impl std::fmt::Display for LookupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoAddress(why) | Self::NoAnswer(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for LookupError {}

/// A name's addresses, never none, with port 0, and the step of the search
/// list that has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Found {
    step: String,
    addrs: Vec<SocketAddr>,
}

/// Resolve `name` to every address it has: one per ready pod of a headless
/// Service, a ClusterIP Service's VIP. A name `last` found is asked for
/// where it was, nowhere else.
pub(crate) fn lookup(name: &str, last: Option<&Found>) -> Result<Found, LookupError> {
    if let Ok(ip) = name.parse::<IpAddr>() {
        return Ok(Found {
            step: name.to_string(),
            addrs: vec![SocketAddr::new(ip, 0)],
        });
    }
    let read = |path| std::fs::read_to_string(path).unwrap_or_default();
    let steps = if in_hosts(&read("/etc/hosts"), name) {
        // The hosts file has no absolute names.
        vec![name.to_string()]
    } else {
        steps(&read("/etc/resolv.conf"), name)
    };
    walk(&steps, last, getaddrinfo)
}

fn in_hosts(hosts: &str, name: &str) -> bool {
    hosts
        .lines()
        .map(|line| line.split('#').next().unwrap_or_default())
        .flat_map(|line| line.split_whitespace().skip(1))
        .any(|host| host.eq_ignore_ascii_case(name))
}

/// The absolute names `name` stands for under `resolv_conf`, in the order
/// resolv.conf(5) has them asked.
fn steps(resolv_conf: &str, name: &str) -> Vec<String> {
    if name.ends_with('.') {
        return vec![name.to_string()];
    }
    let (mut search, mut ndots) = (Vec::new(), 1);
    for line in resolv_conf.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            // The last of either counts.
            Some("search" | "domain") => search = words.collect(),
            Some("options") => {
                for option in words {
                    if let Some(n) = option.strip_prefix("ndots:") {
                        ndots = n.parse().unwrap_or(ndots);
                    }
                }
            }
            _ => {}
        }
    }
    let mut steps: Vec<String> = search
        .iter()
        .map(|suffix| suffix.trim_matches('.'))
        .filter(|suffix| !suffix.is_empty())
        .map(|suffix| format!("{name}.{suffix}."))
        .collect();
    let bare = format!("{name}.");
    if name.matches('.').count() >= ndots {
        steps.insert(0, bare);
    } else {
        steps.push(bare);
    }
    steps
}

type GaiError = (libc::c_int, String);

/// The first of `steps` that has addresses, or where `last` was found.
fn walk(
    steps: &[String],
    last: Option<&Found>,
    query: impl Fn(&str, libc::c_int) -> Result<Vec<SocketAddr>, GaiError>,
) -> Result<Found, LookupError> {
    // A step the list no longer has is no place to look.
    if let Some(last) = last.filter(|last| steps.contains(&last.step)) {
        return ask(&last.step, &last.addrs, &query);
    }
    let mut none = LookupError::NoAddress("no name to ask for".to_string());
    for step in steps {
        match ask(step, &[], &query) {
            Ok(found) => return Ok(found),
            // One without an answer may be where the name is.
            Err(why) if !matches!(none, LookupError::NoAnswer(_)) => none = why,
            Err(_) => {}
        }
    }
    Err(none)
}

/// The addresses of absolute name `step`, which had `had`. An answer for one
/// family only, when the other's is wanted and does not come, is no answer.
fn ask(
    step: &str,
    had: &[SocketAddr],
    query: impl Fn(&str, libc::c_int) -> Result<Vec<SocketAddr>, GaiError>,
) -> Result<Found, LookupError> {
    let why = |why: &str| format!("{step} {why}");
    let mut addrs = match query(step, libc::AF_UNSPEC) {
        Ok(addrs) => addrs,
        // Said too when one family has no address and the other's query failed.
        Err((libc::EAI_NODATA, _)) => Vec::new(),
        Err((libc::EAI_NONAME, e)) => return Err(LookupError::NoAddress(why(&e))),
        Err((_, e)) => return Err(LookupError::NoAnswer(why(&e))),
    };
    let nothing = addrs.is_empty();
    let families: [(libc::c_int, fn(&SocketAddr) -> bool); 2] = [
        (libc::AF_INET, SocketAddr::is_ipv4),
        (libc::AF_INET6, SocketAddr::is_ipv6),
    ];
    for (family, of_family) in families {
        if addrs.iter().any(of_family) || !(nothing || had.iter().any(of_family)) {
            continue;
        }
        match query(step, family) {
            Ok(more) => addrs.extend(more),
            Err((libc::EAI_NODATA | libc::EAI_NONAME, _)) => {}
            Err((_, e)) => return Err(LookupError::NoAnswer(why(&e))),
        }
    }
    if addrs.is_empty() {
        return Err(LookupError::NoAddress(why("has no address")));
    }
    let mut seen = HashSet::new();
    addrs.retain(|addr| seen.insert(*addr));
    Ok(Found {
        step: step.to_string(),
        addrs,
    })
}

/// getaddrinfo(3) itself: std's `ToSocketAddrs` does not give its error code.
/// Addresses come with port 0.
fn getaddrinfo(name: &str, family: libc::c_int) -> Result<Vec<SocketAddr>, GaiError> {
    let Ok(host) = CString::new(name) else {
        return Err((libc::EAI_NONAME, "has a NUL".to_string()));
    };
    // SAFETY: addrinfo is plain data, valid as zeroes: null pointers.
    let mut hints: libc::addrinfo = unsafe { std::mem::zeroed() };
    hints.ai_family = family;
    // One entry per address, not one per socket type.
    hints.ai_socktype = libc::SOCK_STREAM;
    let mut list = std::ptr::null_mut();
    // SAFETY: `host` and `hints` outlive the call, `list` is written by it.
    let code = unsafe { libc::getaddrinfo(host.as_ptr(), std::ptr::null(), &hints, &mut list) };
    if code == libc::EAI_SYSTEM {
        return Err((code, std::io::Error::last_os_error().to_string()));
    }
    if code != 0 {
        // SAFETY: a static string for every code.
        let why = unsafe { CStr::from_ptr(libc::gai_strerror(code)) };
        return Err((code, why.to_string_lossy().into_owned()));
    }
    let mut addrs = Vec::new();
    let mut next = list;
    // SAFETY: a success leaves a list of valid entries ended by null, each
    // `ai_addr` of its `ai_family`, freed once, after its last use.
    unsafe {
        while let Some(entry) = next.as_ref() {
            match entry.ai_family {
                libc::AF_INET => {
                    let sa = &*entry.ai_addr.cast::<libc::sockaddr_in>();
                    let ip = Ipv4Addr::from(u32::from_be(sa.sin_addr.s_addr));
                    addrs.push(SocketAddr::from((ip, 0)));
                }
                libc::AF_INET6 => {
                    let sa = &*entry.ai_addr.cast::<libc::sockaddr_in6>();
                    let ip = Ipv6Addr::from(sa.sin6_addr.s6_addr);
                    addrs.push(SocketAddrV6::new(ip, 0, 0, sa.sin6_scope_id).into());
                }
                _ => {}
            }
            next = entry.ai_next;
        }
        libc::freeaddrinfo(list);
    }
    Ok(addrs)
}

/// What DNS last said of every name a table was built from. A name that gets
/// no answer stays where it was found, however long: pods outlive their DNS
/// server's restart.
#[derive(Debug, Clone, Default)]
pub struct Answers(HashMap<String, Result<Found, LookupError>>);

impl Answers {
    fn found(&self, name: &str) -> Option<&Found> {
        self.0.get(name)?.as_ref().ok()
    }

    /// `name`'s addresses for `port`, looked up once per name.
    pub(crate) fn ask(
        &mut self,
        last: &Answers,
        name: &str,
        port: u16,
        lookup: impl Fn(&str, Option<&Found>) -> Result<Found, LookupError>,
    ) -> Result<Vec<SocketAddr>, LookupError> {
        if !self.0.contains_key(name) {
            let was = last.found(name);
            let mut said = lookup(name, was);
            if let Err(LookupError::NoAnswer(why)) = &said {
                METRICS.dns_lookup_failures_total.inc();
                if let Some(was) = was {
                    warn!(
                        "No DNS answer for backend {}, its last {} address(es) kept: {}",
                        name,
                        was.addrs.len(),
                        why
                    );
                    said = Ok(was.clone());
                }
            }
            self.0.insert(name.to_string(), said);
        }
        self.get(name, port)
    }

    /// `name`'s addresses for `port`, as last answered.
    pub(crate) fn get(&self, name: &str, port: u16) -> Result<Vec<SocketAddr>, LookupError> {
        let at = |addr: &SocketAddr| {
            let mut addr = *addr;
            addr.set_port(port);
            addr
        };
        match self.0.get(name) {
            Some(Ok(found)) => Ok(found.addrs.iter().map(at).collect()),
            Some(Err(why)) => Err(why.clone()),
            None => Err(LookupError::NoAnswer(format!("{name} was never asked for"))),
        }
    }

    /// Every name asked for again.
    pub(crate) fn again(
        &self,
        lookup: impl Fn(&str, Option<&Found>) -> Result<Found, LookupError>,
    ) -> Answers {
        let mut now = Answers::default();
        for name in self.0.keys() {
            // Its error is kept, for a build to report.
            let _ = now.ask(self, name, 0, &lookup);
        }
        now
    }

    /// Whether each name has the same set of addresses: a resolver that
    /// only reorders its records changes nothing.
    pub(crate) fn same_sets(&self, other: &Answers) -> bool {
        let set = |answers: &Answers, name: &str| -> HashSet<SocketAddr> {
            let found = answers.found(name);
            found.map_or_else(HashSet::new, |f| f.addrs.iter().copied().collect())
        };
        self.0.len() == other.0.len()
            && self
                .0
                .keys()
                .all(|name| other.0.contains_key(name) && set(self, name) == set(other, name))
    }
}

/// Lookups for tests: `10.0.0.i` for each `i`.
#[cfg(test)]
pub(crate) fn at(ips: &[u8]) -> Result<Found, LookupError> {
    if ips.is_empty() {
        return Err(LookupError::NoAddress("NXDOMAIN".into()));
    }
    Ok(Found {
        step: "a.svc.cluster.local.".into(),
        addrs: ips.iter().map(|&i| ([10, 0, 0, i], 0).into()).collect(),
    })
}

/// A lookup during an outage.
#[cfg(test)]
pub(crate) fn down(_: &str, _: Option<&Found>) -> Result<Found, LookupError> {
    Err(LookupError::NoAnswer("SERVFAIL".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const POD: &str = "search ns.svc.cluster.local svc.cluster.local cluster.local\n\
                       nameserver 10.96.0.10\noptions ndots:5\n";
    const NAME: &str = "web.prod.svc";
    const CLUSTER: &str = "web.prod.svc.cluster.local.";
    const BARE: &str = "web.prod.svc.";

    const V4: &str = "10.0.0.7:0";
    const V6: &str = "[fd00::7]:0";

    type Said = Result<Vec<SocketAddr>, GaiError>;

    fn addrs(of: &[&str]) -> Vec<SocketAddr> {
        of.iter().map(|a| a.parse().unwrap()).collect()
    }

    fn err(code: libc::c_int) -> Said {
        Err((code, String::new()))
    }

    /// `NAME` walked in a pod, DNS saying `says(step, family)`.
    fn walked(
        last: Option<&Found>,
        says: impl Fn(&str, libc::c_int) -> Said,
    ) -> Result<Vec<SocketAddr>, LookupError> {
        walk(&steps(POD, NAME), last, says).map(|found| found.addrs)
    }

    fn was(of: &[&str]) -> Found {
        Found {
            step: CLUSTER.into(),
            addrs: addrs(of),
        }
    }

    fn gone(said: Result<Vec<SocketAddr>, LookupError>) -> bool {
        matches!(said, Err(LookupError::NoAddress(_)))
    }

    fn unanswered(said: Result<Vec<SocketAddr>, LookupError>) -> bool {
        matches!(said, Err(LookupError::NoAnswer(_)))
    }

    #[test]
    fn a_name_is_asked_for_in_resolv_confs_order() {
        assert_eq!(
            steps(POD, NAME),
            [
                "web.prod.svc.ns.svc.cluster.local.",
                "web.prod.svc.svc.cluster.local.",
                CLUSTER,
                BARE
            ]
        );
        // As many dots as ndots: the bare name first.
        assert_eq!(
            steps(
                "domain old\nsearch corp. .\noptions rotate ndots:2 timeout:1",
                NAME
            ),
            [BARE, "web.prod.svc.corp."]
        );
        assert_eq!(steps("", "host"), ["host."]);
        assert_eq!(steps(POD, "api.example.org."), ["api.example.org."]);
    }

    #[test]
    fn a_hosts_file_name_is_told_from_its_comments() {
        let hosts = "127.0.0.1 localhost\n10.0.0.1\tDb.prod db # not web.prod\n#10.0.0.2 old\n";
        for name in ["localhost", "db.prod", "db"] {
            assert!(in_hosts(hosts, name), "{name}");
        }
        for name in ["web.prod", "old", "10.0.0.1"] {
            assert!(!in_hosts(hosts, name), "{name}");
        }
    }

    #[test]
    fn a_name_is_found_past_the_steps_without_it() {
        let found = walk(&steps(POD, NAME), None, |step, _| match step {
            CLUSTER => Ok(addrs(&[V4, V4])),
            _ => err(libc::EAI_NONAME),
        });
        assert_eq!(found, Ok(was(&[V4])));
    }

    /// A failed step does not hide the name in a later one, and leaves a
    /// name found nowhere unknown.
    #[test]
    fn a_first_walk_goes_past_a_step_without_an_answer() {
        let first_fails = |found: &'static [&str]| {
            walked(None, move |step, _| match step {
                CLUSTER if !found.is_empty() => Ok(addrs(found)),
                "web.prod.svc.ns.svc.cluster.local." => err(libc::EAI_AGAIN),
                _ => err(libc::EAI_NONAME),
            })
        };
        assert_eq!(first_fails(&[V4]), Ok(addrs(&[V4])));
        assert!(unanswered(first_fails(&[])));
        assert!(gone(walked(None, |_, _| err(libc::EAI_NONAME))));
    }

    /// What getaddrinfo's own walk got wrong, both ways: the bare name's
    /// "no such name" after the Service's timeout, and the bare name's
    /// timeout after the Service's "no such name".
    #[test]
    fn only_the_step_that_had_a_name_speaks_for_it() {
        let was = was(&[V4]);
        let cluster = |code| {
            walked(Some(&was), move |step, _| {
                assert_eq!(step, CLUSTER, "no other step is asked");
                err(code)
            })
        };
        for code in [libc::EAI_AGAIN, libc::EAI_FAIL, libc::EAI_SYSTEM] {
            assert!(unanswered(cluster(code)), "{code}");
        }
        assert!(gone(cluster(libc::EAI_NONAME)));
        assert!(gone(cluster(libc::EAI_NODATA)));
    }

    #[test]
    fn a_step_the_list_lost_is_not_asked() {
        let last = Found {
            step: "web.prod.svc.old.".into(),
            addrs: addrs(&[V4]),
        };
        let said = walked(Some(&last), |step, _| match step {
            CLUSTER => Ok(addrs(&[V6])),
            _ => err(libc::EAI_NONAME),
        });
        assert_eq!(said, Ok(addrs(&[V6])));
    }

    /// glibc says "no data" when one family has none and the other's query
    /// failed, and gives one family's addresses when the other's failed.
    #[test]
    fn half_an_answer_is_none() {
        let families = |both: Said, v4: Said, v6: Said| {
            move |_: &str, family| match family {
                libc::AF_UNSPEC => both.clone(),
                libc::AF_INET => v4.clone(),
                _ => v6.clone(),
            }
        };
        let (again, nodata) = (err(libc::EAI_AGAIN), err(libc::EAI_NODATA));
        let v4: Said = Ok(addrs(&[V4]));
        let only_v4 = Ok(addrs(&[V4]));
        let single = was(&[V4]);
        let dual = was(&[V4, V6]);

        let v4_failed = families(nodata.clone(), again.clone(), nodata.clone());
        assert!(unanswered(walked(Some(&single), v4_failed)));

        let v6_failed = families(v4.clone(), v4.clone(), again);
        assert!(unanswered(walked(Some(&dual), &v6_failed)));
        // One never seen is not waited for.
        assert_eq!(walked(Some(&single), v6_failed), only_v4);

        // Its last address gone, by DNS's own word.
        let v6_gone = families(v4.clone(), v4, nodata);
        assert_eq!(walked(Some(&dual), v6_gone), only_v4);
    }

    /// The real resolver, asked for nothing past the hosts file.
    #[test]
    fn an_ip_literal_and_a_hosts_file_name_need_no_dns() {
        for ip in ["192.168.1.1", "fd00::1"] {
            let found = lookup(ip, None).unwrap();
            assert_eq!(found.addrs, [SocketAddr::new(ip.parse().unwrap(), 0)]);
            assert_eq!(lookup(ip, Some(&found)), Ok(found));
        }
        let found = lookup("localhost", None).unwrap();
        assert!(
            found.addrs.iter().all(|a| a.ip().is_loopback()),
            "{found:?}"
        );
        assert_eq!(lookup("localhost", Some(&found)), Ok(found));
    }

    fn answers(names: &[(&str, &[u8])]) -> Answers {
        Answers(
            names
                .iter()
                .map(|(name, ips)| (name.to_string(), at(ips)))
                .collect(),
        )
    }

    #[test]
    fn only_a_dns_answer_empties_a_name() {
        let last = answers(&[("a.svc", &[1, 2])]);
        assert!(last.again(down).same_sets(&last));
        // Kept again from what was kept: an outage longer than one refresh.
        assert!(last.again(down).again(down).same_sets(&last));
        let empty = answers(&[("a.svc", &[])]);
        assert!(last.again(|_, _| at(&[])).same_sets(&empty));
    }

    #[test]
    fn a_name_never_answered_has_no_address_to_keep() {
        let mut now = Answers::default();
        let said = now.ask(&Answers::default(), "a.svc", 80, down);
        assert_eq!(said, Err(LookupError::NoAnswer("SERVFAIL".into())));
        // Still asked for by the next refresh.
        let found = answers(&[("a.svc", &[1])]);
        assert!(now.again(|_, _| at(&[1])).same_sets(&found));
    }

    #[test]
    fn a_name_is_asked_once_and_answers_for_every_port() {
        let calls = std::cell::Cell::new(0);
        let (mut now, last) = (Answers::default(), Answers::default());
        for port in [80, 8080] {
            let said = now.ask(&last, "a.svc", port, |_, _| {
                calls.set(calls.get() + 1);
                at(&[1])
            });
            assert_eq!(said, Ok(vec![([10, 0, 0, 1], port).into()]));
        }
        assert_eq!(calls.get(), 1);
    }

    /// Two Services that swap their pods' addresses: the same addresses
    /// overall, under other names.
    #[test]
    fn sets_are_compared_name_by_name_whatever_their_order() {
        let was = answers(&[("a.svc", &[1, 2]), ("b.svc", &[3])]);
        assert!(was.same_sets(&answers(&[("b.svc", &[3]), ("a.svc", &[2, 1])])));
        assert!(!was.same_sets(&answers(&[("a.svc", &[3]), ("b.svc", &[1, 2])])));
        assert!(!was.same_sets(&answers(&[("a.svc", &[1]), ("b.svc", &[3])])));
        assert!(!was.same_sets(&answers(&[("a.svc", &[1, 2])])));
    }
}
