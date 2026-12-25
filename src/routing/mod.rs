use fnv::FnvHashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;

mod build;

pub(crate) use build::resolve_socket_addrs;

#[cfg(test)]
mod tests;

/// A per-listener HTTP route scope.
/// Each Gateway listener produces its own scope with port + optional hostname.
/// Routes are only matched within the scope whose listener hostname matches the request.
#[derive(Debug, Clone)]
pub struct ListenerScope {
    /// Port this listener is bound to (redundant with the HashMap key; kept for Debug).
    #[allow(dead_code)]
    pub port: u16,
    /// Optional hostname constraint (None = catch-all for this port)
    pub listener_hostname: Option<String>,
    /// HTTP routes within this listener's scope
    pub http_routes: FnvHashMap<String, HostEntry>,
    pub wildcard_http_routes: FnvHashMap<String, HostEntry>,
    pub catch_all_http_routes: Option<HostEntry>,
}

impl ListenerScope {
    /// Check if a request Host header matches this listener's hostname constraint.
    /// Returns a match priority: higher = better match.
    /// Returns None if the host doesn't match this listener.
    ///
    /// Zero-allocation hot path: `request_host` is already lowercased by
    /// `find_http_route`, and `listener_hostname` was lowercased at
    /// construction.
    fn hostname_match_priority(&self, request_host: &str) -> Option<u32> {
        match &self.listener_hostname {
            None => Some(0), // Catch-all listener: lowest priority
            Some(lh) => {
                if let Some(parent) = lh.strip_prefix("*.") {
                    // Wildcard listener (e.g., *.example.com)
                    // More specific wildcards get higher priority:
                    // *.foo.example.com (len 15) > *.example.com (len 11)
                    if wildcard_covers(parent, request_host) {
                        Some(1 + parent.len() as u32) // Longer suffix = more specific = higher priority
                    } else {
                        None
                    }
                } else if request_host == lh {
                    // Exact listener hostname: highest priority
                    Some(u32::MAX)
                } else {
                    None
                }
            }
        }
    }

    /// Look up an HTTP route within this listener scope, with the
    /// precedence of the route hostname it matched under, ranked as
    /// [`Self::hostname_match_priority`] ranks a listener's.
    fn lookup_http_route<'a>(
        &'a self,
        host: &str,
        method: &str,
        path: &str,
        header_data: &[u8],
        query_string: &str,
    ) -> Option<(u32, &'a HttpRouteRule)> {
        // Try exact host first
        if let Some(host_entry) = self.http_routes.get(host) {
            if let Some(rule) = RuleScopes::find_best_rule_match(
                host_entry,
                method,
                path,
                header_data,
                query_string,
            ) {
                return Some((u32::MAX, rule));
            }
        }

        // Try wildcard: walk up domain labels (e.g. "foo.bar.example.com" ->
        // try "bar.example.com", then "example.com") to find *.example.com routes
        for parent in parent_domains(host) {
            if let Some(host_entry) = self.wildcard_http_routes.get(parent) {
                if let Some(rule) = RuleScopes::find_best_rule_match(
                    host_entry,
                    method,
                    path,
                    header_data,
                    query_string,
                ) {
                    return Some((1 + parent.len() as u32, rule));
                }
            }
        }

        // Try catch-all routes (hostname="*", matches any host)
        if let Some(ref host_entry) = self.catch_all_http_routes {
            if let Some(rule) = RuleScopes::find_best_rule_match(
                host_entry,
                method,
                path,
                header_data,
                query_string,
            ) {
                return Some((0, rule));
            }
        }

        None
    }
}

#[derive(Debug, Clone)]
pub struct RouteTable {
    /// HTTPRoute rules.
    pub http: RuleScopes,
    /// GRPCRoute rules, as HTTP rules on the request's `/{service}/{method}`
    /// path, ordered by gRPC's precedence. Never merged with `http`: a
    /// request goes to one or the other by its content-type.
    pub grpc: RuleScopes,
    /// L4 routes remain port-based (no listener scoping needed)
    pub tcp_routes: FnvHashMap<u16, Vec<Backend>>,
    pub udp_routes: FnvHashMap<u16, Vec<Backend>>,
    /// TLS passthrough routes, one scope per listener, by port. A route
    /// matches within the listener its SNI selected, as an HTTP route does
    /// within its listener's. Port 0 holds the routes without parentRefs,
    /// which every passthrough listener searches after its own.
    pub tls_scopes: FnvHashMap<u16, Vec<TlsScope>>,
    /// Read once per connection, at accept: a change applies to
    /// connections accepted after it.
    pub proxy_sources: crate::proxy::proxy_protocol::TrustedSources,
}

/// The rule scopes of one kind of route HTTP carries, by port and
/// listener hostname.
#[derive(Debug, Clone)]
pub struct RuleScopes {
    /// Per-listener scopes, indexed by port for O(1) lookup.
    pub listener_scopes: FnvHashMap<u16, PortScopes>,
    /// The scopes ports share, added under port 0: routes without
    /// parentRefs, or `add_http_route` in tests and benches. Outside the
    /// map, so a table without them costs a request no second probe.
    shared_scopes: Vec<ListenerScope>,
    /// A table built by hand: every port searches `shared_scopes`. One
    /// built from a config clears it, and only its HTTP and HTTPS listener
    /// ports do ([`PortScopes::shared`]). A TCP port that searched them
    /// would wait to sniff, and hang a server-speaks-first client.
    shared_on_every_port: bool,
}

