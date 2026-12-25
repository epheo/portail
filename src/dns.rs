//! The data plane's backend names to addresses, and what DNS last said of
//! each.
//!
//! getaddrinfo(3) walks the search list of resolv.conf by itself and reports
//! one error for the whole walk. A Service's name takes three to four steps of
//! it, so that error may be another step's: a timeout on the Service, then "no
//! such name" for the bare name. Here each step is asked alone, as an absolute
//! name, and the one that has the name is remembered: only its word empties a
//! backend.
//!
//! resolv.conf is read as glibc reads it, but for LOCALDOMAIN, RES_OPTIONS and
//! a search list left to the hostname's domain, none of them a pod's.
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
/// Service, a ClusterIP Service's VIP. `last` is where it was found.
pub(crate) fn lookup(name: &str, last: Option<&Found>) -> Result<Found, LookupError> {
    // A comment in another encoding must not hide the file.
    let read = |path| {
        let bytes = std::fs::read(path).unwrap_or_default();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let (hosts, resolv_conf) = (read("/etc/hosts"), read("/etc/resolv.conf"));
    lookup_in(name, last, &hosts, &resolv_conf, getaddrinfo)
}

fn lookup_in(
    name: &str,
    last: Option<&Found>,
    hosts: &str,
    resolv_conf: &str,
    query: impl Fn(&str, libc::c_int) -> Result<Vec<SocketAddr>, GaiError>,
) -> Result<Found, LookupError> {
    if let Ok(ip) = name.parse::<IpAddr>() {
        return Ok(Found {
            step: name.to_string(),
            addrs: vec![SocketAddr::new(ip, 0)],
        });
    }
    if in_hosts(hosts, name) {
        // The hosts file has no absolute names.
        return ask(name, &[], &query);
    }
    let steps = steps(resolv_conf, name);
    let was = last.and_then(|last| Some((last, steps.iter().position(|s| *s == last.step)?)));
    match was {
        Some((last, at)) => {
            let found = ask(&last.step, &last.addrs, &query)?;
            // A wildcard domain late in the list answers for a Service that
            // is missing: the Service has its name back once it answers.
            let earlier = steps[..at].iter().find_map(|s| ask(s, &[], &query).ok());
            Ok(earlier.unwrap_or(found))
        }
        None => walk(&steps, &query),
    }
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
        // A keyword counts at the start of its line only.
        let Some((keyword, rest)) = line.split_once([' ', '\t']) else {
            continue;
        };
        let mut words = rest.split_whitespace().peekable();
        match keyword {
            // The last of either counts.
            "search" if words.peek().is_some() => search = words.collect(),
            "domain" if words.peek().is_some() => search = words.take(1).collect(),
            "options" => {
                for n in words.filter_map(|option| option.strip_prefix("ndots:")) {
                    let digits = n.split(|c: char| !c.is_ascii_digit()).next();
                    // 15: RES_MAXNDOTS.
                    ndots = digits.unwrap_or_default().parse().unwrap_or(0).min(15);
                }
            }
            _ => {}
        }
    }
    let bare = format!("{name}.");
    let mut steps: Vec<String> = search
        .iter()
        .map(|suffix| match suffix.trim_matches('.') {
            "" => bare.clone(),
            suffix => format!("{bare}{suffix}."),
        })
        .collect();
    if name.matches('.').count() >= ndots {
        steps.insert(0, bare);
    } else {
        steps.push(bare);
    }
    let mut seen = HashSet::new();
    steps.retain(|step| seen.insert(step.clone()));
    steps
}

type GaiError = (libc::c_int, String);

/// The first of `steps` that has addresses. After one without an answer only
/// the bare name is asked, as getaddrinfo does after a timeout: four steps of a
/// silent server cost four of them, and an external name is a bare one.
fn walk(
    steps: &[String],
    query: impl Fn(&str, libc::c_int) -> Result<Vec<SocketAddr>, GaiError>,
) -> Result<Found, LookupError> {
    let mut none = LookupError::NoAddress("no name to ask for".to_string());
    for (at, step) in steps.iter().enumerate() {
        match ask(step, &[], &query) {
            Err(why @ LookupError::NoAddress(_)) => none = why,
            Err(why @ LookupError::NoAnswer(_)) => {
                // The one that every other starts with.
                let bare = steps[at + 1..]
                    .iter()
                    .find(|bare| step.starts_with(bare.as_str()));
                return bare.and_then(|bare| ask(bare, &[], &query).ok()).ok_or(why);
            }
            found => return found,
        }
    }
    Err(none)
}

