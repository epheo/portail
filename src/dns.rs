//! Backend names to addresses, and what DNS last said of each.

use std::collections::{HashMap, HashSet};
use std::ffi::{CStr, CString};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6};

use crate::logging::{debug, warn};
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

/// Resolve `name` (IP literal or DNS name) to socket addresses for `port`.
///
/// An IP literal yields exactly one address. A DNS name resolves to every
/// record the resolver returns (deduped, resolver order preserved) - this is
/// the STRICT_DNS contract: a headless Service publishes one A-record per ready
/// pod at `<svc>.<ns>.svc`, a ClusterIP Service one VIP, an ExternalName a
/// CNAME chain. Never `Ok` with no address.
pub(crate) fn resolve(name: &str, port: u16) -> Result<Vec<SocketAddr>, LookupError> {
    if let Ok(ip) = name.parse::<IpAddr>() {
        return Ok(vec![SocketAddr::new(ip, port)]);
    }
    let found = match getaddrinfo(name, libc::AF_UNSPEC) {
        // glibc says so too when one family's query failed and the other's
        // found nothing: only each family asked alone tells.
        Err((libc::EAI_NODATA, _)) => getaddrinfo(name, libc::AF_INET)
            .or_else(|v4| getaddrinfo(name, libc::AF_INET6).map_err(|v6| worse(v4, v6))),
        found => found,
    };
    let mut addrs = found.map_err(|(code, why)| {
        let why = format!("{name}: {why}");
        if is_final(code) {
            LookupError::NoAddress(why)
        } else {
            LookupError::NoAnswer(why)
        }
    })?;
    if addrs.is_empty() {
        return Err(LookupError::NoAddress(format!("{name}: no address")));
    }
    let mut seen = HashSet::new();
    addrs.retain_mut(|addr| {
        addr.set_port(port);
        seen.insert(*addr)
    });
    Ok(addrs)
}

type GaiError = (libc::c_int, String);

fn is_final(code: libc::c_int) -> bool {
    matches!(code, libc::EAI_NONAME | libc::EAI_NODATA)
}

/// The error that leaves more unknown.
fn worse(a: GaiError, b: GaiError) -> GaiError {
    if is_final(a.0) {
        b
    } else {
        a
    }
}