/// One port's HTTP route scopes, one per listener hostname.
#[derive(Debug, Clone, Default)]
pub struct PortScopes {
    pub scopes: Vec<ListenerScope>,
    /// The port also searches the table's shared scopes. Resolved when the
    /// table is built: a request reads this flag, not a set of ports.
    pub shared: bool,
}

/// One TLS passthrough listener's routes, by SNI.
#[derive(Debug, Clone, Default)]
pub struct TlsScope {
    /// Lowercase; `None` for a listener without a hostname.
    pub listener_hostname: Option<String>,
    pub exact: FnvHashMap<String, Vec<Backend>>,
    /// `*.example.com` is stored under "example.com".
    pub wildcard: FnvHashMap<String, Vec<Backend>>,
    /// A route without hostnames on a listener without one: every SNI, and
    /// a hello with none.
    pub catch_all: Option<Vec<Backend>>,
}

impl TlsScope {
    pub(crate) fn backends(&self) -> impl Iterator<Item = &Vec<Backend>> {
        self.exact
            .values()
            .chain(self.wildcard.values())
            .chain(self.catch_all.iter())
    }
}

impl RouteTable {
    /// Find an HTTP route rule scoped by the server port and request's Host
    /// header (see [`RuleScopes::find`]).
    #[inline(always)]
    pub fn find_http_route<'a>(
        &'a self,
        host: &str,
        method: &str,
        path: &str,
        header_data: &[u8],
        query_string: &str,
        server_port: u16,
    ) -> Option<&'a HttpRouteRule> {
        self.http
            .find(host, method, path, header_data, query_string, server_port)
    }

    /// Find a gRPC route rule by the request's `/{service}/{method}` path.
    #[inline(always)]
    pub fn find_grpc_route<'a>(
        &'a self,
        host: &str,
        path: &str,
        header_data: &[u8],
        server_port: u16,
    ) -> Option<&'a HttpRouteRule> {
        self.grpc
            .find(host, "POST", path, header_data, "", server_port)
    }

    /// Whether any HTTP route can match on `server_port`: its own scopes or
    /// the shared ones it takes, as `find_http_route` searches them.
    pub fn has_http_routes(&self, server_port: u16) -> bool {
        self.http.has_routes(server_port)
    }

    /// Whether a port serves gRPC: it then speaks h2, h2c in the clear.
    pub fn has_grpc_routes(&self, server_port: u16) -> bool {
        self.grpc.has_routes(server_port)
    }

    /// Whether a TLS client naming `sni` (lowercase) may make gRPC calls on
    /// `server_port`. One naming none, by IP, may wherever the port serves
    /// gRPC: it gives no name to narrow by.
    pub fn grpc_serves(&self, server_port: u16, sni: Option<&str>) -> bool {
        match sni {
            Some(host) => self.grpc.serves_host(server_port, host),
            None => self.has_grpc_routes(server_port),
        }
    }

    /// Every HTTP route scope: each port's, then the shared ones.
    pub fn http_scopes(&self) -> impl Iterator<Item = &ListenerScope> {
        self.http.scopes()
    }

    /// Every scope of every kind HTTP carries: what holds a backend or a
    /// mirror, for the walks that must see them all.
    pub fn rule_scopes(&self) -> impl Iterator<Item = &ListenerScope> {
        self.http.scopes().chain(self.grpc.scopes())
    }
    ///
    /// 1. Find all listener scopes matching the server port
    /// 2. Among those, find scopes matching the Host header (exact > wildcard > catch-all)
    /// 3. Within the best-matching scope, look up the route rule
    ///
    pub fn has_tcp_route(&self, server_port: u16) -> bool {
        self.tcp_routes.contains_key(&server_port)
    }

    /// A miss carries nothing, as for `find_http_route`: a port with no
    /// route meets one per connection.
    #[inline(always)]
    pub fn find_tcp_backends(&self, server_port: u16) -> Option<&Vec<Backend>> {
        self.tcp_routes.get(&server_port)
    }
}