/// The addresses of `step`, which had `had`. A family that gets no answer
/// keeps the addresses it had.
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
    let mut unanswered = None;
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
            Err((_, e)) => {
                addrs.extend(had.iter().filter(|addr| of_family(addr)));
                unanswered = Some(LookupError::NoAnswer(why(&e)));
            }
        }
    }
    if addrs.is_empty() {
        return Err(unanswered.unwrap_or_else(|| LookupError::NoAddress(why("has no address"))));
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
            let sa = entry.ai_addr;
            if entry.ai_family == libc::AF_INET {
                if let Some(sa) = sa.cast::<libc::sockaddr_in>().as_ref() {
                    let ip = Ipv4Addr::from(u32::from_be(sa.sin_addr.s_addr));
                    addrs.push(SocketAddr::from((ip, 0)));
                }
            } else if entry.ai_family == libc::AF_INET6 {
                if let Some(sa) = sa.cast::<libc::sockaddr_in6>().as_ref() {
                    let ip = Ipv6Addr::from(sa.sin6_addr.s6_addr);
                    addrs.push(SocketAddrV6::new(ip, 0, 0, sa.sin6_scope_id).into());
                }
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
            if let (Err(LookupError::NoAnswer(why)), Some(was)) = (&said, was) {
                METRICS.dns_answers_kept_total.inc();
                warn!(
                    "No DNS answer for backend {}, its last {} address(es) kept: {}",
                    name,
                    was.addrs.len(),
                    why
                );
                said = Ok(was.clone());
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

    /// `NAME` looked up in a pod, DNS saying `says(step, family)`.
    fn walked(
        last: Option<&Found>,
        says: impl Fn(&str, libc::c_int) -> Said,
    ) -> Result<Vec<SocketAddr>, LookupError> {
        lookup_in(NAME, last, "", POD, says).map(|found| found.addrs)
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
        let bare_first = [BARE, "web.prod.svc.corp."];
        for conf in [
            "domain old\nsearch corp.\noptions rotate ndots:2 timeout:1",
            "search\tcorp\nsearch \n search indented\noptions\tndots:2x",
            "search old older\ndomain corp ignored\noptions ndots:9 ndots:",
            "search corp . corp\noptions ndots:0",
        ] {
            assert_eq!(steps(conf, NAME), bare_first, "{conf:?}");
        }
        // The root in the list is the bare name.
        assert_eq!(steps("search . corp\noptions ndots:99", NAME), bare_first);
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
    fn a_hosts_file_name_is_asked_for_as_it_is() {
        let hosts = format!("10.0.0.7 {NAME}\n");
        let found = lookup_in(NAME, None, &hosts, POD, |step, _| {
            assert_eq!(step, NAME);
            Ok(addrs(&[V4]))
        });
        assert_eq!(found.unwrap().addrs, addrs(&[V4]));
    }

    #[test]
    fn a_name_is_found_past_the_steps_without_it() {
        let found = lookup_in(NAME, None, "", POD, |step, _| match step {
            CLUSTER => Ok(addrs(&[V4, V4])),
            _ => err(libc::EAI_NONAME),
        });
        assert_eq!(found, Ok(was(&[V4])));
        assert!(gone(walked(None, |_, _| err(libc::EAI_NONAME))));
    }

    /// An external name is found although a step before it fails, and a
    /// silent server costs two timeouts, not one per step.
    #[test]
    fn a_first_walk_asks_only_the_bare_name_after_a_failure() {
        let asked = std::cell::RefCell::new(Vec::new());
        let first_fails = |bare: Said| {
            asked.borrow_mut().clear();
            walked(None, |step, _| {
                asked.borrow_mut().push(step.to_string());
                match step {
                    BARE => bare.clone(),
                    _ => err(libc::EAI_AGAIN),
                }
            })
        };
        assert_eq!(first_fails(Ok(addrs(&[V4]))), Ok(addrs(&[V4])));
        // Whatever the bare name says, the step before it said nothing.
        for code in [libc::EAI_AGAIN, libc::EAI_NONAME] {
            assert!(unanswered(first_fails(err(code))));
        }
        assert_eq!(
            *asked.borrow(),
            ["web.prod.svc.ns.svc.cluster.local.", BARE]
        );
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

    /// A node's search domain with a wildcard record takes a Service's name
    /// while the Service has no address, and only while it has none.
    #[test]
    fn a_name_goes_back_to_its_earlier_step() {
        let conf = POD.replace("cluster.local\n", "cluster.local corp\n");
        let look = |last: Option<&Found>, service: Said| {
            let found = lookup_in(NAME, last, "", &conf, |step, _| match step {
                CLUSTER => service.clone(),
                "web.prod.svc.corp." => Ok(addrs(&["10.9.9.9:0"])),
                _ => err(libc::EAI_NONAME),
            });
            found.unwrap()
        };
        let wildcard = look(None, err(libc::EAI_NONAME));
        assert_eq!(wildcard.addrs, addrs(&["10.9.9.9:0"]));
        let missing = [err(libc::EAI_NODATA), err(libc::EAI_AGAIN)];
        for still in missing {
            assert_eq!(look(Some(&wildcard), still), wildcard);
        }
        let back = look(Some(&wildcard), Ok(addrs(&[V4])));
        assert_eq!(back, was(&[V4]));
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
    fn a_family_without_an_answer_keeps_what_it_had() {
        let families = |both: Said, v4: Said, v6: Said| {
            move |step: &str, family| match (step, family) {
                (CLUSTER, libc::AF_UNSPEC) => both.clone(),
                (CLUSTER, libc::AF_INET) => v4.clone(),
                (CLUSTER, _) => v6.clone(),
                _ => err(libc::EAI_NONAME),
            }
        };
        let (again, nodata) = (err(libc::EAI_AGAIN), err(libc::EAI_NODATA));
        let moved = "10.0.0.8:0";
        let v4: Said = Ok(addrs(&[moved]));
        let (single, dual) = (was(&[V4]), was(&[V4, V6]));

        let v4_failed = families(nodata.clone(), again.clone(), nodata.clone());
        assert_eq!(walked(Some(&single), &v4_failed), Ok(addrs(&[V4])));
        assert!(unanswered(walked(None, v4_failed)));

        // The family that answered is taken at its word.
        let v6_failed = families(v4.clone(), v4.clone(), again);
        assert_eq!(walked(Some(&dual), &v6_failed), Ok(addrs(&[moved, V6])));
        assert_eq!(walked(Some(&single), v6_failed), Ok(addrs(&[moved])));

        let v6_gone = families(v4.clone(), v4, nodata);
        assert_eq!(walked(Some(&dual), v6_gone), Ok(addrs(&[moved])));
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