/// getaddrinfo(3) itself, as std's `ToSocketAddrs` keeps its error code to
/// itself. Addresses come with port 0.
fn getaddrinfo(name: &str, family: libc::c_int) -> Result<Vec<SocketAddr>, GaiError> {
    let Ok(host) = CString::new(name) else {
        return Err((libc::EAI_NONAME, "a NUL in the name".to_string()));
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

/// What DNS last said of every name a table was built from: its addresses,
/// with port 0, none when it has none. A name that gets no answer keeps its
/// last ones, however long: pods outlive their DNS server's restart, and
/// passive health takes out those that do not.
#[derive(Debug, Clone, Default)]
pub struct Answers(HashMap<String, Vec<SocketAddr>>);

impl Answers {
    /// `name`'s addresses for `port`, asked of `resolve` once per name.
    pub(crate) fn ask(
        &mut self,
        last: &Answers,
        name: &str,
        port: u16,
        resolve: impl Fn(&str, u16) -> Result<Vec<SocketAddr>, LookupError>,
    ) -> Result<Vec<SocketAddr>, LookupError> {
        if !self.0.contains_key(name) {
            let (addrs, why) = match resolve(name, 0) {
                Ok(addrs) => (addrs, None),
                Err(why @ LookupError::NoAddress(_)) => (Vec::new(), Some(why)),
                Err(why @ LookupError::NoAnswer(_)) => {
                    METRICS.dns_lookup_failures_total.inc();
                    let kept = last.0.get(name).cloned().unwrap_or_default();
                    if kept.is_empty() {
                        debug!("No DNS answer: {}", why);
                    } else {
                        warn!(
                            "No DNS answer, {} last address(es) kept: {}",
                            kept.len(),
                            why
                        );
                    }
                    (kept, Some(why))
                }
            };
            self.0.insert(name.to_string(), addrs);
            if let (Some(why), true) = (why, self.0[name].is_empty()) {
                return Err(why);
            }
        }
        self.get(name, port)
    }

    /// `name`'s addresses for `port`, as last answered.
    pub(crate) fn get(&self, name: &str, port: u16) -> Result<Vec<SocketAddr>, LookupError> {
        let addrs = self.0.get(name).map(Vec::as_slice).unwrap_or_default();
        if addrs.is_empty() {
            return Err(LookupError::NoAddress(format!("{name}: no address")));
        }
        let at = |mut addr: SocketAddr| {
            addr.set_port(port);
            addr
        };
        Ok(addrs.iter().copied().map(at).collect())
    }

    /// Every name asked again.
    pub(crate) fn again(
        &self,
        resolve: impl Fn(&str, u16) -> Result<Vec<SocketAddr>, LookupError>,
    ) -> Answers {
        let mut now = Answers::default();
        for name in self.0.keys() {
            // Its error is the build's to report, if the answer changed.
            let _ = now.ask(self, name, 0, &resolve);
        }
        now
    }

    /// Whether each name has the same set of addresses: a resolver that
    /// only reorders its records changes nothing.
    pub(crate) fn same_sets(&self, other: &Answers) -> bool {
        let set = |addrs: &[SocketAddr]| addrs.iter().copied().collect::<HashSet<_>>();
        self.0.len() == other.0.len()
            && self.0.iter().all(|(name, addrs)| {
                other
                    .0
                    .get(name)
                    .is_some_and(|others| addrs == others || set(addrs) == set(others))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addrs(ips: &[u8], port: u16) -> Vec<SocketAddr> {
        ips.iter().map(|&i| ([10, 0, 0, i], port).into()).collect()
    }

    fn answers(names: &[(&str, &[u8])]) -> Answers {
        Answers(
            names
                .iter()
                .map(|(name, ips)| (name.to_string(), addrs(ips, 0)))
                .collect(),
        )
    }

    fn no_answer(_: &str, _: u16) -> Result<Vec<SocketAddr>, LookupError> {
        Err(LookupError::NoAnswer("SERVFAIL".into()))
    }

    fn no_address(_: &str, _: u16) -> Result<Vec<SocketAddr>, LookupError> {
        Err(LookupError::NoAddress("NXDOMAIN".into()))
    }

    #[test]
    fn an_ip_literal_is_its_own_single_address() {
        assert_eq!(
            resolve("192.168.1.1", 443).unwrap(),
            vec!["192.168.1.1:443".parse().unwrap()]
        );
        assert_eq!(
            resolve("fd00::1", 443).unwrap(),
            vec!["[fd00::1]:443".parse().unwrap()]
        );
    }

    /// The hosts file answers: no DNS server is asked.
    #[test]
    fn a_name_resolves_with_its_port() {
        let found = resolve("localhost", 443).unwrap();
        assert!(
            found
                .iter()
                .all(|a| a.ip().is_loopback() && a.port() == 443),
            "{found:?}"
        );
        assert_eq!(
            found.iter().collect::<HashSet<_>>().len(),
            found.len(),
            "{found:?}"
        );
    }

    #[test]
    fn only_a_dns_answer_empties_a_name() {
        let last = answers(&[("a.svc", &[1, 2])]);
        assert!(last.again(no_answer).same_sets(&last));
        // Kept again from what was kept: an outage longer than one refresh.
        assert!(last.again(no_answer).again(no_answer).same_sets(&last));
        assert!(last
            .again(no_address)
            .same_sets(&answers(&[("a.svc", &[])])));
    }

    #[test]
    fn a_name_never_answered_has_no_address_to_keep() {
        let mut now = Answers::default();
        let err = now.ask(&Answers::default(), "a.svc", 80, no_answer);
        assert_eq!(err, Err(LookupError::NoAnswer("SERVFAIL".into())));
        // Still asked for by the next refresh.
        assert!(now
            .again(|_, _| Ok(addrs(&[1], 0)))
            .same_sets(&answers(&[("a.svc", &[1])])));
    }

    #[test]
    fn a_name_is_asked_once_and_answers_for_every_port() {
        let calls = std::cell::Cell::new(0);
        let resolve = |_: &str, port| {
            calls.set(calls.get() + 1);
            Ok(addrs(&[1, 2], port))
        };
        let (mut now, last) = Default::default();
        for port in [80, 8080] {
            assert_eq!(
                Answers::ask(&mut now, &last, "a.svc", port, resolve).unwrap(),
                addrs(&[1, 2], port)
            );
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