impl RuleScopes {
    /// Find a rule scoped by the server port and request's Host header.
    ///
    /// 1. Find all listener scopes matching the server port
    /// 2. Among those, find scopes matching the Host header (exact > wildcard > catch-all)
    /// 3. Within the best-matching scope, look up the route rule
    ///
    /// A miss is a 404 any client can send on every request, so it carries
    /// nothing: a formatted error allocated per request in a 404 flood.
    #[inline(always)]
    pub fn find<'a>(
        &'a self,
        host: &str,
        method: &str,
        path: &str,
        header_data: &[u8],
        query_string: &str,
        server_port: u16,
    ) -> Option<&'a HttpRouteRule> {
        // Normalize host to lowercase
        let host_bytes = host.as_bytes();
        let needs_lowercase = host_bytes.iter().any(|b| b.is_ascii_uppercase());

        // The rare mixed-case path allocates so the common path pays nothing:
        // hoisting a stack buffer out of the branch costs a 256-byte zeroing
        // on every request (measured +6ns in e2e benches).
        let host_lower;
        let host_key = if !needs_lowercase {
            host
        } else {
            let len = host_bytes.len().min(256);
            let mut buf = [0u8; 256];
            buf[..len].copy_from_slice(&host_bytes[..len]);
            buf[..len].make_ascii_lowercase();
            host_lower = std::str::from_utf8(&buf[..len]).unwrap_or(host).to_string();
            &host_lower
        };

        // O(1) port lookup, then iterate only matching scopes, the shared
        // ones too when the port takes them.
        let port = self.listener_scopes.get(&server_port);
        let shared = self.shared_scopes_of(port);
        let own = port.map_or(&[][..], |p| &p.scopes[..]);

        // Phase 1: Find the highest hostname match priority among all matching scopes.
        let mut highest_priority: Option<u32> = None;

        for scope in own.iter().chain(shared) {
            if let Some(priority) = scope.hostname_match_priority(host_key) {
                if highest_priority.is_none() || priority > highest_priority.unwrap() {
                    highest_priority = Some(priority);
                }
            }
        }

        let highest_priority = highest_priority?;

        // Phase 2: Only search routes in scopes at the highest matching priority.
        // This ensures listener isolation — if `bar.example.com` matches `*.example.com`
        // (priority 1), routes from the catch-all listener (priority 0) are excluded.
        // A port holds one scope per listener hostname, and so do the shared
        // scopes: only one of each can sit at the highest priority, and
        // only that pair needs comparing.
        let compare = !own.is_empty() && !shared.is_empty();
        let mut best: Option<(u32, &HttpRouteRule)> = None;
        for scope in own.iter().chain(shared) {
            if let Some(priority) = scope.hostname_match_priority(host_key) {
                if priority < highest_priority {
                    continue;
                }
                if let Some(found) =
                    scope.lookup_http_route(host_key, method, path, header_data, query_string)
                {
                    if !compare {
                        return Some(found.1);
                    }
                    if best.is_none_or(|held| outranks(found, held)) {
                        best = Some(found);
                    }
                }
            }
        }
        best.map(|(_, rule)| rule)
    }

    /// Whether any rule can match on `server_port`: its own scopes or the
    /// shared ones it takes, as [`Self::find`] searches them.
    pub fn has_routes(&self, server_port: u16) -> bool {
        let port = self.listener_scopes.get(&server_port);
        port.is_some_and(|p| !p.scopes.is_empty()) || !self.shared_scopes_of(port).is_empty()
    }

    /// Whether some rule may match a request for `host` (lowercase) on
    /// `server_port`: a scope there takes the host, and holds routes for
    /// it, exact, wildcard or catch-all.
    pub fn serves_host(&self, server_port: u16, host: &str) -> bool {
        let port = self.listener_scopes.get(&server_port);
        let own = port.map_or(&[][..], |p| &p.scopes[..]);
        own.iter().chain(self.shared_scopes_of(port)).any(|scope| {
            scope.hostname_match_priority(host).is_some()
                && (scope.http_routes.contains_key(host)
                    || parent_domains(host)
                        .any(|parent| scope.wildcard_http_routes.contains_key(parent))
                    || scope.catch_all_http_routes.is_some())
        })
    }

    /// The shared scopes a port with `port`'s entry searches: none, unless
    /// some exist and every port takes them or it does.
    #[inline(always)]
    fn shared_scopes_of(&self, port: Option<&PortScopes>) -> &[ListenerScope] {
        if self.shared_scopes.is_empty()
            || !(self.shared_on_every_port || port.is_some_and(|p| p.shared))
        {
            return &[];
        }
        &self.shared_scopes
    }

    /// Every scope: each port's, then the shared ones.
    pub fn scopes(&self) -> impl Iterator<Item = &ListenerScope> {
        self.listener_scopes
            .values()
            .flat_map(|p| &p.scopes)
            .chain(&self.shared_scopes)
    }

    /// Match rules: method first (fastest reject), then exact path before longest prefix,
    /// then headers, then query params. All conditions are AND-combined.
    #[inline(always)]
    fn find_best_rule_match<'a>(
        rules: &'a [HttpRouteRule],
        method: &str,
        path: &str,
        header_data: &[u8],
        query_string: &str,
    ) -> Option<&'a HttpRouteRule> {
        let path_bytes = path.as_bytes();

        for rule in rules {
            // Method match — single comparison, rejects early
            if let Some(ref required) = rule.method_match {
                if !required.eq_ignore_ascii_case(method) {
                    continue;
                }
            }

            let path_matches = match rule.path_match_type {
                PathMatchType::Exact => path_bytes == rule.path.as_bytes(),
                PathMatchType::RegularExpression => {
                    rule.path_regex.as_ref().is_some_and(|re| re.is_match(path))
                }
                PathMatchType::Prefix => {
                    let prefix_bytes = rule.path.as_bytes();
                    let prefix_len = prefix_bytes.len();
                    prefix_bytes.is_empty()
                        || (path_bytes.len() >= prefix_len
                            && path_bytes[..prefix_len] == *prefix_bytes
                            && (path_bytes.len() == prefix_len
                                || path_bytes[prefix_len] == b'/'
                                || prefix_bytes[prefix_len - 1] == b'/'))
                }
            };

            if !path_matches {
                continue;
            }

            if !rule.header_matches.is_empty() {
                if header_data.is_empty() {
                    continue;
                }
                let all_match = rule.header_matches.iter().all(|hm| {
                    find_header_value(header_data, &hm.name).is_some_and(|v| hm.matcher.is_match(v))
                });
                if !all_match {
                    continue;
                }
            }

            // Query param matches — only parsed when rule requires them
            if !rule.query_param_matches.is_empty() {
                let all_match = rule.query_param_matches.iter().all(|qm| {
                    find_query_param_value(query_string, &qm.name)
                        .is_some_and(|v| qm.matcher.is_match(v))
                });
                if !all_match {
                    continue;
                }
            }

            return Some(rule);
        }
        None
    }
}

impl RouteTable {
    /// A miss carries nothing: a port with no route meets one per datagram,
    /// spoofed ones included.
    #[inline(always)]
    pub fn find_udp_backends(&self, server_port: u16) -> Option<&Vec<Backend>> {
        self.udp_routes.get(&server_port)
    }

    /// The TLS route a lowercase SNI (`None`: the hello sent none) selects
    /// within the passthrough listener `listener` names on a port and the
    /// routes without parentRefs (port 0), ranked as one set: the exact
    /// hostname, then the longest wildcard, then the catch-all; on a tie
    /// the listener's own. With the key its round robin counts under: the
    /// route's, never the SNI a client chose to send.
    fn tls_route(
        &self,
        sni: Option<&str>,
        server_port: u16,
        listener: Option<&str>,
    ) -> Option<(&Vec<Backend>, u64)> {
        let own = self.tls_scopes.get(&server_port).and_then(|scopes| {
            scopes
                .iter()
                .find(|s| s.listener_hostname.as_deref() == listener)
        });
        let shared = match server_port {
            0 => &[][..],
            _ => self.tls_scopes.get(&0).map_or(&[][..], Vec::as_slice),
        };
        let scopes = || {
            own.map(|scope| (server_port, scope))
                .into_iter()
                .chain(shared.iter().map(|scope| (0, scope)))
        };
        // Bounded by the routes configured: an exact route's name is a
        // configured hostname, a wildcard's its parent domain.
        let key = |port: u16, scope: &TlsScope, kind: u8, name: &str| {
            use std::hash::Hasher;
            let mut h = fnv::FnvHasher::default();
            h.write_u16(port);
            h.write(scope.listener_hostname.as_deref().unwrap_or("").as_bytes());
            h.write_u8(kind);
            h.write(name.as_bytes());
            h.finish()
        };
        if let Some(sni) = sni {
            for (port, scope) in scopes() {
                if let Some(backends) = scope.exact.get(sni) {
                    return Some((backends, key(port, scope, b'=', sni)));
                }
            }
            for parent in parent_domains(sni) {
                for (port, scope) in scopes() {
                    if let Some(backends) = scope.wildcard.get(parent) {
                        return Some((backends, key(port, scope, b'*', parent)));
                    }
                }
            }
        }
        scopes().find_map(|(port, scope)| {
            let backends = scope.catch_all.as_ref()?;
            Some((backends, key(port, scope, b'.', "")))
        })
    }

    /// Resolve a TLS passthrough connection, by its lowercase SNI if it
    /// sent one, to a backend address: a TLS route of the passthrough
    /// listener its SNI selected (by hostname, `None` for the catch-all),
    /// else the port's TCP route. Selection is healthy weighted
    /// round-robin, same as the L4 path. On `Err` the caller drops the
    /// connection.
    pub fn resolve_tls_passthrough(
        &self,
        sni: Option<&str>,
        server_port: u16,
        listener: Option<&str>,
        selector: &BackendSelector,
        health: &crate::proxy::health::HealthRegistry,
    ) -> Result<&Backend, PassthroughMiss> {
        // Each route rotates on its own counter; a key collision only
        // shares one.
        let (backends, key) = if let Some(route) = self.tls_route(sni, server_port, listener) {
            route
        } else if let Some(backends) = self.tcp_routes.get(&server_port) {
            // Shares the TCP path's counter.
            (backends, server_port as u64)
        } else {
            return Err(PassthroughMiss::NoRoute);
        };
        if backends.is_empty() {
            return Err(PassthroughMiss::NoBackends);
        }
        match selector.select_l4_backend(key, backends, health) {
            None => Err(PassthroughMiss::NoWeight),
            Some(b) if b.action == BackendAction::Reject => Err(PassthroughMiss::Rejected),
            Some(b) if b.action == BackendAction::Unavailable => Err(PassthroughMiss::Unavailable),
            Some(b) => Ok(b),
        }
    }
}

/// Whether `a` takes a request from `b`, both found for it with the
/// precedence of the route hostname each matched under. Gateway API
/// v1.4.1 HTTPRoute: the more specific hostname, then the more specific
/// match (HTTPRouteRule.matches), then the earlier route.
#[inline]
fn outranks(a: (u32, &HttpRouteRule), b: (u32, &HttpRouteRule)) -> bool {
    b.0.cmp(&a.0)
        .then_with(|| build::match_precedence(a.1, b.1))
        .then(a.1.route_index.cmp(&b.1.route_index))
        .is_lt()
}

pub type HostEntry = Vec<HttpRouteRule>;

#[derive(Debug, Clone, PartialEq)]
pub enum PathMatchType {
    Prefix,
    Exact,
    RegularExpression,
}

#[derive(Debug, Clone)]
pub struct HttpRouteRule {
    pub method_match: Option<String>,
    pub path_match_type: PathMatchType,
    pub path: String,
    pub path_regex: Option<regex::Regex>,
    pub header_matches: Vec<HeaderMatch>,
    pub query_param_matches: Vec<QueryParamMatch>,
    pub filters: Vec<HttpFilter>,
    pub backends: Vec<Backend>,
    pub request_timeout: Option<Duration>,
    pub backend_request_timeout: Option<Duration>,
    /// When a request is attempted again; `None` for never.
    pub retry: Option<Retry>,
    /// Pre-computed at add_http_route time to skip filter iteration on hot path
    pub has_filters: bool,
    /// Pre-computed sum of backend weights for O(1) access
    pub total_weight: u64,
    /// Pre-computed prefix sums for O(log n) binary search in select_weighted_backend
    pub cumulative_weights: Vec<u64>,
    /// See [`slot_stride`].
    pub slot_stride: u64,
    /// Weighted round-robin position for this rule, shared by all clones
    /// (`Clone` shares the `Arc`). Keying the counter to the rule itself —
    /// rather than a map keyed by request-path hash — bounds counter storage
    /// to the number of rules: high-cardinality paths (`/users/12345`, …)
    /// previously inserted one never-evicted map entry per distinct path.
    /// A table rebuild creates fresh rules and restarts the rotation.
    pub counter: Arc<std::sync::atomic::AtomicU64>,
    /// `portail_http_requests_total{host=...}` slot for this rule's route
    /// hostname, fetched from the metrics registry at insertion
    /// (`ListenerScope::add_route`) so the per-request cost is one relaxed
    /// add. Registry-backed: table swaps re-attach the SAME counter, so the
    /// series stays monotonic across reconciles and DNS refreshes.
    pub requests: Arc<std::sync::atomic::AtomicU64>,
    /// Per-client limiter of the listener this rule was added under; `None`
    /// (the common case) costs the hot path one null check. Registry-backed
    /// like `requests`: table swaps re-attach the SAME limiter, so a
    /// throttled client stays throttled across reconciles and DNS refreshes.
    pub limiter: Option<Arc<crate::rate_limit::Limiter>>,
    /// Its route's place among the config's HTTP routes, which come in
    /// precedence order (oldest first in Kubernetes, file order otherwise).
    /// Within a scope the stable sort keeps it; between a port's scope and
    /// the shared one it breaks a tie.
    pub route_index: u32,
    /// A gRPC rule's precedence after its hostname: the characters of its
    /// service and method matches. Zero on an HTTP rule, which has its own.
    pub grpc_rank: (u16, u16),
}

impl HttpRouteRule {
    /// The rule's CORS filter, when it has one.
    pub fn cors(&self) -> Option<&crate::proxy::cors::Cors> {
        if !self.has_filters {
            return None;
        }
        self.filters.iter().find_map(|filter| match filter {
            HttpFilter::Cors(cors) => Some(&**cors),
            _ => None,
        })
    }

    pub fn new(
        path_match_type: PathMatchType,
        path: String,
        header_matches: Vec<HeaderMatch>,
        query_param_matches: Vec<QueryParamMatch>,
        filters: Vec<HttpFilter>,
        backends: Vec<Backend>,
    ) -> Self {
        Self {
            method_match: None,
            path_match_type,
            path,
            path_regex: None,
            header_matches,
            query_param_matches,
            filters,
            backends,
            request_timeout: None,
            backend_request_timeout: None,
            retry: None,
            grpc_rank: (0, 0),
            has_filters: false,
            total_weight: 0,
            cumulative_weights: vec![],
            slot_stride: 1,
            counter: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            // Placeholder until `add_route` binds the registry slot for the
            // route's hostname; a rule that never enters a table (tests)
            // counts into this unrendered cell.
            requests: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            limiter: None,
            route_index: 0,
        }
    }

    pub fn with_method(mut self, method: Option<String>) -> Self {
        self.method_match = method;
        self
    }
}

#[derive(Debug, Clone)]
pub enum ValueMatcher {
    Exact(String),
    Regex(regex::Regex),
}

impl ValueMatcher {
    #[inline]
    pub fn is_match(&self, value: &str) -> bool {
        match self {
            ValueMatcher::Exact(expected) => value == expected,
            ValueMatcher::Regex(re) => re.is_match(value),
        }
    }
}

#[derive(Debug, Clone)]
pub struct HeaderMatch {
    /// Lowercase header name
    pub name: String,
    pub matcher: ValueMatcher,
}

#[derive(Debug, Clone)]
pub struct QueryParamMatch {
    pub name: String,
    pub matcher: ValueMatcher,
}

#[derive(Debug, Clone)]
pub enum HttpFilter {
    RequestHeaderModifier {
        add: Arc<Vec<HttpHeader>>,
        set: Arc<Vec<HttpHeader>>,
        remove: Arc<Vec<String>>,
    },
    ResponseHeaderModifier {
        add: Arc<Vec<HttpHeader>>,
        set: Arc<Vec<HttpHeader>>,
        remove: Arc<Vec<String>>,
    },
    RequestRedirect {
        scheme: Option<String>,
        hostname: Option<String>,
        port: Option<u16>,
        path: Option<URLRewritePath>,
        status_code: u16,
    },
    URLRewrite {
        hostname: Option<String>,
        path: Option<URLRewritePath>,
    },
    RequestMirror {
        backend_addr: std::net::SocketAddr,
        fraction: Fraction,
        /// How its copies are sent: as requests to that Service port are.
        proto: crate::proxy::backend_pool::BackendProto,
    },
    Cors(Arc<crate::proxy::cors::Cors>),
}

/// A rule's retries (HTTPRoute `retry`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Retry {
    /// Response statuses for which an attempt is made again. A failed
    /// connect always is.
    pub codes: Box<[u16]>,
    /// Attempts beyond the first, at least one.
    pub attempts: u32,
    /// The base of the wait before an attempt, doubled from one to the
    /// next; `None` for no wait.
    pub backoff: Option<Duration>,
}

/// Share of requests a mirror copies, exact: whole percents turned 1/1000
/// into 0%.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    numerator: u32,
    denominator: u32,
}

impl Fraction {
    pub const ALL: Self = Self {
        numerator: 1,
        denominator: 1,
    };

    /// `None` outside the Gateway API bounds: a denominator of at least 1
    /// and a numerator no larger. Reduced, so equal shares compare equal.
    pub fn new(numerator: u32, denominator: u32) -> Option<Self> {
        if denominator == 0 || numerator > denominator {
            return None;
        }
        let (mut gcd, mut rest) = (numerator, denominator);
        while rest != 0 {
            (gcd, rest) = (rest, gcd % rest);
        }
        Some(Self {
            numerator: numerator / gcd,
            denominator: denominator / gcd,
        })
    }

    /// One draw: true `numerator` times in `denominator`, on average.
    #[inline]
    pub fn sample(self) -> bool {
        self.numerator == self.denominator
            || (self.numerator > 0 && fastrand::u32(0..self.denominator) < self.numerator)
    }
}

#[derive(Debug, Clone)]
pub enum URLRewritePath {
    ReplaceFullPath(PathValue),
    ReplacePrefixMatch(PathValue),
}

/// A path modifier value, split once when its rule compiles: a request
/// never scans it. Gateway API v1.4.1 HTTPPathModifier bounds the value by
/// length only, so it may carry a query, which comes before the request's.
#[derive(Debug, Clone, PartialEq)]
pub struct PathValue {
    pub path: String,
    /// After the value's first '?', when it has one: `Some("")` for a
    /// bare '?'.
    pub query: Option<Arc<str>>,
}

impl From<&str> for PathValue {
    fn from(value: &str) -> Self {
        match value.split_once('?') {
            Some((path, query)) => Self {
                path: path.to_string(),
                query: Some(query.into()),
            },
            None => Self {
                path: value.to_string(),
                query: None,
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct Backend {
    pub socket_addr: std::net::SocketAddr,
    pub weight: u32,
    /// Per-backend filters (e.g. BackendRequestHeaderModifier)
    pub filters: Vec<HttpFilter>,
    /// How it is spoken to: in the clear, over TLS, over TLS verified
    /// under a BackendTLSPolicy. Requests, mirrors and the health probe
    /// all go by it.
    pub proto: crate::proxy::backend_pool::BackendProto,
    /// The name it was resolved from: its metrics label, and its SNI over
    /// unverified TLS.
    pub server_name: String,
    pub action: BackendAction,
}

/// Why a TLS passthrough connection goes nowhere, worded as the L4
/// path words it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PassthroughMiss {
    /// No TLS route for its SNI, and no TCP route on its port.
    NoRoute,
    /// Its route resolved to no backend at all.
    NoBackends,
    /// Every backend of its route has weight 0.
    NoWeight,
    /// Its share is an invalid backendRef's ([`BackendAction::Reject`]).
    Rejected,
    /// Its share is a Gateway backend's with no instance reported yet
    /// ([`BackendAction::Unavailable`]).
    Unavailable,
}

impl std::fmt::Display for PassthroughMiss {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::NoRoute => "no route",
            Self::NoBackends => "no backends available",
            Self::NoWeight => "no backend with positive weight",
            Self::Rejected => "drew an invalid backendRef's share; rejected",
            Self::Unavailable => "drew a Gateway backend's share before any instance reported",
        })
    }
}

/// What a request or connection that selects a backend gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackendAction {
    Forward,
    /// Forward behind a PROXY v2 header naming the client: a Gateway
    /// backend, or a Service port whose appProtocol asks for one.
    ForwardProxied,
    /// Stands for an invalid backendRef (RefNotPermitted, BackendNotFound,
    /// InvalidKind) and keeps its weight: its share fails (HTTP 500, L4
    /// connection closed or datagram dropped) instead of moving to the
    /// valid refs (HTTPRouteRule.backendRefs, TCPRouteRule.backendRefs).
    /// Never connected to, so health never tracks it.
    Reject,
    /// A valid Gateway backend none of whose instances reported yet: it
    /// keeps its weight as Reject does, and its share answers 503 (L4
    /// connection closed) until one reports.
    Unavailable,
}

impl BackendAction {
    /// A stand-in that keeps its weight's share and is never dialed.
    #[inline]
    pub fn stands_in(self) -> bool {
        matches!(self, Self::Reject | Self::Unavailable)
    }
}

/// True when `host` is a strict subdomain of `parent` on a label boundary
/// (`parent` is a wildcard's suffix, without the leading "*.").
#[inline]
pub fn wildcard_covers(parent: &str, host: &str) -> bool {
    host.ends_with(parent)
        && host.len() > parent.len()
        && host.as_bytes()[host.len() - parent.len() - 1] == b'.'
}

/// True when two (possibly `*.`-wildcard) hostname patterns share at least
/// one concrete hostname. Inputs must already be lowercase: Gateway API CRD
/// validation guarantees it for routes, config table build normalizes first.
/// Per spec `*.example.com` covers subdomains only, never `example.com`.
pub fn hostnames_intersect(a: &str, b: &str) -> bool {
    match (a.strip_prefix("*."), b.strip_prefix("*.")) {
        (None, None) => a == b,
        (Some(pa), None) => wildcard_covers(pa, b),
        (None, Some(pb)) => wildcard_covers(pb, a),
        // Nested wildcards overlap: *.sub.example.com is inside *.example.com,
        // and the wildcard pattern is itself a valid host under the wider suffix.
        (Some(pa), Some(pb)) => pa == pb || wildcard_covers(pa, b) || wildcard_covers(pb, a),
    }
}

/// Successive parent domains: "a.b.example.com" yields "b.example.com",
/// "example.com", "com".
#[inline]
pub(crate) fn parent_domains(host: &str) -> ParentDomains<'_> {
    ParentDomains(host)
}

/// Hand-rolled rather than iter::successors: the closure-based adapter did
/// not inline flat, costing measurable ns on the route-miss path.
pub(crate) struct ParentDomains<'a>(&'a str);

impl<'a> Iterator for ParentDomains<'a> {
    type Item = &'a str;

    #[inline]
    fn next(&mut self) -> Option<&'a str> {
        let dot = self.0.find('.')?;
        self.0 = &self.0[dot + 1..];
        Some(self.0)
    }
}

/// Zero-allocation header value lookup in raw header bytes.
/// Case-insensitive name match, returns trimmed value.
#[inline]
pub fn find_header_value<'a>(header_data: &'a [u8], name: &str) -> Option<&'a str> {
    let name_bytes = name.as_bytes();
    let name_len = name_bytes.len();
    let mut pos = 0;

    while pos < header_data.len() {
        // Find end of line
        let mut line_end = pos;
        while line_end < header_data.len()
            && header_data[line_end] != b'\r'
            && header_data[line_end] != b'\n'
        {
            line_end += 1;
        }

        let line = &header_data[pos..line_end];

        // Check "name:" prefix case-insensitively
        if line.len() > name_len
            && line[name_len] == b':'
            && line[..name_len].eq_ignore_ascii_case(name_bytes)
        {
            let mut start = name_len + 1;
            while start < line.len() && (line[start] == b' ' || line[start] == b'\t') {
                start += 1;
            }
            let mut end = line.len();
            while end > start && (line[end - 1] == b' ' || line[end - 1] == b'\t') {
                end -= 1;
            }
            return std::str::from_utf8(&line[start..end]).ok();
        }

        // Advance past CRLF
        pos = line_end;
        if pos < header_data.len() && header_data[pos] == b'\r' {
            pos += 1;
        }
        if pos < header_data.len() && header_data[pos] == b'\n' {
            pos += 1;
        }
    }

    None
}

/// Zero-allocation query parameter value lookup.
/// Returns the value for the first matching `name=value` pair.
#[inline]
pub fn find_query_param_value<'a>(query: &'a str, name: &str) -> Option<&'a str> {
    if query.is_empty() {
        return None;
    }
    for pair in query.split('&') {
        if let Some(eq_pos) = pair.find('=') {
            if &pair[..eq_pos] == name {
                return Some(&pair[eq_pos + 1..]);
            }
        }
    }
    None
}

/// Round-robin backend selector for L4 (TCP/UDP) routes.
///
/// Uses DashMap for lock-free per-port counters, allowing `&self` access
/// without an outer Mutex. Bounded: keys are listener ports. HTTP rules carry
/// their own counter (`HttpRouteRule::counter`) instead — keying HTTP
/// selection by request-path hash grew this map without bound on
/// high-cardinality paths.
#[derive(Debug, Default)]
pub struct BackendSelector {
    route_counters: dashmap::DashMap<u64, std::sync::atomic::AtomicU64, fnv::FnvBuildHasher>,
}

impl BackendSelector {
    pub fn new() -> Self {
        Self {
            route_counters: dashmap::DashMap::with_hasher(Default::default()),
        }
    }

    /// Atomically fetch-and-increment the counter for a route hash.
    #[inline(always)]
    fn next_counter(&self, route_hash: u64) -> u64 {
        let entry = self
            .route_counters
            .entry(route_hash)
            .or_insert_with(|| std::sync::atomic::AtomicU64::new(0));
        entry
            .value()
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    }

    /// Health-aware weighted backend selection.
    ///
    /// Weight-0 backends receive no traffic (Gateway API semantics), matching
    /// `select_l4_backend`. Returns `None` only when no backend has positive
    /// weight (caller should send 503).
    ///
    /// With no healthy positive-weight backend left, selection fails open over
    /// all of them by weight (Envoy-style panic routing). Passive health cannot
    /// tell a dead pod from a ClusterIP VIP whose endpoints are briefly gone,
    /// nor spare a route's only backend: ejecting those turned a short endpoint
    /// gap into minutes of 503s.
    ///
    /// Fast path: every positive-weight backend healthy, or none, reuses
    /// pre-computed `cumulative_weights` (a weight-0 backend's prefix sum
    /// equals its predecessor's, so `partition_point` can never land on it).
    /// Slow path: O(n) filter + walk, taken only during partial failures.
    pub fn select_healthy_weighted_backend(
        &self,
        rule: &HttpRouteRule,
        health: &crate::proxy::health::HealthRegistry,
    ) -> Option<usize> {
        let backends = &rule.backends;

        if backends.len() == 1 {
            return (backends[0].weight > 0).then_some(0);
        }

        let mut healthy_weight: u64 = 0;
        for b in backends {
            if b.weight > 0 && health.is_healthy(&b.socket_addr) {
                healthy_weight += b.weight as u64;
            }
        }

        // Panic routing: with nothing healthy, pool every positive-weight
        // backend, which is exactly what the fast path picks from.
        let pool_weight = if healthy_weight == 0 {
            rule.total_weight
        } else {
            healthy_weight
        };

        // Covers empty and all-weight-zero: modulo below must never see a
        // zero divisor (panic = abort kills the data plane).
        if pool_weight == 0 {
            return None;
        }

        let counter = rule
            .counter
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        if pool_weight == rule.total_weight {
            let slot = counter.wrapping_mul(rule.slot_stride) % rule.total_weight;
            return Some(rule.cumulative_weights.partition_point(|&cw| cw <= slot));
        }

        select_degraded(backends, health, counter, rule.total_weight)
    }

    /// Health-aware weighted round-robin over an L4 backend list, keyed by
    /// listener port. Weight-0 backends receive no traffic (Gateway API
    /// semantics). Fails open over every positive-weight backend when none is
    /// healthy, as `select_healthy_weighted_backend` does. Returns `None` only
    /// when no backend has positive weight.
    pub fn select_l4_backend<'a>(
        &self,
        key: u64,
        backends: &'a [Backend],
        health: &crate::proxy::health::HealthRegistry,
    ) -> Option<&'a Backend> {
        let mut total_weight: u64 = 0;
        let mut healthy_weight: u64 = 0;
        for b in backends {
            total_weight += b.weight as u64;
            if b.weight > 0 && health.is_healthy(&b.socket_addr) {
                healthy_weight += b.weight as u64;
            }
        }
        if total_weight == 0 {
            return None;
        }
        let counter = self.next_counter(key);
        let index = if healthy_weight == total_weight || healthy_weight == 0 {
            // Every backend healthy, or panic routing over all of them.
            // All of weight 1, the common case, is told without a pass over
            // them. Weights of 0 can make up the same total: picks then
            // come in a row, shares still exact.
            let stride = if total_weight == backends.len() as u64 {
                1
            } else {
                slot_stride(backends, total_weight)
            };
            nth_weighted(
                backends,
                counter.wrapping_mul(stride) % total_weight,
                |_| true,
            )
        } else {
            select_degraded(backends, health, counter, total_weight)
        };
        index.map(|i| &backends[i])
    }
}

/// How far apart consecutive picks take their weighted slots. A backend's
/// slots are neighbours, so picking them in turn sends it its whole weight in
/// a row: hundreds of requests, once weights are split over addresses.
/// Coprime with `total_weight`, every slot still comes once a cycle; near its
/// golden section, neighbours come far apart, unless the total is as small as
/// 6 and has no such stride.
fn slot_stride(backends: &[Backend], total_weight: u64) -> u64 {
    if backends.iter().all(|b| b.weight <= 1) {
        return 1;
    }
    let mut stride = ((total_weight as f64 * 0.618) as u64).max(1);
    while gcd(stride, total_weight) != 1 {
        stride += 1;
    }
    stride
}

pub(crate) fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Selection while some positive-weight backend is unhealthy. A Reject
/// entry keeps exactly its configured share: it stands for an invalid
/// backendRef, whose share alone must fail, so it never absorbs an
/// unhealthy backend's. The forwarding share spreads over the healthy
/// forwarding backends by weight; with none healthy, over them all (panic
/// routing).
fn select_degraded(
    backends: &[Backend],
    health: &crate::proxy::health::HealthRegistry,
    counter: u64,
    total_weight: u64,
) -> Option<usize> {
    let forwards = |b: &Backend| !b.action.stands_in();
    let takes = |b: &Backend| forwards(b) && health.is_healthy(&b.socket_addr);
    let (mut rejected, mut healthy) = (0u64, 0u64);
    for b in backends {
        if !forwards(b) {
            rejected += b.weight as u64;
        } else if takes(b) {
            healthy += b.weight as u64;
        }
    }
    // The Reject share, spaced evenly over the cycle: in a row, an invalid
    // ref answered over a thousand requests on end.
    let slot = counter % total_weight;
    let rejected_before =
        |slot: u64| (slot as u128 * rejected as u128 / total_weight as u128) as u64;
    let below = rejected_before(slot);
    if rejected_before(slot + 1) > below {
        return nth_weighted(backends, below, |b| !forwards(b));
    }
    // Forwarding picks made since the counter started, which the strides
    // below need consecutive. Without Reject entries this is `counter`.
    let forwarding = total_weight - rejected;
    let forward_pick = counter / total_weight * forwarding + (slot - below);
    let spread = |weight| forward_pick.wrapping_mul(slot_stride(backends, weight)) % weight;
    // Nobody takes it when health flipped since the sum.
    (healthy > 0)
        .then(|| nth_weighted(backends, spread(healthy), takes))
        .flatten()
        .or_else(|| nth_weighted(backends, spread(forwarding), forwards))
}

/// The backend owning weighted slot `slot` among those `counts` admits.
#[inline]
fn nth_weighted(
    backends: &[Backend],
    slot: u64,
    counts: impl Fn(&Backend) -> bool,
) -> Option<usize> {
    let mut cumulative: u64 = 0;
    backends.iter().position(|b| {
        if counts(b) {
            cumulative += b.weight as u64;
        }
        cumulative > slot
    })
}
