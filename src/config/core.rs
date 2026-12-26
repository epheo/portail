use anyhow::{anyhow, Result};
use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::sync::Arc;

use super::compile::{CompiledFilter, CompiledRule};
use super::types::*;
use crate::proxy::backend_pool::BackendProto;
use crate::proxy::upstream::tls::Verify;
use crate::routing::{Backend, BackendAction, RouteTable};

impl PortailConfig {
    /// Load configuration from file with auto-format detection
    /// Supports JSON (.json) and YAML (.yaml, .yml) formats
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();

        if !path.exists() {
            return Err(anyhow!("Configuration file not found: {}", path.display()));
        }

        let content = std::fs::read_to_string(path).map_err(|e| {
            anyhow!(
                "Failed to read configuration file '{}': {}",
                path.display(),
                e
            )
        })?;

        let config = match path.extension().and_then(|ext| ext.to_str()) {
            Some("json") => serde_json::from_str::<Self>(&content)
                .map_err(|e| anyhow!("JSON parsing error in '{}': {}", path.display(), e))?,
            Some("yaml") | Some("yml") => serde_yaml::from_str::<Self>(&content)
                .map_err(|e| anyhow!("YAML parsing error in '{}': {}", path.display(), e))?,
            Some(ext) => {
                return Err(anyhow!(
                    "Unsupported configuration file format '.{}' in '{}'. Supported formats: .json, .yaml, .yml",
                    ext,
                    path.display()
                ));
            }
            None => {
                return Err(anyhow!(
                    "Configuration file '{}' must have a file extension (.json, .yaml, .yml)",
                    path.display()
                ));
            }
        };

        config.validate().map_err(|e| {
            anyhow!(
                "Configuration validation failed for '{}': {}",
                path.display(),
                e
            )
        })?;

        Ok(config)
    }

    pub fn to_json_pretty(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .map_err(|e| anyhow!("Failed to serialize config to JSON: {}", e))
    }

    pub fn to_yaml_pretty(&self) -> Result<String> {
        serde_yaml::to_string(self)
            .map_err(|e| anyhow!("Failed to serialize config to YAML: {}", e))
    }
}

/// What the table build does with a route that fails its check, or a name
/// DNS cannot resolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuildPolicy {
    /// Fail the build. The standalone load and reload paths: a valid config
    /// hit by a DNS blip must not swap in routes that serve 5xx while
    /// reporting success.
    Strict,
    /// Leave that route, backend or mirror out and build the rest. The
    /// Kubernetes path: route status reports the rejected route, a route
    /// whose backends do not resolve must serve 500 (conformance), and the
    /// DNS-refresh task picks names up as their records appear.
    Lenient,
}

/// Every address of a backend (name, port). Injected so tests can count and
/// fail lookups without a resolver.
pub(crate) type Lookup<'l> = dyn FnMut(&str, u16) -> Result<Vec<SocketAddr>> + 'l;

/// A backendRef asks for a verified TLS that cannot be given.
struct Unverifiable;

/// One lookup per distinct (name, port) per build: rules sharing a backend
/// get one address set, and a dead name costs one resolver timeout, not one
/// per rule.
struct Resolver<'a, 'l> {
    policy: BuildPolicy,
    lookup: &'a mut Lookup<'l>,
    seen: HashMap<(String, u16), Option<Vec<SocketAddr>>>,
    endpoint_overrides: &'a HashMap<(String, u16), Vec<(String, u16)>>,
    app_protocols: &'a HashMap<(String, u16), String>,
    headless_target_ports: &'a HashMap<(String, u16), u16>,
    dial_rules: Option<&'a super::DialRules>,
    backend_cas: &'a std::collections::BTreeMap<String, String>,
    /// One per distinct policy per build. `None`: it cannot be honoured.
    verifies: HashMap<BackendTls, Option<Arc<Verify>>>,
}

impl Resolver<'_, '_> {
    /// The verified TLS `br` asks for, if it asks. `Err`: it cannot be
    /// given (no such bundle, nothing in it to trust, no system root, a
    /// ref that is not reached over TLS), and the ref's share must fail
    /// rather than go out unverified. Said once per policy and build.
    fn verify(&mut self, br: &BackendRef) -> Result<Option<Arc<Verify>>, Unverifiable> {
        let Some(tls) = &br.tls else {
            return Ok(None);
        };
        if br.is_gateway() {
            tracing::error!(
                "Backend {}:{} is refused: a Gateway is not reached over TLS",
                br.name,
                br.port
            );
            return Err(Unverifiable);
        }
        if let Some(known) = self.verifies.get(tls) {
            return known.clone().map(Some).ok_or(Unverifiable);
        }
        let built = Verify::of(tls, self.backend_cas)
            .inspect_err(|why| {
                tracing::error!("Backends verified as {} are refused: {}", tls.hostname, why)
            })
            .ok();
        self.verifies.insert(tls.clone(), built.clone());
        built.map(Some).ok_or(Unverifiable)
    }

    /// A ref's own appProtocol (a file config), else its Service port's.
    fn app_protocol<'s>(&'s self, br: &'s BackendRef) -> Option<&'s str> {
        br.app_protocol.as_deref().or_else(|| {
            self.app_protocols
                .get(&(br.name.clone(), br.port))
                .map(String::as_str)
        })
    }

    /// `None`: the name did not resolve and the policy is lenient. Warns on
    /// the first lookup only.
    fn addrs(&mut self, name: &str, port: u16, what: &str) -> Result<Option<&[SocketAddr]>> {
        let found = match self.seen.entry((name.to_string(), port)) {
            Entry::Occupied(e) => e.into_mut(),
            Entry::Vacant(e) => {
                let found = match (self.lookup)(name, port) {
                    Ok(addrs) => Some(addrs),
                    Err(err) if self.policy == BuildPolicy::Strict => {
                        return Err(anyhow!(
                            "{} backend {}:{} failed to resolve: {}",
                            what,
                            name,
                            port,
                            err
                        ));
                    }
                    Err(err) => {
                        tracing::warn!(
                            "Skipping {} backend {}:{} - DNS resolution failed: {}",
                            what,
                            name,
                            port,
                            err
                        );
                        None
                    }
                };
                e.insert(found)
            }
        };
        Ok(found.as_deref())
    }

    /// Every address backend `name:port` dials, each with the name it goes
    /// by (a TLS backend's SNI). Every route kind and mirror reaches a
    /// Service through here, so all heed what DNS cannot say: an ExternalName
    /// Service is its external name, and a headless one's pods listen on its
    /// targetPort, as DNS returns their IPs but no port. The DNS refresh
    /// builds through here too, so a name never re-resolves past the dial
    /// rules. Returns how many addresses those rules refused.
    fn endpoints(
        &mut self,
        name: &str,
        port: u16,
        what: &str,
        mut each: impl FnMut(SocketAddr, &str),
    ) -> Result<usize> {
        let key = (name.to_string(), port);
        let overrides = self.endpoint_overrides;
        // A backend named by an IP address goes unchecked: the controller
        // never sends one (reconciler::literal_backend_name, tested by
        // a_literal_backend_name_is_invalid), only tests and hand-made
        // snapshots do. An override's targets are checked, IP literal or not.
        let rules = self
            .dial_rules
            .filter(|_| name.parse::<std::net::IpAddr>().is_err());
        let mut refused = 0;
        let mut admit = |addr: SocketAddr, direct: bool| match rules
            .and_then(|r| r.refuses(addr.ip(), direct))
        {
            None => true,
            Some(why) => {
                refused += 1;
                tracing::debug!(
                    "{} backend {}:{}: address {} refused: {}",
                    what,
                    name,
                    port,
                    addr.ip(),
                    why
                );
                false
            }
        };
        if let Some(targets) = overrides.get(&key).filter(|t| !t.is_empty()) {
            // An endpoint is one target.
            for (host, target_port) in targets {
                if let Some(addr) = self.addrs(host, *target_port, what)?.and_then(one_target) {
                    if admit(addr, true) {
                        each(addr, host);
                    }
                }
            }
        } else {
            // A ClusterIP Service has no entry: kube-proxy maps its service
            // port. Any name the controller did not mark as a ClusterIP's
            // answers with addresses dialed as is.
            let direct = rules.is_none_or(|r| r.direct(name));
            let connect_port = self
                .headless_target_ports
                .get(&key)
                .copied()
                .unwrap_or(port);
            if let Some(addrs) = self.addrs(name, connect_port, what)? {
                tracing::debug!(
                    "        {} backend {}:{} -> {} address(es) on port {}",
                    what,
                    name,
                    port,
                    addrs.len(),
                    connect_port
                );
                for &addr in addrs {
                    if admit(addr, direct) {
                        each(addr, name);
                    }
                }
            }
        }
        crate::metrics::METRICS
            .backend_addresses_refused_total
            .add(refused as u64);
        Ok(refused)
    }

    /// A Gateway backend's endpoints: only those the controller resolved,
    /// never DNS, where its name could find a Service. None yet: its share
    /// answers 503 until an instance of it reports.
    fn gateway_endpoints(&self, br: &BackendRef) -> Vec<Backend> {
        let endpoints: Vec<Backend> = self
            .endpoint_overrides
            .get(&(br.name.clone(), br.port))
            .into_iter()
            .flatten()
            .filter_map(|(ip, port)| Some(SocketAddr::new(ip.parse::<IpAddr>().ok()?, *port)))
            .map(|addr| Backend {
                action: BackendAction::ForwardProxied,
                ..backend_at(addr, br.weight, &br.name)
            })
            .collect();
        if endpoints.is_empty() {
            vec![Backend::unavailable(br.weight)]
        } else {
            endpoints
        }
    }

    /// One backend per endpoint of each ref, sharing the ref's weight. An
    /// invalid ref is never looked up: it keeps its weight as a rejecting
    /// stand-in.
    fn backends(&mut self, refs: &[BackendRef], what: &str) -> Result<Vec<Backend>> {
        let mut backends = Vec::new();
        let mut starts = Vec::with_capacity(refs.len());
        for br in refs {
            starts.push(backends.len());
            if br.tls.is_some() {
                tracing::error!(
                    "{} backend {}:{} is refused: only an HTTP rule reaches its backends over TLS",
                    what,
                    br.name,
                    br.port
                );
            }
            if br.invalid || br.tls.is_some() {
                backends.push(Backend::rejecting(br.weight));
            } else if br.is_gateway() {
                backends.extend(self.gateway_endpoints(br));
            } else {
                // PROXY v2 has a datagram form portail never sends.
                let action = if what == "UDP" {
                    BackendAction::Forward
                } else {
                    service_action(self.app_protocol(br))
                };
                let before = backends.len();
                let refused = self.endpoints(&br.name, br.port, what, |addr, name| {
                    backends.push(Backend {
                        action,
                        ..backend_at(addr, br.weight, name)
                    })
                })?;
                // Every address refused: its share fails, as a refused ref's,
                // rather than moving to the other refs.
                if refused > 0 && backends.len() == before {
                    backends.push(Backend::rejecting(br.weight));
                }
            }
        }
        share_weights(&mut backends, &starts);
        Ok(backends)
    }
}

/// The address a one-target backend (an ExternalName endpoint) uses: a
/// function of the address set, not of its order. A resolver that only
/// reorders the set keeps the pick, so the refresh swaps nothing until the
/// set changes. The resolver's first
/// address changed with every reorder.
/// Hashed with this process's own random keys rather than the smallest
/// address: each pod still picks its own member of the set, as the
/// resolver's rotation spread them before.
fn one_target(addrs: &[SocketAddr]) -> Option<SocketAddr> {
    static KEYS: std::sync::OnceLock<std::hash::RandomState> = std::sync::OnceLock::new();
    let keys = KEYS.get_or_init(std::hash::RandomState::new);
    addrs
        .iter()
        .copied()
        .max_by_key(|addr| std::hash::BuildHasher::hash_one(keys, addr))
}

/// A Service backend's connections open with a PROXY v2 header when its
/// port asks for one: a server reading it fails every connection without.
fn service_action(app_protocol: Option<&str>) -> BackendAction {
    if app_protocol == Some(PROXY_V2_APP_PROTOCOL) {
        BackendAction::ForwardProxied
    } else {
        BackendAction::Forward
    }
}

/// How an endpoint of a ref is spoken to: under the ref's policy, which
/// wins over its appProtocol; else over unverified TLS to an `https` port,
/// by the name the endpoint goes by; else in the clear.
fn proto_of(verify: &Option<Arc<Verify>>, https: bool, server_name: &str) -> BackendProto {
    match verify {
        Some(verify) => BackendProto::Verified(verify.clone()),
        None if https => BackendProto::Tls(server_name.into()),
        None => BackendProto::Plain,
    }
}

fn backend_at(socket_addr: SocketAddr, weight: u32, server_name: &str) -> Backend {
    Backend {
        socket_addr,
        weight,
        filters: vec![],
        proto: crate::proxy::backend_pool::BackendProto::Plain,
        server_name: server_name.to_string(),
        action: crate::routing::BackendAction::Forward,
    }
}

impl PortailConfig {
    /// Like [`Self::to_route_table`], but a route that fails its check, or a
    /// backendRef or mirror DNS cannot resolve, fails the build.
    pub fn to_route_table_strict(&self) -> Result<RouteTable> {
        self.build_route_table(
            BuildPolicy::Strict,
            &mut crate::routing::resolve_socket_addrs,
        )
    }

    /// Convert configuration to RouteTable for runtime use. What cannot be
    /// built is left out (see [`BuildPolicy::Lenient`]).
    pub fn to_route_table(&self) -> Result<RouteTable> {
        self.build_route_table(
            BuildPolicy::Lenient,
            &mut crate::routing::resolve_socket_addrs,
        )
    }

    pub(crate) fn build_route_table(
        &self,
        policy: BuildPolicy,
        lookup: &mut Lookup,
    ) -> Result<RouteTable> {
        use crate::routing;

        let mut resolver = Resolver {
            policy,
            lookup,
            seen: HashMap::new(),
            endpoint_overrides: &self.endpoint_overrides,
            app_protocols: &self.app_protocol_overrides,
            headless_target_ports: &self.headless_target_ports,
            dial_rules: self.dial_rules.as_ref(),
            backend_cas: &self.backend_cas,
            verifies: HashMap::new(),
        };
        let mut route_table = routing::RouteTable::new();

        tracing::debug!(
            "Converting {} HTTP routes to route table",
            self.http_routes.len()
        );

        for (route_idx, http_route) in self.http_routes.iter().enumerate() {
            tracing::debug!(
                "Processing HTTP route {}: {} hostnames, {} rules",
                route_idx,
                http_route.hostnames.len(),
                http_route.rules.len()
            );

            // Each route alone: one that fails is left out (lenient) and the
            // rest still goes live.
            let compiled = match super::compile::compile_http_route(http_route) {
                Ok(compiled) => compiled,
                Err(e) if policy == BuildPolicy::Strict => {
                    return Err(anyhow!("HTTP route {}: {}", route_idx, e));
                }
                Err(e) => {
                    tracing::warn!(
                        "Skipping HTTP route {} {:?} ({}): {}",
                        route_idx,
                        http_route.hostnames,
                        e.reason.as_str(),
                        e
                    );
                    continue;
                }
            };

            // Per-rule work once, however many listeners and hostnames.
            let mut rules = Vec::new();
            for (rule_idx, rule) in compiled.rules.iter().enumerate() {
                tracing::debug!(
                    "    Processing rule {}: {} matches, {} backend_refs",
                    rule_idx,
                    rule.matches.len(),
                    rule.source.backend_refs.len()
                );
                let backends = self.rule_backends(rule, &mut resolver)?;
                let filters = rule_filters(&rule.filters, &mut resolver)?;
                let timeouts = rule.source.timeouts.as_ref();
                let retry = rule.retry.as_ref();
                rules.extend(
                    rule.matches
                        .iter()
                        .map(|m| m.to_rule(&filters, &backends, timeouts, retry)),
                );
            }

            self.place_rules(&mut route_table.http, http_route, route_idx, "HTTP", &rules);
        }
        route_table.sort_http_routes();

        // gRPC routes, matched as HTTP routes on the request's
        // `/{service}/{method}` path, in their own scopes: a request goes to
        // them or to the HTTP ones by its content-type, never to both.
        for (route_idx, grpc_route) in self.grpc_routes.iter().enumerate() {
            // One that fails is left out (lenient) and the rest goes live.
            let refuse = |e: super::compile::RouteError| -> Result<()> {
                if policy == BuildPolicy::Strict {
                    return Err(anyhow!("gRPC route {}: {}", route_idx, e));
                }
                tracing::warn!(
                    "Skipping gRPC route {} {:?} ({}): {}",
                    route_idx,
                    grpc_route.hostnames,
                    e.reason.as_str(),
                    e
                );
                Ok(())
            };
            let (http, ranks) = match super::compile::grpc_as_http(grpc_route) {
                Ok(translated) => translated,
                Err(e) => {
                    refuse(e)?;
                    continue;
                }
            };
            let compiled = match super::compile::compile_http_route(&http) {
                Ok(compiled) => compiled,
                Err(e) => {
                    refuse(e)?;
                    continue;
                }
            };
            let mut rules = Vec::new();
            for (rule, rule_ranks) in compiled.rules.iter().zip(&ranks) {
                let backends = self.rule_backends(rule, &mut resolver)?;
                let filters = rule_filters(&rule.filters, &mut resolver)?;
                for (m, rank) in rule.matches.iter().zip(rule_ranks) {
                    let mut routing_rule = m.to_rule(&filters, &backends, None, None);
                    routing_rule.grpc_rank = *rank;
                    rules.push(routing_rule);
                }
            }
            self.place_rules(&mut route_table.grpc, &http, route_idx, "gRPC", &rules);
        }
        route_table.sort_grpc_routes();
        route_table.share_any_port_scopes_on(
            self.gateway
                .listeners
                .iter()
                .filter(|l| takes_http_routes(l))
                .map(|l| l.port),
        );

        self.convert_l4_routes(&mut route_table, &self.tcp_routes, false, &mut resolver)?;
        self.convert_l4_routes(&mut route_table, &self.udp_routes, true, &mut resolver)?;

        // Convert TLS routes (SNI-based), each into the scope of every TLS
        // passthrough listener its parentRefs attach to, its hostnames
        // intersected with the listener's as an HTTP route's are
        // (TLSRoute.hostnames: the others "MUST be ignored"). Without
        // parentRefs, one shared scope (port 0) every passthrough listener
        // searches after its own.
        for (route_idx, tls_route) in self.tls_routes.iter().enumerate() {
            let mut scopes: Vec<(u16, Option<&str>)> = if tls_route.parent_refs.is_empty() {
                vec![(0, None)]
            } else {
                find_listeners_for_route(&tls_route.parent_refs, &self.gateway)
                    .into_iter()
                    .filter(|l| l.is_tls_passthrough())
                    .map(|l| (l.port, l.hostname.as_deref()))
                    .collect()
            };
            scopes.sort_unstable();
            scopes.dedup();
            let scopes: Vec<(u16, Option<&str>, Vec<String>)> = scopes
                .into_iter()
                .filter_map(|(port, listener_hostname)| {
                    let hostnames = if tls_route.hostnames.is_empty() {
                        vec![listener_hostname.unwrap_or("*").to_string()]
                    } else {
                        intersect_hostnames(listener_hostname, &tls_route.hostnames)
                    };
                    if hostnames.is_empty() {
                        tracing::warn!(
                            "TLS route {} has no hostnames within listener {:?} on port {}, skipping",
                            route_idx,
                            listener_hostname,
                            port
                        );
                        return None;
                    }
                    Some((port, listener_hostname, hostnames))
                })
                .collect();
            if scopes.is_empty() {
                continue;
            }

            for rule in &tls_route.rules {
                let backends = resolver.backends(&rule.backend_refs, "TLS")?;
                for (port, listener_hostname, hostnames) in &scopes {
                    for hostname in hostnames {
                        route_table.add_tls_route_for_listener(
                            *port,
                            *listener_hostname,
                            hostname,
                            backends.clone(),
                        );
                    }
                }
            }
        }

        // Lenient leaves a bad entry out: trusting less closes connections,
        // trusting more would let a client name itself.
        let mut cidrs = Vec::new();
        for source in self
            .gateway
            .proxy_protocol
            .iter()
            .flat_map(|p| &p.trusted_sources)
        {
            match crate::proxy::proxy_protocol::Cidr::parse(source) {
                Ok(cidr) => cidrs.push(cidr),
                Err(e) if policy == BuildPolicy::Strict => {
                    return Err(anyhow!("proxyProtocol trustedSources: {}", e));
                }
                Err(e) => tracing::warn!("Skipping a PROXY protocol trusted source: {}", e),
            }
        }
        route_table.proxy_sources = crate::proxy::proxy_protocol::TrustedSources::new(cidrs);

        tracing::debug!("Route table conversion completed: {} HTTP listener scopes, {} TCP routes, {} UDP routes",
            route_table.http_scopes().count(), route_table.tcp_routes.len(), route_table.udp_routes.len());

        Ok(route_table)
    }
}

impl PortailConfig {
    /// `UdpRouteConfig` aliases `TcpRouteConfig`, so one signature serves
    /// both route lists; `is_udp` picks the socket family.
    ///
    /// Attachment is the same as for HTTP routes. A TCP or UDP listener
    /// carries one rule: rules have no match to choose between, so the
    /// first rule of the first route wins (routes come in precedence order,
    /// oldest first in Kubernetes mode, file order otherwise).
    fn convert_l4_routes(
        &self,
        route_table: &mut crate::routing::RouteTable,
        routes: &[TcpRouteConfig],
        is_udp: bool,
        resolver: &mut Resolver,
    ) -> Result<()> {
        let proto = if is_udp { "UDP" } else { "TCP" };
        for (route_idx, route) in routes.iter().enumerate() {
            let Some(rule) = route.rules.first() else {
                continue;
            };
            // TCPRoutes may also attach to TLS(Passthrough) listeners.
            let listeners: Vec<&ListenerConfig> =
                find_listeners_for_route(&route.parent_refs, &self.gateway)
                    .into_iter()
                    .filter(|l| {
                        if is_udp {
                            l.protocol == Protocol::UDP
                        } else {
                            matches!(l.protocol, Protocol::TCP | Protocol::TLS)
                        }
                    })
                    .collect();
            if listeners.is_empty() {
                continue;
            }
            let backends = resolver.backends(&rule.backend_refs, proto)?;
            for listener in listeners {
                let added = if is_udp {
                    route_table.add_udp_route(listener.port, backends.clone())
                } else {
                    route_table.add_tcp_route(listener.port, backends.clone())
                };
                if !added {
                    tracing::warn!(
                        "{} route {}: listener '{}' already carries an earlier route, skipping",
                        proto,
                        route_idx,
                        listener.name
                    );
                }
            }
        }
        Ok(())
    }
}

/// HTTP routes serve on HTTP and HTTPS listeners only: on a TCP port with
/// an HTTP route, the data plane waits for a request to sniff, and a
/// server-speaks-first client (SMTP, MySQL) hangs.
pub(crate) fn takes_http_routes(listener: &ListenerConfig) -> bool {
    matches!(listener.protocol, Protocol::HTTP | Protocol::HTTPS)
}

/// Listeners a route's parentRefs select, for every route kind in both
/// modes. In Kubernetes mode each ref names one listener the reconciler
/// accepted the route on; in a file config an unset sectionName or port
/// selects every listener.
fn find_listeners_for_route<'a>(
    parent_refs: &[ParentRef],
    gateway: &'a GatewayConfig,
) -> Vec<&'a ListenerConfig> {
    if parent_refs.is_empty() {
        return Vec::new();
    }

    let mut matched = Vec::new();
    for pr in parent_refs {
        let candidates = gateway.listeners.iter().filter(|l| pr.selects(l));

        for listener in candidates {
            if !matched
                .iter()
                .any(|l: &&ListenerConfig| l.name == listener.name)
            {
                matched.push(listener);
            }
        }
    }
    matched
}

impl PortailConfig {
    /// Place a route's compiled `rules` in `table`: once per listener its
    /// parentRefs attach it to, and per hostname it serves there.
    fn place_rules(
        &self,
        table: &mut crate::routing::RuleScopes,
        route: &HttpRouteConfig,
        route_idx: usize,
        kind: &str,
        rules: &[crate::routing::HttpRouteRule],
    ) {
        let matched_listeners: Vec<&ListenerConfig> =
            find_listeners_for_route(&route.parent_refs, &self.gateway)
                .into_iter()
                .filter(|l| takes_http_routes(l))
                .collect();

        // No parentRefs: route without gateway context. One pseudo-scope
        // on port 0, with no hostname constraint, so hostname
        // intersection passes routes through; the HTTP and HTTPS
        // listener ports share it, and no other port does
        // (`share_any_port_scopes_on`). One copy, not one per port.
        // Rate limiting rides the listener, so the pseudo-scope has
        // none. Refs that select no listener attach nowhere.
        type Scope<'a> = (
            u16,
            Option<&'a str>,
            &'a str,
            Option<std::sync::Arc<crate::rate_limit::Limiter>>,
        );
        let scopes: Vec<Scope> = if route.parent_refs.is_empty() {
            vec![(0, None, "", None)]
        } else {
            matched_listeners
                .iter()
                .map(|l| {
                    // Registry get-or-create, keyed on the listener
                    // identity: every rebuild re-attaches the same
                    // limiter, so bucket state survives table swaps.
                    let limiter = l.rate_limit.as_ref().map(|rl| {
                        crate::rate_limit::limiter_for(
                            l.port,
                            &l.name,
                            rl.requests_per_second,
                            rl.effective_burst(),
                        )
                    });
                    (l.port, l.hostname.as_deref(), l.name.as_str(), limiter)
                })
                .collect()
        };

        // For each scope, compute hostname intersection and add routes
        for (port, listener_hostname, listener_name, limiter) in scopes {
            let effective_hostnames = if route.hostnames.is_empty() {
                // Route has no hostnames = match all.
                // Use listener hostname if set, otherwise catch-all "*".
                vec![listener_hostname.unwrap_or("*").to_string()]
            } else {
                let hostnames = intersect_hostnames(listener_hostname, &route.hostnames);
                if hostnames.is_empty() {
                    tracing::warn!(
                        "{} route {} has no hostnames matching listener '{}' scope, skipping",
                        kind,
                        route_idx,
                        listener_name
                    );
                    continue;
                }
                hostnames
            };

            for hostname in &effective_hostnames {
                tracing::debug!(
                    "  Processing hostname: {} for listener {}:{} ({:?})",
                    hostname,
                    listener_name,
                    port,
                    listener_hostname
                );
                for rule in rules {
                    let mut routing_rule = rule.clone();
                    // Each inserted rule rotates over its backends alone,
                    // as when every insert compiled its own rule.
                    routing_rule.counter = Default::default();
                    routing_rule.limiter = limiter.clone();
                    routing_rule.route_index = route_idx as u32;
                    tracing::debug!(
                        "      Adding route: {} {} -> {} backends (listener {}:{:?})",
                        hostname,
                        routing_rule.path,
                        routing_rule.backends.len(),
                        port,
                        listener_hostname
                    );
                    table.push(port, listener_hostname, hostname, routing_rule);
                }
            }
        }
    }

    /// Backends of one compiled rule, resolved through `resolver`.
    fn rule_backends(&self, rule: &CompiledRule, resolver: &mut Resolver) -> Result<Vec<Backend>> {
        let mut backends = Vec::new();
        let mut starts = Vec::with_capacity(rule.source.backend_refs.len());
        // Not looked up, so not probed either: the redirect answers.
        if rule.source.redirects() {
            return Ok(backends);
        }
        for (backend_ref, backend_filters) in
            rule.source.backend_refs.iter().zip(&rule.backend_filters)
        {
            starts.push(backends.len());
            if backend_ref.invalid {
                backends.push(Backend::rejecting(backend_ref.weight));
                continue;
            }
            let Ok(verify) = resolver.verify(backend_ref) else {
                backends.push(Backend::rejecting(backend_ref.weight));
                continue;
            };
            if backend_ref.is_gateway() {
                for mut backend in resolver.gateway_endpoints(backend_ref) {
                    backend.filters = backend_filters.clone();
                    backends.push(backend);
                }
                continue;
            }

            let app_protocol = resolver.app_protocol(backend_ref);
            let https = app_protocol == Some("https");
            let action = service_action(app_protocol);
            // That connect writes the header and no TLS follows it.
            if verify.is_some() && action == BackendAction::ForwardProxied {
                tracing::error!(
                    "Backend {}:{} is refused: a port that takes a PROXY header is not reached over TLS",
                    backend_ref.name,
                    backend_ref.port
                );
                backends.push(Backend::rejecting(backend_ref.weight));
                continue;
            }
            let before = backends.len();
            let refused =
                resolver.endpoints(&backend_ref.name, backend_ref.port, "HTTP", |addr, name| {
                    let mut backend = backend_at(addr, backend_ref.weight, name);
                    backend.filters = backend_filters.clone();
                    backend.proto = proto_of(&verify, https, name);
                    backend.action = action;
                    backends.push(backend);
                })?;
            if refused > 0 && backends.len() == before {
                backends.push(Backend::rejecting(backend_ref.weight));
            }
        }
        share_weights(&mut backends, &starts);
        Ok(backends)
    }
}

/// Split each ref's weight over its addresses, a ref's being those from its
/// entry in `starts` to the next. A weight is the ref's share of requests
/// (HTTPBackendRef.weight): left on each address, a Service of three pods
/// drew three times its share.
fn share_weights(backends: &mut [Backend], starts: &[usize]) {
    use crate::routing::gcd;
    let ends = starts.iter().skip(1).copied().chain([backends.len()]);
    let runs: Vec<_> = starts
        .iter()
        .zip(ends)
        .map(|(&start, end)| start..end)
        .filter(|run| !run.is_empty() && backends[run.start].weight > 0)
        .collect();
    if runs.len() < 2 || runs.iter().all(|run| run.len() == 1) {
        return;
    }
    const MAX: u64 = u32::MAX as u64;
    let heaviest = runs.iter().map(|run| backends[run.start].weight as u64);
    let heaviest = heaviest.max().unwrap_or(1);
    // Exact when every count divides a scale that fits. Else as fine as a
    // u32 allows.
    let scale = runs
        .iter()
        .map(|run| run.len() as u64)
        .try_fold(1, |lcm, n| {
            Some(lcm / gcd(lcm, n) * n).filter(|lcm| lcm * heaviest <= MAX)
        })
        .unwrap_or(MAX / heaviest);
    let mut common = 0;
    for run in &runs {
        let n = run.len() as u64;
        let each = (backends[run.start].weight as u64 * scale / n).max(1);
        common = gcd(common, each);
        for backend in &mut backends[run.clone()] {
            backend.weight = each as u32;
        }
    }
    for backend in &mut backends[..] {
        backend.weight /= common as u32;
    }
}

/// Rule filters in the table's form. A mirror DNS cannot resolve is left
/// out when the policy is lenient: primary traffic never depends on it. A
/// mirror to a refused backend (`invalid`) is left out always, its share of
/// copies lost as a refused backend's share of requests fails.
fn rule_filters(
    filters: &[CompiledFilter],
    resolver: &mut Resolver,
) -> Result<Vec<crate::routing::HttpFilter>> {
    let mut out = Vec::with_capacity(filters.len());
    for f in filters {
        match f {
            CompiledFilter::Ready(filter) => out.push(filter.clone()),
            CompiledFilter::Mirror { backend, .. } if backend.invalid => {}
            CompiledFilter::Mirror { backend, fraction } => {
                // No copy at all, rather than one in the clear.
                let Ok(verify) = resolver.verify(backend) else {
                    continue;
                };
                let https = resolver.app_protocol(backend) == Some("https");
                // Copies go to one endpoint (HTTPRequestMirrorFilter.backendRef).
                // The smallest address, not the resolver's first: records
                // reordered between lookups would change the table, and the
                // refresh would swap on every tick.
                let mut smallest: Option<(SocketAddr, Box<str>)> = None;
                resolver.endpoints(
                    &backend.name,
                    backend.port,
                    "RequestMirror",
                    |addr, name| {
                        if smallest.as_ref().is_none_or(|(s, _)| addr < *s) {
                            smallest = Some((addr, name.into()));
                        }
                    },
                )?;
                if let Some((backend_addr, server_name)) = smallest {
                    let proto = proto_of(&verify, https, &server_name);
                    out.push(crate::routing::HttpFilter::RequestMirror {
                        backend_addr,
                        fraction: *fraction,
                        proto,
                    });
                }
            }
        }
    }
    Ok(out)
}

/// Check if a route hostname is within the scope of a listener hostname.
/// File-config hostnames are not validated to be lowercase, so normalize
/// before the shared case-exact predicate.
fn hostname_matches(listener_hostname: &str, route_hostname: &str) -> bool {
    crate::routing::hostnames_intersect(
        &listener_hostname.to_ascii_lowercase(),
        &route_hostname.to_ascii_lowercase(),
    )
}

/// Compute the intersection of listener hostname scope with route hostnames.
/// Returns the set of effective hostnames that result from the intersection.
/// Per Gateway API spec, the intersection is the more specific of the two:
///   - listener "very.specific.com" ∩ route "*.specific.com" → "very.specific.com"
///   - listener "*.example.com" ∩ route "foo.example.com" → "foo.example.com"
///   - listener "*.example.com" ∩ route "*.example.com" → "*.example.com"
fn intersect_hostnames(listener_hostname: Option<&str>, route_hostnames: &[String]) -> Vec<String> {
    match listener_hostname {
        None => {
            // No listener hostname -> all route hostnames are valid
            route_hostnames.to_vec()
        }
        Some(listener_hostname) => {
            let lh = listener_hostname.to_ascii_lowercase();
            route_hostnames
                .iter()
                .filter(|rh| hostname_matches(listener_hostname, rh))
                .map(|rh| {
                    let rh_lower = rh.to_ascii_lowercase();
                    // Return the more specific of the two hostnames
                    if rh_lower.starts_with("*.") && !lh.starts_with("*.") {
                        // Route is wildcard, listener is exact: use listener (more specific)
                        lh.clone()
                    } else if lh.starts_with("*.") && !rh_lower.starts_with("*.") {
                        // Listener is wildcard, route is exact: use route (more specific)
                        rh_lower
                    } else if rh_lower.len() >= lh.len() {
                        // Same type: nested wildcards intersect, the longer
                        // pattern is the narrower scope
                        rh_lower
                    } else {
                        lh.clone()
                    }
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::parsing::parse_duration;
    use super::super::*;
    use crate::proxy::backend_pool::BackendProto;
    use std::time::Duration;

    #[test]
    fn test_parse_duration() {
        assert_eq!(parse_duration("5").unwrap(), Duration::from_secs(5));
        assert_eq!(parse_duration("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(parse_duration("10s").unwrap(), Duration::from_secs(10));
        assert_eq!(parse_duration("2m").unwrap(), Duration::from_secs(120));
        assert_eq!(parse_duration("1h").unwrap(), Duration::from_secs(3600));

        assert!(parse_duration("invalid").is_err());
        assert!(parse_duration("-5s").is_err());
        assert!(parse_duration("1m-5s").is_err());
        assert!(parse_duration("").is_err());
        assert!(parse_duration("5x").is_err());
        assert_eq!(parse_duration("1.5s").unwrap(), Duration::from_millis(1500));
        assert_eq!(parse_duration("1m30s").unwrap(), Duration::from_secs(90));
    }

    /// A snapshot carries durations as text: 90s went out as "1m30s",
    /// which did not parse back, and 1.5s as "1s".
    #[test]
    fn durations_survive_their_text_form() {
        use super::super::parsing::format_duration;
        for d in [
            Duration::ZERO,
            Duration::from_nanos(7),
            Duration::from_micros(250),
            Duration::from_millis(1500),
            Duration::from_secs(90),
            Duration::from_secs(3661),
            Duration::new(3661, 1_002_003),
        ] {
            assert_eq!(parse_duration(&format_duration(&d)).unwrap(), d, "{d:?}");
        }
    }

    #[test]
    fn test_default_config() {
        let config = PortailConfig::default();
        assert!(config.validate().is_ok());
        assert!(!config.gateway.listeners.is_empty());
    }

    /// Collect every backend socket-address port in the route table (HTTP scopes).
    fn http_backend_ports(rt: &crate::routing::RouteTable) -> Vec<u16> {
        let mut ports = Vec::new();
        for scope in rt.http_scopes() {
            let entries = scope
                .http_routes
                .values()
                .chain(scope.wildcard_http_routes.values())
                .chain(scope.catch_all_http_routes.iter());
            for he in entries {
                for rule in he {
                    for b in &rule.backends {
                        ports.push(b.socket_addr.port());
                    }
                }
            }
        }
        ports
    }

    /// The controller's snapshot carries a config through JSON: a lost
    /// `invalid` would forward to a refused backend, a lost namespace would
    /// leave the ref without its PEMs.
    #[test]
    fn invalid_backends_and_cert_namespaces_survive_json() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [{
                "name": "h", "protocol": "HTTPS", "port": 443,
                "tls": {"mode": "Terminate", "certificateRefs": [{"name": "c", "namespace": "certs"}]}
            }]},
            "httpRoutes": [{"hostnames": ["a.example"], "rules": [{"backendRefs": [
                {"name": "127.0.0.1", "port": 8001, "invalid": true},
                {"name": "127.0.0.1", "port": 8002}
            ]}]}]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let again: PortailConfig =
            serde_json::from_str(&serde_json::to_string(&config).unwrap()).unwrap();
        let refs = &again.http_routes[0].rules[0].backend_refs;
        assert!(refs[0].invalid && !refs[1].invalid);
        let tls = again.gateway.listeners[0].tls.as_ref().unwrap();
        assert_eq!(tls.certificate_refs[0].namespace.as_deref(), Some("certs"));
    }

    #[test]
    fn headless_backend_connects_on_target_port() {
        // IP-literal backend name keeps this hermetic (no DNS). A headless service
        // has no VIP, so the data plane must connect to the resolved pod IP on the
        // Service targetPort, not the service port.
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":80}]},
            "httpRoutes": [{
                "hostnames": ["example.com"],
                "rules": [{"matches":[{"path":{"type":"PathPrefix","value":"/"}}],
                           "backendRefs":[{"name":"10.0.0.7","port":8080}]}]
            }]
        }"#;
        let mut config: PortailConfig = serde_json::from_str(json).unwrap();

        // No override (ClusterIP-style): keep the service port.
        let ports = http_backend_ports(&config.to_route_table().unwrap());
        assert_eq!(ports, vec![8080]);

        // Headless override maps service port 8080 -> targetPort 3000.
        config
            .headless_target_ports
            .insert(("10.0.0.7".to_string(), 8080), 3000);
        let ports = http_backend_ports(&config.to_route_table().unwrap());
        assert_eq!(
            ports,
            vec![3000],
            "headless backend must connect on the targetPort, not the service port"
        );
    }

    /// config-routing #7, file configs: a TCP route without sectionName
    /// passed validation, then vanished. It attaches like an HTTP route now,
    /// and on a shared listener the first route's first rule wins.
    #[test]
    fn test_l4_routes_attach_like_http_routes() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "db", "protocol": "TCP", "port": 5432},
                {"name": "cache", "protocol": "TCP", "port": 6379},
                {"name": "web", "protocol": "HTTP", "port": 8080}
            ]},
            "tcpRoutes": [
                {"parentRefs": [{"name": "g"}],
                 "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]},
                           {"backendRefs": [{"name": "127.0.0.1", "port": 7002}]}]},
                {"parentRefs": [{"name": "g", "sectionName": "db"}],
                 "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7003}]}]}
            ]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        let rt = config.to_route_table().unwrap();
        let backend_port = |port| rt.find_tcp_backends(port).unwrap()[0].socket_addr.port();
        assert_eq!(backend_port(5432), 7001);
        assert_eq!(backend_port(6379), 7001);
        assert!(rt.find_tcp_backends(8080).is_none());
    }

    /// A parentRef without sectionName put an HTTP route on every listener,
    /// TCP ones too: the TCP port then waited for a request to sniff, and a
    /// server-speaks-first client hung.
    #[test]
    fn http_routes_attach_to_http_and_https_listeners_only() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "web", "protocol": "HTTP", "port": 8080},
                {"name": "db", "protocol": "TCP", "port": 5432},
                {"name": "dns", "protocol": "UDP", "port": 5353}
            ]},
            "httpRoutes": [{"parentRefs": [{"name": "g"}], "hostnames": ["a.example.com"],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]}]}],
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "db"}],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7002}]}]}]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        let rt = config.to_route_table().unwrap();
        assert!(rt.has_http_routes(8080));
        assert!(!rt.has_http_routes(5432), "the TCP port must not sniff");
        assert!(!rt.has_http_routes(5353));
        assert!(rt.has_tcp_route(5432));

        // Its only ref naming a TCP listener, the route attaches nowhere.
        let mut on_tcp = config.clone();
        on_tcp.http_routes[0].parent_refs[0].section_name = Some("db".to_string());
        let err = on_tcp.validate().unwrap_err().to_string();
        assert!(
            err.contains("HTTP route 0: parentRef (sectionName: Some(\"db\")"),
            "{err}"
        );
        assert!(!on_tcp.to_route_table().unwrap().has_http_routes(5432));
    }

    /// A route with no parentRefs went to the any-port scope, which every
    /// port searches: the TCP port then waited to sniff, and a
    /// server-speaks-first client hung.
    #[test]
    fn a_route_without_parent_refs_serves_http_ports_only() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "web", "protocol": "HTTP", "port": 8080},
                {"name": "db", "protocol": "TCP", "port": 5432}
            ]},
            "httpRoutes": [{"hostnames": ["a.example.com"],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]}]}],
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "db"}],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7002}]}]}]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        assert!(rt.has_tcp_route(5432));
        assert!(!rt.has_http_routes(5432), "the TCP port must not sniff");
        let found = |port| {
            rt.find_http_route("a.example.com", "GET", "/", &[], "", port)
                .is_some()
        };
        assert!(found(8080));
        assert!(!found(5432));
    }

    /// A route without parentRefs went into one copy of itself per HTTP or
    /// HTTPS port: memory and build time grew with ports times rules. One
    /// shared scope now serves every such port, and no other.
    #[test]
    fn a_route_without_parent_refs_is_one_scope_for_every_http_port() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "a", "protocol": "HTTP", "port": 8080},
                {"name": "b", "protocol": "HTTP", "port": 8081},
                {"name": "s", "protocol": "HTTPS", "port": 8443,
                 "tls": {"mode": "Terminate", "certificateRefs": [{"name": "c"}]}},
                {"name": "db", "protocol": "TCP", "port": 5432},
                {"name": "raw", "protocol": "TCP", "port": 6000}
            ]},
            "httpRoutes": [{"hostnames": ["a.example.com"],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]}]}],
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "db"}],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7002}]}]}]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        assert_eq!(rt.http_scopes().count(), 1);
        for port in [8080, 8081, 8443] {
            assert!(rt.has_http_routes(port), "{port}");
            assert!(rt
                .find_http_route("a.example.com", "GET", "/", &[], "", port)
                .is_some());
        }
        for port in [5432, 6000] {
            assert!(!rt.has_http_routes(port), "{port}");
            assert!(rt
                .find_http_route("a.example.com", "GET", "/", &[], "", port)
                .is_none());
        }
    }

    /// A route without parentRefs competes with a port's own routes by
    /// precedence, as one route table would: the more specific hostname,
    /// then the more specific match, then the earlier route. The port's
    /// own scope was searched first, whole: its PathPrefix / took /api
    /// from an Exact /api, and its wildcard host an exact one.
    #[test]
    fn a_route_without_parent_refs_competes_by_precedence() {
        let route = |parent: bool, host: &str, kind: &str, path: &str, port: u16| {
            let parent_refs = if parent { r#"[{"name": "g"}]"# } else { "[]" };
            format!(
                r#"{{"parentRefs": {parent_refs}, "hostnames": ["{host}"],
                    "rules": [{{"matches": [{{"path": {{"type": "{kind}", "value": "{path}"}}}}],
                        "backendRefs": [{{"name": "127.0.0.1", "port": {port}}}]}}]}}"#
            )
        };
        let routes = [
            route(true, "a.example.com", "PathPrefix", "/", 7001),
            route(false, "a.example.com", "Exact", "/api", 7002),
            route(true, "*.example.com", "Exact", "/api/v1", 7003),
            route(false, "b.example.com", "PathPrefix", "/", 7004),
            route(false, "c.example.com", "PathPrefix", "/", 7005),
            route(true, "c.example.com", "PathPrefix", "/", 7006),
            route(true, "d.example.com", "PathPrefix", "/", 7007),
            route(false, "d.example.com", "PathPrefix", "/", 7008),
        ];
        let json = format!(
            r#"{{"gateway": {{"name": "g", "listeners": [{{"name": "web", "protocol": "HTTP", "port": 8080}}]}},
                "httpRoutes": [{}]}}"#,
            routes.join(",")
        );
        let config: PortailConfig = serde_json::from_str(&json).unwrap();
        let rt = config.to_route_table().unwrap();
        let backend = |host, path| {
            rt.find_http_route(host, "GET", path, &[], "", 8080)
                .map(|rule| rule.backends[0].socket_addr.port())
        };
        assert_eq!(backend("a.example.com", "/api"), Some(7002), "Exact first");
        assert_eq!(backend("a.example.com", "/other"), Some(7001));
        assert_eq!(
            backend("b.example.com", "/api/v1"),
            Some(7004),
            "exact host"
        );
        assert_eq!(backend("x.example.com", "/api/v1"), Some(7003));
        assert_eq!(backend("c.example.com", "/"), Some(7005), "earlier route");
        assert_eq!(backend("d.example.com", "/"), Some(7007), "earlier route");
    }

    /// TLSRoute.hostnames: "any TLSRoute hostnames that do not match the
    /// Listener hostname MUST be ignored". They went into the table as
    /// they were. A route with no hostnames matches its listener's, and
    /// went nowhere.
    #[test]
    fn a_tls_route_matches_only_within_its_listener() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "p", "protocol": "TLS", "port": 8443, "hostname": "*.example.com",
                 "tls": {"mode": "Passthrough"}},
                {"name": "q", "protocol": "TLS", "port": 9443, "hostname": "db.example.org",
                 "tls": {"mode": "Passthrough"}}
            ]},
            "tlsRoutes": [
                {"parentRefs": [{"name": "g", "sectionName": "p"}],
                 "hostnames": ["a.example.com", "b.other.org"],
                 "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]}]},
                {"parentRefs": [{"name": "g", "sectionName": "q"}],
                 "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7002}]}]}
            ]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let (selector, health) = (
            crate::routing::BackendSelector::new(),
            crate::proxy::health::HealthRegistry::new(),
        );
        let resolve = |sni, port, listener| {
            rt.resolve_tls_passthrough(Some(sni), port, listener, &selector, &health)
                .map(|b| b.socket_addr.port())
        };
        assert_eq!(
            resolve("a.example.com", 8443, Some("*.example.com")),
            Ok(7001)
        );
        assert_eq!(
            resolve("b.other.org", 8443, Some("*.example.com")),
            Err(crate::routing::PassthroughMiss::NoRoute)
        );
        assert_eq!(
            resolve("db.example.org", 9443, Some("db.example.org")),
            Ok(7002)
        );
    }

    /// A TLS route without parentRefs is one scope every passthrough
    /// listener searches after its own, on any port.
    #[test]
    fn a_tls_route_without_parent_refs_serves_every_passthrough_listener() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [
                {"name": "p", "protocol": "TLS", "port": 8443, "hostname": "*.example.com",
                 "tls": {"mode": "Passthrough"}},
                {"name": "q", "protocol": "TLS", "port": 9443, "tls": {"mode": "Passthrough"}}
            ]},
            "tlsRoutes": [{"hostnames": ["s.example.com"],
                 "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 7001}]}]}]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let (selector, health) = (
            crate::routing::BackendSelector::new(),
            crate::proxy::health::HealthRegistry::new(),
        );
        for (port, listener) in [(8443, Some("*.example.com")), (9443, None)] {
            let backend = rt
                .resolve_tls_passthrough(Some("s.example.com"), port, listener, &selector, &health)
                .map(|b| b.socket_addr.port());
            assert_eq!(backend, Ok(7001), "{port}");
        }
        assert_eq!(rt.tls_scopes.values().flatten().count(), 1);
    }

    #[test]
    fn test_json_deserialization() {
        let json = r#"{
            "gateway": {
                "name": "test-gateway",
                "listeners": [
                    {
                        "name": "http-9000",
                        "protocol": "HTTP",
                        "port": 9000
                    },
                    {
                        "name": "tcp-8080",
                        "protocol": "TCP",
                        "port": 8080
                    }
                ]
            }
        }"#;

        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());
        assert_eq!(config.gateway.listeners[0].port, 9000);
    }

    #[test]
    fn test_route_configuration() {
        let json = r#"{
            "gateway": {
                "name": "test-gateway",
                "listeners": [
                    {
                        "name": "http-8080",
                        "protocol": "HTTP",
                        "port": 8080
                    },
                    {
                        "name": "tcp-5432",
                        "protocol": "TCP",
                        "port": 5432
                    }
                ]
            },
            "httpRoutes": [
                {
                    "parentRefs": [
                        {
                            "name": "test-gateway",
                            "sectionName": "http-8080"
                        }
                    ],
                    "hostnames": ["api.example.com"],
                    "rules": [
                        {
                            "matches": [
                                {
                                    "path": {
                                        "type": "PathPrefix",
                                        "value": "/v1"
                                    }
                                }
                            ],
                            "backendRefs": [
                                {
                                    "name": "api-service",
                                    "port": 3000
                                }
                            ]
                        }
                    ]
                }
            ],
            "tcpRoutes": [
                {
                    "parentRefs": [
                        {
                            "name": "test-gateway",
                            "sectionName": "tcp-5432"
                        }
                    ],
                    "rules": [
                        {
                            "backendRefs": [
                                {
                                    "name": "db1-service",
                                    "port": 5432
                                },
                                {
                                    "name": "db2-service",
                                    "port": 5432
                                }
                            ]
                        }
                    ]
                }
            ]
        }"#;

        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());

        assert_eq!(config.gateway.name, "test-gateway");
        assert_eq!(config.gateway.listeners.len(), 2);

        assert_eq!(config.http_routes.len(), 1);
        assert_eq!(config.http_routes[0].hostnames[0], "api.example.com");
        assert_eq!(
            config.http_routes[0].rules[0].matches[0]
                .path
                .as_ref()
                .unwrap()
                .value,
            "/v1"
        );
        assert_eq!(
            config.http_routes[0].rules[0].backend_refs[0].name,
            "api-service"
        );
        assert_eq!(config.http_routes[0].rules[0].backend_refs[0].port, 3000);

        assert_eq!(config.tcp_routes.len(), 1);
        assert_eq!(config.tcp_routes[0].rules[0].backend_refs.len(), 2);
        assert_eq!(
            config.tcp_routes[0].rules[0].backend_refs[0].name,
            "db1-service"
        );
        assert_eq!(
            config.tcp_routes[0].rules[0].backend_refs[1].name,
            "db2-service"
        );
    }

    /// The committed example YAML files are embedded via include_str! and
    /// parsed here — schema drift in examples/standalone/ fails this test
    /// instead of silently rotting the documented examples.
    #[test]
    fn test_embedded_examples_parse_and_validate() {
        let minimal: PortailConfig =
            serde_yaml::from_str(crate::config::examples::MINIMAL_YAML).unwrap();
        assert!(minimal.validate().is_ok());
        assert_eq!(minimal.http_routes.len(), 1);
        assert_eq!(minimal.tcp_routes.len(), 0);

        let development: PortailConfig =
            serde_yaml::from_str(crate::config::examples::DEVELOPMENT_YAML).unwrap();
        assert!(development.validate().is_ok());
        assert_eq!(development.http_routes.len(), 8);
        assert_eq!(development.tcp_routes.len(), 1);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let config: PortailConfig =
            serde_yaml::from_str(crate::config::examples::MINIMAL_YAML).unwrap();

        let json = config.to_json_pretty().unwrap();
        let parsed_json: PortailConfig = serde_json::from_str(&json).unwrap();
        assert!(parsed_json.validate().is_ok());

        let yaml = config.to_yaml_pretty().unwrap();
        let parsed_yaml: PortailConfig = serde_yaml::from_str(&yaml).unwrap();
        assert!(parsed_yaml.validate().is_ok());
    }

    #[test]
    fn test_url_rewrite_json_deserialization() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/v1"}}],
                    "filters": [{"type": "URLRewrite", "urlRewrite": {"path": {"type": "ReplaceFullPath", "replaceFullPath": "/v2"}}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());
        assert!(matches!(
            config.http_routes[0].rules[0].filters[0],
            HttpRouteFilter::URLRewrite { ref config } if config.path.is_some()
        ));
    }

    #[test]
    fn test_url_rewrite_yaml_roundtrip() {
        let config: PortailConfig =
            serde_yaml::from_str(crate::config::examples::DEVELOPMENT_YAML).unwrap();
        let yaml = config.to_yaml_pretty().unwrap();
        let parsed: PortailConfig = serde_yaml::from_str(&yaml).unwrap();
        assert!(parsed.validate().is_ok());
        assert_eq!(parsed.http_routes.len(), 8);
    }

    #[test]
    fn test_request_mirror_json_deserialization() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/"}}],
                    "filters": [{"type": "RequestMirror", "requestMirror": {"backendRef": {"name": "127.0.0.1", "port": 9999}}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());
        assert!(matches!(
            config.http_routes[0].rules[0].filters[0],
            HttpRouteFilter::RequestMirror { .. }
        ));
    }

    #[test]
    fn test_url_rewrite_to_route_table() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/v1"}}],
                    "filters": [{"type": "URLRewrite", "urlRewrite": {"hostname": "new.example.com"}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let rule = rt
            .find_http_route("example.com", "GET", "/v1/test", &[], "", 8080)
            .unwrap();
        assert_eq!(rule.filters.len(), 1);
        assert!(
            matches!(&rule.filters[0], crate::routing::HttpFilter::URLRewrite { hostname: Some(h), .. } if h == "new.example.com")
        );
    }

    /// A file config may spell the scheme in any case (RFC 3986 3.1); the
    /// redirect must still write it, and compare it, in lowercase.
    #[test]
    fn test_redirect_scheme_any_case_reaches_the_table_lowercase() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/"}}],
                    "filters": [{"type": "RequestRedirect", "requestRedirect": {"scheme": "HTTPS", "statusCode": 301}}],
                    "backendRefs": []
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        let rt = config.to_route_table().unwrap();
        let rule = rt
            .find_http_route("example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert!(
            matches!(&rule.filters[0], crate::routing::HttpFilter::RequestRedirect { scheme: Some(s), .. } if s == "https"),
            "{:?}",
            rule.filters
        );
    }

    /// Callers that skip validate() (reconciler, DNS refresh) still cannot
    /// build a table whose filters would write CR/LF: the route stays out.
    #[test]
    fn test_route_table_build_rejects_injectable_filter() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/"}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001, "filters": [
                        {"type": "ResponseHeaderModifier", "responseHeaderModifier": {"set": [{"name": "X-A", "value": "a\r\nSet-Cookie: s=1"}]}}
                    ]}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        assert!(rt
            .find_http_route("example.com", "GET", "/", &[], "", 8080)
            .is_none());
        let err = config.to_route_table_strict().unwrap_err().to_string();
        assert!(
            err.starts_with(
                "HTTP route 0: rule 0: backendRef 0: filter 0: ResponseHeaderModifier set[0].value"
            ),
            "{}",
            err
        );
    }

    #[test]
    fn test_request_mirror_to_route_table() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/"}}],
                    "filters": [{"type": "RequestMirror", "requestMirror": {"backendRef": {"name": "127.0.0.1", "port": 9999}}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let rule = rt
            .find_http_route("example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert_eq!(rule.filters.len(), 1);
        if let crate::routing::HttpFilter::RequestMirror {
            backend_addr,
            fraction,
            ..
        } = &rule.filters[0]
        {
            assert_eq!(backend_addr.port(), 9999);
            assert_eq!(*fraction, crate::routing::Fraction::ALL); // default when no percent/fraction specified
        } else {
            panic!("expected RequestMirror filter");
        }
    }

    /// A refused mirror backend is never resolved: no copy goes to it. A
    /// file's `invalid: true` was ignored on a mirror and the copies went.
    #[test]
    fn an_invalid_mirror_backend_gets_no_copies() {
        let json = r#"{
            "gateway": {"name": "g", "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]},
            "httpRoutes": [{
                "parentRefs": [{"name": "g", "sectionName": "http"}],
                "hostnames": ["example.com"],
                "rules": [{
                    "filters": [{"type": "RequestMirror", "requestMirror": {
                        "backendRef": {"name": "127.0.0.1", "port": 9999, "invalid": true}}}],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        config.validate().unwrap();
        let rt = config.to_route_table_strict().unwrap();
        let rule = rt
            .find_http_route("example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert!(rule.filters.is_empty(), "{:?}", rule.filters.len());
        assert_eq!(rule.backends.len(), 1, "the route still serves");
    }

    #[test]
    fn test_https_listener_json_deserialization() {
        let json = r#"{
            "gateway": {
                "name": "tls-gw",
                "listeners": [
                    {
                        "name": "https",
                        "protocol": "HTTPS",
                        "port": 443,
                        "tls": {
                            "mode": "Terminate",
                            "certificateRefs": [{"name": "my-cert"}]
                        }
                    }
                ]
            }
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());

        let listener = &config.gateway.listeners[0];
        assert!(matches!(listener.protocol, Protocol::HTTPS));
        let tls = listener.tls.as_ref().unwrap();
        assert!(matches!(tls.mode, TlsMode::Terminate));
        assert_eq!(tls.certificate_refs[0].name, "my-cert");
    }

    #[test]
    fn test_tls_passthrough_listener_json_deserialization() {
        let json = r#"{
            "gateway": {
                "name": "tls-gw",
                "listeners": [
                    {
                        "name": "tls-passthrough",
                        "protocol": "TLS",
                        "port": 8443,
                        "tls": {
                            "mode": "Passthrough"
                        }
                    }
                ]
            }
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());

        let listener = &config.gateway.listeners[0];
        assert!(matches!(listener.protocol, Protocol::TLS));
        let tls = listener.tls.as_ref().unwrap();
        assert!(matches!(tls.mode, TlsMode::Passthrough));
        assert!(tls.certificate_refs.is_empty());
    }

    #[test]
    fn test_tls_config_yaml_roundtrip() {
        let config: PortailConfig =
            serde_yaml::from_str(crate::config::examples::DEVELOPMENT_YAML).unwrap();
        let yaml = config.to_yaml_pretty().unwrap();
        let parsed: PortailConfig = serde_yaml::from_str(&yaml).unwrap();
        assert!(parsed.validate().is_ok());

        // Find the HTTPS listener
        let https = parsed
            .gateway
            .listeners
            .iter()
            .find(|l| matches!(l.protocol, Protocol::HTTPS))
            .expect("development config should have HTTPS listener");
        let tls = https.tls.as_ref().unwrap();
        assert!(matches!(tls.mode, TlsMode::Terminate));
        assert_eq!(tls.certificate_refs[0].name, "example-cert");
    }

    #[test]
    fn test_tls_config_json_roundtrip() {
        let config: PortailConfig =
            serde_yaml::from_str(crate::config::examples::DEVELOPMENT_YAML).unwrap();
        let json = config.to_json_pretty().unwrap();
        let parsed: PortailConfig = serde_json::from_str(&json).unwrap();
        assert!(parsed.validate().is_ok());

        let https = parsed
            .gateway
            .listeners
            .iter()
            .find(|l| matches!(l.protocol, Protocol::HTTPS))
            .expect("development config should have HTTPS listener");
        assert_eq!(
            https.tls.as_ref().unwrap().certificate_refs[0].name,
            "example-cert"
        );
    }

    #[test]
    fn test_hostname_matches_wildcard_listener() {
        assert!(super::hostname_matches("*.example.com", "foo.example.com"));
        assert!(super::hostname_matches("*.example.com", "*.example.com"));
        assert!(!super::hostname_matches("*.example.com", "example.com"));
        assert!(!super::hostname_matches("*.example.com", "foo.other.com"));
    }

    #[test]
    fn test_hostname_matches_exact_listener() {
        assert!(super::hostname_matches("example.com", "example.com"));
        assert!(!super::hostname_matches("example.com", "foo.example.com"));
        assert!(!super::hostname_matches("example.com", "other.com"));
    }

    #[test]
    fn test_hostname_matches_is_case_insensitive() {
        assert!(super::hostname_matches("*.Example.COM", "foo.example.com"));
        assert!(super::hostname_matches(
            "API.example.com",
            "api.Example.com"
        ));
    }

    #[test]
    fn test_intersect_hostnames_nested_wildcards() {
        // Route wildcard inside the listener wildcard: keep the route pattern
        let result =
            super::intersect_hostnames(Some("*.example.com"), &["*.sub.example.com".to_string()]);
        assert_eq!(result, vec!["*.sub.example.com"]);
        // Listener narrower than the route: keep the listener pattern
        let result =
            super::intersect_hostnames(Some("*.sub.example.com"), &["*.example.com".to_string()]);
        assert_eq!(result, vec!["*.sub.example.com"]);
    }

    #[test]
    fn test_intersect_hostnames_no_listener_hostname() {
        let route_hostnames = vec!["a.com".to_string(), "b.com".to_string()];
        let result = super::intersect_hostnames(None, &route_hostnames);
        assert_eq!(result, route_hostnames);
    }

    #[test]
    fn test_intersect_hostnames_wildcard_listener_filters() {
        let route_hostnames = vec![
            "foo.example.com".to_string(),
            "bar.example.com".to_string(),
            "other.org".to_string(),
        ];
        let result = super::intersect_hostnames(Some("*.example.com"), &route_hostnames);
        assert_eq!(result, vec!["foo.example.com", "bar.example.com"]);
    }

    #[test]
    fn test_intersect_hostnames_exact_listener_restricts() {
        let route_hostnames = vec!["api.example.com".to_string(), "web.example.com".to_string()];
        let result = super::intersect_hostnames(Some("api.example.com"), &route_hostnames);
        assert_eq!(result, vec!["api.example.com"]);
    }

    /// The controller maps an ExternalName Service (FQDN, port) to its
    /// external name: that name is dialed, and the FQDN never looked up.
    #[test]
    fn test_external_name_endpoint_override_resolves() {
        let json = r#"{
            "gateway": {
                "name": "test-gw",
                "listeners": [{"name": "http", "protocol": "HTTP", "port": 8080}]
            },
            "httpRoutes": [{
                "parentRefs": [{"name": "test-gw", "sectionName": "http"}],
                "hostnames": ["proxy.example.com"],
                "rules": [{
                    "matches": [{"path": {"type": "PathPrefix", "value": "/"}}],
                    "backendRefs": [{"name": "external-api.default.svc", "port": 443}]
                }]
            }]
        }"#;
        let mut config: PortailConfig = serde_json::from_str(json).unwrap();
        assert!(config.validate().is_ok());

        config.endpoint_overrides.insert(
            ("external-api.default.svc".to_string(), 443),
            vec![("multi.svc".to_string(), 443)],
        );

        let (built, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let rt = built.unwrap();
        assert_eq!(calls, vec!["multi.svc:443"]);
        let rule = rt
            .find_http_route("proxy.example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        let dialed: Vec<_> = rule
            .backends
            .iter()
            .map(|b| (b.socket_addr, b.server_name.as_str()))
            .collect();
        // One address of the set: see one_target.
        let set: [std::net::SocketAddr; 2] =
            [([10, 0, 0, 1], 443).into(), ([10, 0, 0, 2], 443).into()];
        assert!(
            matches!(&dialed[..], [(addr, "multi.svc")] if set.contains(addr)),
            "{dialed:?}"
        );
    }

    /// One route whose regex does not compile used to fail the whole build:
    /// every Gateway in it stopped updating and went Programmed=False.
    #[test]
    fn one_bad_route_does_not_take_the_table_down() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [
                {"hostnames":["bad.example.com"],
                 "rules":[{"matches":[{"path":{"type":"RegularExpression","value":"/(?=x)"}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]},
                {"hostnames":["good.example.com"],
                 "rules":[{"matches":[{"path":{"type":"PathPrefix","value":"/"}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8002}]}]}
            ]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        assert!(rt
            .find_http_route("good.example.com", "GET", "/", &[], "", 8080)
            .is_some());
        assert!(rt
            .find_http_route("bad.example.com", "GET", "/x", &[], "", 8080)
            .is_none());

        let err = config.to_route_table_strict().unwrap_err().to_string();
        assert!(
            err.starts_with("HTTP route 0: rule 0: match 0: Invalid path regex '/(?=x)'"),
            "{err}"
        );
    }

    /// Unanchored, path regex `/api` matched `/static/api/x`, and header or
    /// query regex `v1` matched `xv1x`.
    #[test]
    fn regex_matches_are_full_matches() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [
                {"hostnames":["p.example.com"],
                 "rules":[{"matches":[{"path":{"type":"RegularExpression","value":"/api"}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]},
                {"hostnames":["h.example.com"],
                 "rules":[{"matches":[{"headers":[{"name":"x-v","type":"RegularExpression","value":"v1"}],
                                       "queryParams":[{"name":"q","type":"RegularExpression","value":"v1"}]}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]}
            ]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let found = |host, path, headers: &[u8], query| {
            rt.find_http_route(host, "GET", path, headers, query, 8080)
                .is_some()
        };
        assert!(found("p.example.com", "/api", b"", ""));
        assert!(!found("p.example.com", "/static/api/x", b"", ""));
        assert!(!found("p.example.com", "/api/x", b"", ""));
        assert!(found("h.example.com", "/", b"x-v: v1\r\n", "q=v1"));
        assert!(!found("h.example.com", "/", b"x-v: xv1x\r\n", "q=v1"));
        assert!(!found("h.example.com", "/", b"x-v: v1\r\n", "q=v1x"));
    }

    /// PathPrefix /abc/ did not match /abc.
    #[test]
    fn a_path_prefix_ignores_its_trailing_slash() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [
                {"hostnames":["p.example.com"],
                 "rules":[{"matches":[{"path":{"type":"PathPrefix","value":"/foo/"}}],
                           "filters":[{"type":"URLRewrite","urlRewrite":{"path":{"type":"ReplacePrefixMatch","replacePrefixMatch":"/xyz"}}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]},
                {"hostnames":["r.example.com"],
                 "rules":[{"matches":[{"path":{"type":"PathPrefix","value":"/"}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]}
            ]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let rt = config.to_route_table().unwrap();
        let rewrite = |path: &str| {
            let rule = rt.find_http_route("p.example.com", "GET", path, &[], "", 8080)?;
            let rewrite =
                crate::proxy::http_filters::extract_url_rewrite(&rule.filters, &rule.path, path)?;
            rewrite.path.map(|p| p.path)
        };
        // The ReplacePrefixMatch table of Gateway API v1.4.1, prefix /foo/.
        assert_eq!(rewrite("/foo/bar").as_deref(), Some("/xyz/bar"));
        assert_eq!(rewrite("/foo").as_deref(), Some("/xyz"));
        assert_eq!(rewrite("/foo/").as_deref(), Some("/xyz/"));
        assert_eq!(rewrite("/foobar"), None);

        let root = |path| {
            rt.find_http_route("r.example.com", "GET", path, &[], "", 8080)
                .is_some()
        };
        assert!(root("/") && root("/x") && root("/x/y"));
    }

    /// A rule with `matches: []`, or none at all, served nothing.
    #[test]
    fn a_rule_without_matches_matches_every_path() {
        for matches in [r#""matches":[],"#, ""] {
            let json = format!(
                r#"{{
                "gateway": {{"name":"g","listeners":[{{"name":"h","protocol":"HTTP","port":8080}}]}},
                "httpRoutes": [{{"hostnames":["e.example.com"],
                    "rules":[{{{matches}"backendRefs":[{{"name":"127.0.0.1","port":8001}}]}}]}}]
            }}"#
            );
            let config: PortailConfig = serde_json::from_str(&json).unwrap();
            let rt = config.to_route_table().unwrap();
            for path in ["/", "/anything/at/all"] {
                let rule = rt
                    .find_http_route("e.example.com", "GET", path, &[], "", 8080)
                    .unwrap_or_else(|| panic!("{matches:?} {path}: no route"));
                assert_eq!(rule.path_match_type, crate::routing::PathMatchType::Prefix);
            }
        }
    }

    /// Rounded to whole percents, fraction 1/1000 became 0%: it never mirrored.
    #[test]
    fn mirror_fraction_reaches_the_table_exact() {
        let fraction = |mirror: &str| {
            let json = format!(
                r#"{{
                "gateway": {{"name":"g","listeners":[{{"name":"h","protocol":"HTTP","port":8080}}]}},
                "httpRoutes": [{{"hostnames":["m.example.com"],
                    "rules":[{{"matches":[{{"path":{{"type":"PathPrefix","value":"/"}}}}],
                               "filters":[{{"type":"RequestMirror","requestMirror":{{"backendRef":{{"name":"127.0.0.1","port":9999}}{mirror}}}}}],
                               "backendRefs":[{{"name":"127.0.0.1","port":8001}}]}}]}}]
            }}"#
            );
            let config: PortailConfig = serde_json::from_str(&json).unwrap();
            let rt = config.to_route_table().unwrap();
            let rule = rt
                .find_http_route("m.example.com", "GET", "/", &[], "", 8080)
                .unwrap();
            match &rule.filters[..] {
                [crate::routing::HttpFilter::RequestMirror { fraction, .. }] => *fraction,
                other => panic!("{other:?}"),
            }
        };
        let exact = crate::routing::Fraction::new;
        assert_eq!(
            fraction(r#","fraction":{"numerator":1,"denominator":1000}"#),
            exact(1, 1000).unwrap()
        );
        assert_eq!(
            fraction(r#","fraction":{"numerator":1}"#),
            exact(1, 100).unwrap()
        );
        assert_eq!(fraction(r#","percent":25"#), exact(25, 100).unwrap());
        assert_eq!(fraction(""), crate::routing::Fraction::ALL);
    }

    /// IP literals resolve to themselves, `multi.svc` to two pods, any other
    /// name fails. Records every lookup.
    fn fake_dns(
        calls: &std::cell::RefCell<Vec<String>>,
        name: &str,
        port: u16,
    ) -> anyhow::Result<Vec<std::net::SocketAddr>> {
        calls.borrow_mut().push(format!("{name}:{port}"));
        let ips: Vec<std::net::IpAddr> = match name.parse() {
            Ok(ip) => vec![ip],
            Err(_) if name == "multi.svc" => vec![[10, 0, 0, 1].into(), [10, 0, 0, 2].into()],
            Err(_) => anyhow::bail!("NXDOMAIN"),
        };
        Ok(ips
            .into_iter()
            .map(|ip| std::net::SocketAddr::new(ip, port))
            .collect())
    }

    fn build_with_fake_dns(
        config: &PortailConfig,
        policy: super::BuildPolicy,
    ) -> (anyhow::Result<crate::routing::RouteTable>, Vec<String>) {
        let calls = std::cell::RefCell::new(vec![]);
        let built = config.build_route_table(policy, &mut |n, p| fake_dns(&calls, n, p));
        (built, calls.into_inner())
    }

    /// Each ref keeps its share whatever its number of addresses, exactly
    /// where a u32 allows; a lone ref and single addresses are left as is.
    #[test]
    fn a_refs_weight_is_split_over_its_addresses() {
        let split = |refs: &[(u32, usize)]| -> Vec<u32> {
            let (mut backends, mut starts) = (Vec::new(), Vec::new());
            for &(weight, addresses) in refs {
                starts.push(backends.len());
                backends.resize_with(backends.len() + addresses, || {
                    crate::routing::Backend::rejecting(weight)
                });
            }
            super::share_weights(&mut backends, &starts);
            backends.iter().map(|b| b.weight).collect()
        };
        assert_eq!(split(&[(1, 3), (1, 1)]), [1, 1, 1, 3]);
        assert_eq!(split(&[(90, 2), (10, 3)]), [27, 27, 2, 2, 2]);
        assert_eq!(split(&[(1, 3), (0, 2), (1, 1)]), [1, 1, 1, 0, 0, 3]);
        assert_eq!(split(&[(1, 2), (1, 0), (1, 1)]), [1, 1, 2], "no address");
        assert_eq!(split(&[(90, 1), (10, 1)]), [90, 10]);
        assert_eq!(split(&[(5, 3)]), [5, 5, 5]);
        assert_eq!(split(&[(5, 3), (0, 1)]), [5, 5, 5, 0]);
        assert!(split(&[]).is_empty());

        // Counts whose common multiple does not fit at the API's top weight.
        let refs = [(1_000_000, 97), (1_000_000, 89), (500_000, 83), (1, 7)];
        let weights = split(&refs);
        let shares: Vec<f64> = refs
            .iter()
            .scan(0, |at, &(_, n)| {
                let run = *at..*at + n;
                *at += n;
                Some(weights[run].iter().map(|&w| w as f64).sum())
            })
            .collect();
        for (share, want) in shares.iter().zip([1.0, 1.0, 0.5, 0.000001]) {
            let got = share / shares[0];
            assert!((got / want - 1.0).abs() < 0.01, "{got} for {want}");
        }
        const MAX: u32 = u32::MAX;
        assert_eq!(
            split(&[(MAX, 3), (1, 2)]),
            [MAX / 3, MAX / 3, MAX / 3, 1, 1]
        );
        assert_eq!(split(&[(MAX, 1), (MAX, 2)]), [MAX, MAX / 2, MAX / 2]);
    }

    /// HTTP and TCP rules alike: a Service of three pods drew three times
    /// the share of one of a single pod at the same weight. An invalid ref
    /// and a Gateway one keep a share of their own.
    #[test]
    fn equal_refs_draw_alike_whatever_their_pods() {
        let three = r#"{"name":"three","port":80}"#;
        let edge = r#"{"name":"edge","port":80,
            "group":"gateway.networking.k8s.io","kind":"Gateway"}"#;
        for (other, addresses) in [
            (r#"{"name":"one","port":80}"#, 1),
            (r#"{"name":"bad","port":80,"invalid":true}"#, 1),
            (edge, 2),
        ] {
            let json = format!(
                r#"{{
                "gateway": {{"name":"g","listeners":[
                    {{"name":"a","protocol":"HTTP","port":8080}},
                    {{"name":"t","protocol":"TCP","port":5432}}]}},
                "httpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"a"}}],
                    "rules":[{{"backendRefs":[{three}, {other}]}}]}}],
                "tcpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"t"}}],
                    "rules":[{{"backendRefs":[{three}, {other}]}}]}}]
                }}"#
            );
            let mut config: PortailConfig = serde_json::from_str(&json).unwrap();
            let edges = ["10.9.0.1", "10.9.0.2"].map(|ip| (ip.to_string(), 8080));
            config
                .endpoint_overrides
                .insert(("edge".to_string(), 80), edges.into());
            let mut lookup = |name: &str, port: u16| {
                let ips: &[u8] = if name == "three" { &[1, 2, 3] } else { &[9] };
                let at = |&ip: &u8| std::net::SocketAddr::from(([10, 0, 0, ip], port));
                Ok(ips.iter().map(at).collect())
            };
            let table = config
                .build_route_table(super::BuildPolicy::Lenient, &mut lookup)
                .unwrap();
            let rule = table
                .find_http_route("any.test", "GET", "/", &[], "", 8080)
                .unwrap();
            for backends in [&rule.backends[..], table.find_tcp_backends(5432).unwrap()] {
                assert_eq!(backends.len(), 3 + addresses, "{other}");
                let share = |b: &[crate::routing::Backend]| b.iter().map(|b| b.weight).sum::<u32>();
                assert_eq!(share(&backends[..3]), share(&backends[3..]), "{other}");
            }
        }
    }

    /// A Gateway backend dials only the endpoints the controller resolved,
    /// behind a PROXY header, and never asks DNS, where its name could find
    /// a Service. None resolved: an unavailable share (503), on every route
    /// kind, told apart from an invalid ref's (500).
    #[test]
    fn a_gateway_backend_takes_its_endpoints_from_the_controller_only() {
        let gateway_ref = r#"{"name":"edge.p.gateway","port":80,
            "group":"gateway.networking.k8s.io","kind":"Gateway"}"#;
        let json = format!(
            r#"{{
            "gateway": {{"name":"g","listeners":[
                {{"name":"a","protocol":"HTTP","port":8080}},
                {{"name":"t","protocol":"TCP","port":5432}}]}},
            "httpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"a"}}],
                "rules":[{{"backendRefs":[{gateway_ref}]}}]}}],
            "tcpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"t"}}],
                "rules":[{{"backendRefs":[{gateway_ref}]}}]}}]
            }}"#
        );
        let mut config: PortailConfig = serde_json::from_str(&json).unwrap();
        let (table, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let table = table.unwrap();
        assert!(calls.is_empty(), "{calls:?}");
        let tcp = table.find_tcp_backends(5432).unwrap();
        assert_eq!(tcp.len(), 1);
        assert_eq!(tcp[0].action, crate::routing::BackendAction::Unavailable);

        let mut invalid = config.clone();
        invalid.tcp_routes[0].rules[0].backend_refs[0].invalid = true;
        let (table, _) = build_with_fake_dns(&invalid, super::BuildPolicy::Strict);
        let tcp = table.unwrap().find_tcp_backends(5432).unwrap().to_vec();
        assert_eq!(tcp[0].action, crate::routing::BackendAction::Reject);

        config.endpoint_overrides.insert(
            ("edge.p.gateway".into(), 80),
            vec![("10.250.0.7".into(), 8000), ("10.250.0.8".into(), 8000)],
        );
        let (table, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let table = table.unwrap();
        assert!(calls.is_empty(), "{calls:?}");
        let tcp = table.find_tcp_backends(5432).unwrap();
        let addrs: Vec<String> = tcp.iter().map(|b| b.socket_addr.to_string()).collect();
        assert_eq!(addrs, ["10.250.0.7:8000", "10.250.0.8:8000"]);
        assert!(tcp.iter().all(
            |b| b.action == crate::routing::BackendAction::ForwardProxied
                && matches!(b.proto, BackendProto::Plain)
        ));
        let rule = table
            .find_http_route("x", "GET", "/", b"", "", 8080)
            .expect("the HTTP rule");
        assert_eq!(rule.backends.len(), 2);
        assert!(rule
            .backends
            .iter()
            .all(|b| b.action == crate::routing::BackendAction::ForwardProxied));
    }

    /// A Gateway on transit 10.250.0.0/16 with routes to `head.p.svc`, a
    /// headless Service whose Endpoints its tenant writes, as TCP, HTTP and
    /// mirror backends; plus `vip.p.svc`, a ClusterIP Service.
    fn tenant_routes(rules: Option<super::super::DialRules>) -> PortailConfig {
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [
                {"name": "a", "protocol": "HTTP", "port": 8080},
                {"name": "t", "protocol": "TCP", "port": 5432},
                {"name": "v", "protocol": "TCP", "port": 5433}]},
            "httpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "a"}],
                "rules": [{"filters": [{"type": "RequestMirror", "requestMirror":
                        {"backendRef": {"name": "head.p.svc", "port": 80}}}],
                    "backendRefs": [{"name": "head.p.svc", "port": 80}]}]}],
            "tcpRoutes": [
                {"parentRefs": [{"name": "g", "sectionName": "t"}],
                    "rules": [{"backendRefs": [{"name": "head.p.svc", "port": 80}]}]},
                {"parentRefs": [{"name": "g", "sectionName": "v"}],
                    "rules": [{"backendRefs": [{"name": "vip.p.svc", "port": 80}]}]}],
        }))
        .unwrap();
        config
            .headless_target_ports
            .insert(("head.p.svc".into(), 80), 8080);
        config.dial_rules = rules.map(|mut rules| {
            rules.cluster_ip.insert("vip.p.svc".into());
            rules
        });
        config
    }

    fn transit() -> Option<super::super::DialRules> {
        Some(super::super::DialRules {
            refused: vec![crate::proxy::proxy_protocol::Cidr::covering("10.250.0.0/16").unwrap()],
            ..Default::default()
        })
    }

    /// Builds `config` with each name answering its addresses, an IP literal
    /// itself, and any other name NXDOMAIN.
    fn answering(config: &PortailConfig, names: &[(&str, &[&str])]) -> crate::routing::RouteTable {
        config
            .build_route_table(super::BuildPolicy::Lenient, &mut |name, port| {
                let ips: Vec<std::net::IpAddr> = match names.iter().find(|(n, _)| *n == name) {
                    Some((_, answers)) => answers.iter().map(|a| a.parse().unwrap()).collect(),
                    None => vec![name.parse()?],
                };
                Ok(ips
                    .into_iter()
                    .map(|ip| std::net::SocketAddr::new(ip, port))
                    .collect())
            })
            .unwrap()
    }

    /// [`answering`], `head.p.svc` answering `head` and `vip.p.svc` its
    /// ClusterIP 172.30.0.10.
    fn with_answers(config: &PortailConfig, head: &[&str]) -> crate::routing::RouteTable {
        answering(
            config,
            &[("head.p.svc", head), ("vip.p.svc", &["172.30.0.10"])],
        )
    }

    fn tcp_addrs(table: &crate::routing::RouteTable, port: u16) -> Vec<String> {
        table
            .find_tcp_backends(port)
            .unwrap()
            .iter()
            .map(|b| match b.action {
                crate::routing::BackendAction::Reject => "rejected".to_string(),
                _ => b.socket_addr.to_string(),
            })
            .collect()
    }

    fn mirrored(table: &crate::routing::RouteTable) -> Vec<String> {
        let rule = table
            .find_http_route("x", "GET", "/", b"", "", 8080)
            .unwrap();
        rule.filters
            .iter()
            .filter_map(|f| match f {
                crate::routing::HttpFilter::RequestMirror { backend_addr, .. } => {
                    Some(backend_addr.to_string())
                }
                _ => None,
            })
            .collect()
    }

    /// A headless answer inside an attached network is never dialed, on any
    /// route kind or mirror; a ref left with none fails its share, and an
    /// IPv4-mapped answer is the same address.
    #[test]
    fn a_headless_answer_inside_an_attached_network_is_refused() {
        let config = tenant_routes(transit());
        let before = crate::metrics::METRICS
            .backend_addresses_refused_total
            .get();
        for inside in ["10.250.0.9", "::ffff:10.250.0.9"] {
            let table = with_answers(&config, &[inside]);
            assert_eq!(tcp_addrs(&table, 5432), ["rejected"], "{inside}");
            let rule = table
                .find_http_route("x", "GET", "/", b"", "", 8080)
                .unwrap();
            assert_eq!(rule.backends.len(), 1, "{inside}");
            assert_eq!(
                rule.backends[0].action,
                crate::routing::BackendAction::Reject
            );
            assert!(mirrored(&table).is_empty(), "{inside}");
        }
        assert!(
            crate::metrics::METRICS
                .backend_addresses_refused_total
                .get()
                >= before + 6
        );

        let table = with_answers(&config, &["10.250.0.9", "10.128.0.5"]);
        assert_eq!(tcp_addrs(&table, 5432), ["10.128.0.5:8080"]);
        assert_eq!(mirrored(&table), ["10.128.0.5:8080"]);
        assert_eq!(tcp_addrs(&table, 5433), ["172.30.0.10:80"]);
    }

    /// The DNS refresh rebuilds through the same rules: a name that
    /// re-resolves into an attached network is refused on the next build.
    #[test]
    fn a_re_resolution_into_an_attached_network_is_refused() {
        let config = tenant_routes(transit());
        assert_eq!(
            tcp_addrs(&with_answers(&config, &["10.128.0.5"]), 5432),
            ["10.128.0.5:8080"]
        );
        assert_eq!(
            tcp_addrs(&with_answers(&config, &["10.250.0.5"]), 5432),
            ["rejected"]
        );
    }

    /// A Gateway backend is meant to be dialed on the network both share.
    #[test]
    fn a_gateway_backend_inside_an_attached_network_is_served() {
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "t", "protocol": "TCP", "port": 5432}]},
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "t"}],
                "rules": [{"backendRefs": [{"name": "edge.p.gateway", "port": 80,
                    "group": "gateway.networking.k8s.io", "kind": "Gateway"}]}]}],
        }))
        .unwrap();
        config.endpoint_overrides.insert(
            ("edge.p.gateway".into(), 80),
            vec![("10.250.0.7".into(), 8000)],
        );
        config.dial_rules = transit();
        let table = config.to_route_table().unwrap();
        let tcp = table.find_tcp_backends(5432).unwrap();
        assert_eq!(tcp[0].socket_addr.to_string(), "10.250.0.7:8000");
        assert_eq!(tcp[0].action, crate::routing::BackendAction::ForwardProxied);
    }

    /// A Service port whose appProtocol asks for PROXY v2 gets it on TCP,
    /// TLS passthrough and HTTP, never on UDP; `https` keeps its own meaning.
    #[test]
    fn a_proxy_v2_service_port_is_proxied_except_over_udp() {
        let route = |listener: &str, svc: &str| {
            serde_json::json!({"parentRefs": [{"name": "g", "sectionName": listener}],
                "rules": [{"backendRefs": [{"name": svc, "port": 8443}]}]})
        };
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [
                {"name": "a", "protocol": "HTTP", "port": 8080},
                {"name": "t", "protocol": "TCP", "port": 5432},
                {"name": "p", "protocol": "TLS", "port": 8443, "tls": {"mode": "Passthrough"}},
                {"name": "d", "protocol": "UDP", "port": 5353},
                {"name": "w", "protocol": "TCP", "port": 5433}]},
            "httpRoutes": [route("a", "idm.p.svc")],
            "tcpRoutes": [route("t", "idm.p.svc"), route("w", "web.p.svc")],
            "tlsRoutes": [{"parentRefs": [{"name": "g", "sectionName": "p"}],
                "hostnames": ["idm.example.com"],
                "rules": [{"backendRefs": [{"name": "idm.p.svc", "port": 8443}]}]}],
            "udpRoutes": [route("d", "idm.p.svc")],
        }))
        .unwrap();
        config
            .app_protocol_overrides
            .insert(("idm.p.svc".into(), 8443), PROXY_V2_APP_PROTOCOL.into());
        config
            .app_protocol_overrides
            .insert(("web.p.svc".into(), 8443), "https".into());
        let table = answering(
            &config,
            &[
                ("idm.p.svc", &["10.128.0.5"]),
                ("web.p.svc", &["10.128.0.6"]),
            ],
        );
        use crate::routing::BackendAction::{Forward, ForwardProxied};

        let tcp = &table.find_tcp_backends(5432).unwrap()[0];
        assert_eq!(tcp.action, ForwardProxied);
        assert!(matches!(tcp.proto, BackendProto::Plain));
        let (selector, health) = (
            crate::routing::BackendSelector::new(),
            crate::proxy::health::HealthRegistry::new(),
        );
        let tls = table
            .resolve_tls_passthrough(Some("idm.example.com"), 8443, None, &selector, &health)
            .unwrap();
        assert_eq!(tls.action, ForwardProxied);
        let http = &table
            .find_http_route("x", "GET", "/", b"", "", 8080)
            .expect("the HTTP rule")
            .backends[0];
        assert_eq!(http.action, ForwardProxied);
        assert!(matches!(http.proto, BackendProto::Plain));
        assert_eq!(table.find_udp_backends(5353).unwrap()[0].action, Forward);
        assert_eq!(table.find_tcp_backends(5433).unwrap()[0].action, Forward);
    }

    /// Allowed: an attached network serves, the pod's own addresses never.
    #[test]
    fn allowed_serves_an_attached_network_but_never_the_pods_own_addresses() {
        let config = tenant_routes(Some(super::super::DialRules::default()));
        let table = with_answers(&config, &["10.250.0.9"]);
        assert_eq!(tcp_addrs(&table, 5432), ["10.250.0.9:8080"]);
        let table = with_answers(&config, &["127.0.0.1"]);
        assert_eq!(tcp_addrs(&table, 5432), ["rejected"]);
    }

    /// An attached network with no CIDRs read: no direct answer can be told
    /// outside it, while a ClusterIP still serves.
    #[test]
    fn an_unresolved_attached_network_refuses_direct_addresses() {
        let mut config = tenant_routes(Some(super::super::DialRules {
            unresolved: true,
            ..Default::default()
        }));
        let table = with_answers(&config, &["10.128.0.5"]);
        assert_eq!(tcp_addrs(&table, 5432), ["rejected"]);
        assert_eq!(tcp_addrs(&table, 5433), ["172.30.0.10:80"]);

        // An older controller marks nothing: every name is dialed directly.
        config.dial_rules.as_mut().unwrap().cluster_ip.clear();
        let table = with_answers(&config, &["10.128.0.5"]);
        assert_eq!(tcp_addrs(&table, 5433), ["rejected"]);
    }

    /// An ExternalName Service without ports gets no override: its name
    /// answers what its target does, dialed as is. A name the controller
    /// marked as a ClusterIP's that turns special since (a Service turned
    /// ExternalName, re-resolved by the DNS refresh) is refused too.
    #[test]
    fn an_unmarked_or_flipped_name_answering_the_pods_own_address_is_refused() {
        let config = tenant_routes(Some(super::super::DialRules::default()));
        let table = answering(
            &config,
            &[
                ("head.p.svc", &["10.128.0.5"]),
                ("vip.p.svc", &["169.254.169.254"]),
            ],
        );
        assert_eq!(tcp_addrs(&table, 5433), ["rejected"]);

        let mut portless: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "t", "protocol": "TCP", "port": 5432}]},
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "t"}],
                "rules": [{"backendRefs": [{"name": "ext.p.svc", "port": 80}]}]}],
        }))
        .unwrap();
        portless.dial_rules = Some(super::super::DialRules::default());
        let table = answering(&portless, &[("ext.p.svc", &["169.254.169.254"])]);
        assert_eq!(tcp_addrs(&table, 5432), ["rejected"]);
        let table = answering(&portless, &[("ext.p.svc", &["203.0.113.9"])]);
        assert_eq!(tcp_addrs(&table, 5432), ["203.0.113.9:80"]);
    }

    /// A backend named by an IP address is a test's or a hand-made
    /// snapshot's: it goes unchecked.
    #[test]
    fn a_literal_backend_name_is_served_from_a_snapshot() {
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "t", "protocol": "TCP", "port": 5432}]},
            "tcpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "t"}],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 9}]}]}],
        }))
        .unwrap();
        config.dial_rules = Some(super::super::DialRules {
            unresolved: true,
            ..transit().unwrap()
        });
        assert_eq!(tcp_addrs(&answering(&config, &[]), 5432), ["127.0.0.1:9"]);
    }

    /// From the controller, an answer the pod would dial itself is refused;
    /// a standalone file's backends are its owner's, loopback included.
    #[test]
    fn the_pods_own_addresses_are_refused_from_the_controller_only() {
        let from_controller = tenant_routes(Some(super::super::DialRules::default()));
        let standalone = tenant_routes(None);
        for special in [
            "127.0.0.1",
            "::1",
            "169.254.169.254",
            "fe80::1",
            "224.0.0.1",
            "0.0.0.0",
        ] {
            let table = with_answers(&from_controller, &[special]);
            assert_eq!(tcp_addrs(&table, 5432), ["rejected"], "{special}");
            let table = with_answers(&standalone, &[special]);
            assert_ne!(tcp_addrs(&table, 5432), ["rejected"], "{special}");
        }
        // An ExternalName Service answering loopback is refused too.
        let mut external = tenant_routes(Some(super::super::DialRules::default()));
        external
            .endpoint_overrides
            .insert(("vip.p.svc".into(), 80), vec![("127.0.0.1".into(), 80)]);
        assert_eq!(tcp_addrs(&with_answers(&external, &[]), 5433), ["rejected"]);
    }

    /// Two listeners, two hostnames, two rules on one backend, plus TCP and
    /// TLS routes on it.
    fn shared_backend_config(http_backend: &str) -> PortailConfig {
        let json = format!(
            r#"{{
            "gateway": {{"name":"g","listeners":[
                {{"name":"a","protocol":"HTTP","port":8080}},
                {{"name":"b","protocol":"HTTP","port":8081}},
                {{"name":"t","protocol":"TCP","port":5432}},
                {{"name":"p","protocol":"TLS","port":8443,"tls":{{"mode":"Passthrough"}}}}]}},
            "httpRoutes": [{{
                "parentRefs": [{{"name":"g","sectionName":"a"}},{{"name":"g","sectionName":"b"}}],
                "hostnames": ["x.example.com","y.example.com"],
                "rules": [
                    {{"matches":[{{"path":{{"type":"PathPrefix","value":"/a"}}}}],"backendRefs":[{{"name":"{b}","port":80}}]}},
                    {{"matches":[{{"path":{{"type":"PathPrefix","value":"/b"}}}}],"backendRefs":[{{"name":"multi.svc","port":80}}]}}
                ]}}],
            "tcpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"t"}}],"rules":[{{"backendRefs":[{{"name":"multi.svc","port":80}}]}}]}}],
            "tlsRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"p"}}],"hostnames":["s.example.com"],"rules":[{{"backendRefs":[{{"name":"multi.svc","port":80}}]}}]}}]
        }}"#,
            b = http_backend
        );
        serde_json::from_str(&json).unwrap()
    }

    /// Strict used to look every backend up twice (a pre-check, then the
    /// build), and the build once per rule x hostname x listener.
    #[test]
    fn each_backend_name_is_looked_up_once_per_build() {
        let config = shared_backend_config("multi.svc");
        let (built, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let rt = built.unwrap();
        assert_eq!(calls, vec!["multi.svc:80"]);
        let rule = rt
            .find_http_route("y.example.com", "GET", "/a", &[], "", 8081)
            .unwrap();
        assert_eq!(rule.backends.len(), 2);
        assert_eq!(rt.find_tcp_backends(5432).unwrap().len(), 2);
    }

    /// A redirect rule never forwards: its backendRefs are not looked up,
    /// and it carries no backend for health to probe. A dead name beside a
    /// redirect failed a strict build.
    #[test]
    fn a_redirect_rule_leaves_its_backend_refs_alone() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [{
                "parentRefs": [{"name":"g"}],
                "hostnames": ["r.example.com"],
                "rules": [{"filters":[{"type":"RequestRedirect","requestRedirect":{"scheme":"https"}}],
                           "backendRefs":[{"name":"dead.svc","port":80}]}]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let (built, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let rt = built.unwrap();
        assert_eq!(calls, Vec::<String>::new());
        let rule = rt
            .find_http_route("r.example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert!(rule.backends.is_empty());
    }

    #[test]
    fn strict_build_fails_on_a_dead_backend_lenient_skips_it() {
        let config = shared_backend_config("dead.svc");
        let (built, calls) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let err = built.unwrap_err().to_string();
        assert!(
            err.starts_with("HTTP backend dead.svc:80 failed to resolve: NXDOMAIN"),
            "{err}"
        );
        assert_eq!(calls, vec!["dead.svc:80"]);

        let (built, calls) = build_with_fake_dns(&config, super::BuildPolicy::Lenient);
        let rt = built.unwrap();
        assert_eq!(calls, vec!["dead.svc:80", "multi.svc:80"]);
        let dead = rt
            .find_http_route("x.example.com", "GET", "/a", &[], "", 8080)
            .unwrap();
        assert!(dead.backends.is_empty());
        let live = rt
            .find_http_route("x.example.com", "GET", "/b", &[], "", 8080)
            .unwrap();
        assert_eq!(live.backends.len(), 2);
    }

    /// The DNS refresh swaps a table that dials other addresses: a resolver
    /// that only reorders a mirror's records must not move the mirror.
    #[test]
    fn a_mirror_keeps_its_address_when_dns_reorders_records() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [{
                "hostnames": ["m.example.com"],
                "rules": [{"matches":[{"path":{"type":"PathPrefix","value":"/"}}],
                           "filters":[{"type":"RequestMirror","requestMirror":{"backendRef":{"name":"mirror.svc","port":9999}}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();
        let build = |order: [[u8; 4]; 2]| {
            let mut lookup = |name: &str, port| -> anyhow::Result<Vec<std::net::SocketAddr>> {
                Ok(match name.parse::<std::net::IpAddr>() {
                    Ok(ip) => vec![std::net::SocketAddr::new(ip, port)],
                    Err(_) => order.map(|ip| (ip, port).into()).to_vec(),
                })
            };
            config
                .build_route_table(super::BuildPolicy::Lenient, &mut lookup)
                .unwrap()
        };
        let one = build([[10, 0, 0, 2], [10, 0, 0, 1]]);
        let other = build([[10, 0, 0, 1], [10, 0, 0, 2]]);
        assert!(one.dials_as(&other));
        let rule = one
            .find_http_route("m.example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert!(
            matches!(&rule.filters[..], [crate::routing::HttpFilter::RequestMirror { backend_addr, .. }]
                if *backend_addr == ([10, 0, 0, 1], 9999).into()),
            "{:?}",
            rule.filters
        );
    }

    /// An ExternalName endpoint took the resolver's first address: an answer
    /// that only reordered the set changed the table, and the DNS refresh
    /// swapped it on most ticks.
    #[test]
    fn an_external_name_keeps_its_address_while_its_set_stands() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [{
                "hostnames": ["x.example.com", "y.example.com"],
                "rules": [{"backendRefs":[{"name":"ext.default.svc","port":443}]}]
            }]
        }"#;
        let mut config: PortailConfig = serde_json::from_str(json).unwrap();
        config.endpoint_overrides.insert(
            ("ext.default.svc".to_string(), 443),
            vec![("api.example.org".to_string(), 443)],
        );
        let build = |answer: &[u8]| {
            let mut lookup = |name: &str, port| -> anyhow::Result<Vec<std::net::SocketAddr>> {
                assert_eq!(name, "api.example.org");
                Ok(answer
                    .iter()
                    .map(|&i| ([10, 0, 0, i], port).into())
                    .collect())
            };
            config
                .build_route_table(super::BuildPolicy::Lenient, &mut lookup)
                .unwrap()
        };
        let picked = |rt: &crate::routing::RouteTable| {
            rt.find_http_route("y.example.com", "GET", "/", &[], "", 8080)
                .unwrap()
                .backends[0]
                .socket_addr
        };

        let table = build(&[1, 2, 3]);
        for order in [[2, 3, 1], [3, 1, 2], [3, 2, 1]] {
            let reordered = build(&order);
            assert_eq!(picked(&reordered), picked(&table), "{order:?}");
            assert!(reordered.dials_as(&table));
        }

        let std::net::IpAddr::V4(ip) = picked(&table).ip() else {
            unreachable!()
        };
        let rest: Vec<u8> = [1, 2, 3]
            .into_iter()
            .filter(|&i| i != ip.octets()[3])
            .collect();
        let moved = build(&rest);
        assert_ne!(picked(&moved), picked(&table), "the picked address left");
        assert!(!moved.dials_as(&table));
    }

    /// A mirror DNS cannot resolve used to fail the whole lenient build, so
    /// every route of the Gateway stopped updating.
    #[test]
    fn mirror_dns_miss_drops_the_mirror_and_keeps_the_route() {
        let json = r#"{
            "gateway": {"name":"g","listeners":[{"name":"h","protocol":"HTTP","port":8080}]},
            "httpRoutes": [{
                "hostnames": ["m.example.com"],
                "rules": [{"matches":[{"path":{"type":"PathPrefix","value":"/"}}],
                           "filters":[{"type":"RequestMirror","requestMirror":{"backendRef":{"name":"dead.svc","port":9999}}}],
                           "backendRefs":[{"name":"127.0.0.1","port":8001}]}]
            }]
        }"#;
        let config: PortailConfig = serde_json::from_str(json).unwrap();

        let (built, _) = build_with_fake_dns(&config, super::BuildPolicy::Lenient);
        let rt = built.unwrap();
        let rule = rt
            .find_http_route("m.example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        assert_eq!(rule.backends.len(), 1);
        assert!(rule.filters.is_empty(), "{:?}", rule.filters);

        let (built, _) = build_with_fake_dns(&config, super::BuildPolicy::Strict);
        let err = built.unwrap_err().to_string();
        assert!(
            err.starts_with("RequestMirror backend dead.svc:9999 failed to resolve"),
            "{err}"
        );
    }

    /// Backend `name:5432` behind a TCP, a UDP and a TLS passthrough route,
    /// and mirrored from an HTTP route.
    fn l4_and_mirror_config(name: &str) -> PortailConfig {
        let json = format!(
            r#"{{
            "gateway": {{"name":"g","listeners":[
                {{"name":"h","protocol":"HTTP","port":8080}},
                {{"name":"t","protocol":"TCP","port":5432}},
                {{"name":"u","protocol":"UDP","port":5353}},
                {{"name":"p","protocol":"TLS","port":8443,"tls":{{"mode":"Passthrough"}}}}]}},
            "httpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"h"}}],"hostnames":["m.example.com"],
                "rules":[{{"filters":[{{"type":"RequestMirror","requestMirror":{{"backendRef":{{"name":"{name}","port":5432}}}}}}],
                          "backendRefs":[{{"name":"127.0.0.1","port":8001}}]}}]}}],
            "tcpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"t"}}],"rules":[{{"backendRefs":[{{"name":"{name}","port":5432}}]}}]}}],
            "udpRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"u"}}],"rules":[{{"backendRefs":[{{"name":"{name}","port":5432}}]}}]}}],
            "tlsRoutes": [{{"parentRefs":[{{"name":"g","sectionName":"p"}}],"hostnames":["s.example.com"],"rules":[{{"backendRefs":[{{"name":"{name}","port":5432}}]}}]}}]
        }}"#
        );
        serde_json::from_str(&json).unwrap()
    }

    /// The addresses each route kind of [`l4_and_mirror_config`] dials.
    fn dialed(config: &PortailConfig) -> Vec<(&'static str, Vec<std::net::SocketAddr>)> {
        let (built, _) = build_with_fake_dns(config, super::BuildPolicy::Lenient);
        let rt = built.unwrap();
        let addrs = |b: &[crate::routing::Backend]| b.iter().map(|b| b.socket_addr).collect();
        let rule = rt
            .find_http_route("m.example.com", "GET", "/", &[], "", 8080)
            .unwrap();
        let mirror = rule
            .filters
            .iter()
            .filter_map(|f| match f {
                crate::routing::HttpFilter::RequestMirror { backend_addr, .. } => {
                    Some(*backend_addr)
                }
                _ => None,
            })
            .collect();
        vec![
            ("TCP", addrs(rt.find_tcp_backends(5432).unwrap())),
            ("UDP", addrs(rt.find_udp_backends(5353).unwrap())),
            (
                "TLS",
                addrs(&rt.tls_scopes[&8443][0].exact["s.example.com"]),
            ),
            ("mirror", mirror),
        ]
    }

    /// Only HTTP backends heeded the Service facts DNS cannot give: L4
    /// routes and mirrors dialed a headless Service's pods on the service
    /// port, and looked an ExternalName Service's own name up.
    #[test]
    fn every_route_kind_and_mirrors_reach_a_service_alike() {
        let pod = |last: u8, port| std::net::SocketAddr::from(([10, 0, 0, last], port));

        let mut headless = l4_and_mirror_config("multi.svc");
        headless
            .headless_target_ports
            .insert(("multi.svc".to_string(), 5432), 15432);
        for (kind, addrs) in dialed(&headless) {
            let want = match kind {
                "mirror" => vec![pod(1, 15432)],
                _ => vec![pod(1, 15432), pod(2, 15432)],
            };
            assert_eq!(addrs, want, "{kind}");
        }

        let mut external = l4_and_mirror_config("ext.default.svc");
        external.endpoint_overrides.insert(
            ("ext.default.svc".to_string(), 5432),
            vec![("multi.svc".to_string(), 5432)],
        );
        // One address of the set (see one_target), the same for every kind.
        let picked = super::one_target(&[pod(1, 5432), pod(2, 5432)]).unwrap();
        for (kind, addrs) in dialed(&external) {
            assert_eq!(addrs, vec![picked], "{kind}");
        }
    }

    /// One route of `kind` whose first ref asks for `tls`, as its mirror
    /// does when the route is an HTTP one.
    fn with_tls(kind: &str, tls: serde_json::Value, cas: serde_json::Value) -> PortailConfig {
        let http = kind == "httpRoutes";
        let mut rule = serde_json::json!({"backendRefs": [
            {"name": "127.0.0.1", "port": 8001, "tls": tls},
            {"name": "127.0.0.1", "port": 8002}
        ]});
        let mut route = serde_json::json!({"parentRefs": [{"name": "g", "sectionName": "l"}]});
        if http {
            rule["filters"] = serde_json::json!([{"type": "RequestMirror", "requestMirror": {
                "backendRef": {"name": "127.0.0.1", "port": 9999, "tls": tls}}}]);
            route["hostnames"] = serde_json::json!(["x.test"]);
        }
        route["rules"] = serde_json::json!([rule]);
        let protocol = if http { "HTTP" } else { "TCP" };
        serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "l", "protocol": protocol, "port": 8080}]},
            "backendCas": cas,
            kind: [route]
        }))
        .unwrap()
    }

    fn a_bundle() -> String {
        crate::proxy::testkit::TestCa::new().pem()
    }

    /// The policy makes the ref TLS by itself, and its mirror with it.
    #[test]
    fn a_ref_with_tls_is_reached_verified_and_so_is_its_mirror() {
        let tls = serde_json::json!({"hostname": "svc.test", "ca": {"bundle": "ca"}});
        let config = with_tls("httpRoutes", tls, serde_json::json!({"ca": a_bundle()}));
        config.validate().unwrap();
        let rt = config.to_route_table_strict().unwrap();
        let rule = rt
            .find_http_route("x.test", "GET", "/", &[], "", 8080)
            .unwrap();

        let [verified, plain] = &rule.backends[..] else {
            panic!("{} backends", rule.backends.len())
        };
        let BackendProto::Verified(under) = &verified.proto else {
            panic!("{:?}", verified.proto)
        };
        assert!(matches!(plain.proto, BackendProto::Plain));
        let [crate::routing::HttpFilter::RequestMirror {
            proto: BackendProto::Verified(mirrored),
            ..
        }] = &rule.filters[..]
        else {
            panic!("{:?}", rule.filters)
        };
        assert!(std::sync::Arc::ptr_eq(mirrored, under));
    }

    /// A copy goes out as a request to that port would: over TLS to an
    /// `https` one, where it used to go in the clear.
    #[test]
    fn a_mirror_to_an_https_port_is_copied_over_tls() {
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "l", "protocol": "HTTP", "port": 8080}]},
            "httpRoutes": [{
                "parentRefs": [{"name": "g", "sectionName": "l"}],
                "hostnames": ["x.test"],
                "rules": [{
                    "filters": [
                        {"type": "RequestMirror", "requestMirror": {
                            "backendRef": {"name": "127.0.0.1", "port": 9998, "app_protocol": "https"}}},
                        {"type": "RequestMirror", "requestMirror": {
                            "backendRef": {"name": "localhost", "port": 9999}}}
                    ],
                    "backendRefs": [{"name": "127.0.0.1", "port": 8001}]
                }]
            }]
        }))
        .unwrap();
        config
            .app_protocol_overrides
            .insert(("localhost".to_string(), 9999), "https".to_string());
        let rt = config.to_route_table_strict().unwrap();
        let rule = rt
            .find_http_route("x.test", "GET", "/", &[], "", 8080)
            .unwrap();
        let names: Vec<_> = rule
            .filters
            .iter()
            .map(|f| match f {
                crate::routing::HttpFilter::RequestMirror {
                    proto: BackendProto::Tls(name),
                    ..
                } => &**name,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(names, ["127.0.0.1", "localhost"]);
    }

    /// From a snapshot nothing is validated first: the ref keeps its
    /// share and fails it, its mirror copies nothing, the rest serves.
    #[test]
    fn a_ref_whose_tls_cannot_be_given_fails_its_share_and_is_never_reached_unverified() {
        let tls = serde_json::json!({"hostname": "svc.test", "ca": {"bundle": "absent"}});
        let config = with_tls("httpRoutes", tls, serde_json::json!({"ca": a_bundle()}));
        let rt = config.to_route_table_strict().unwrap();
        let rule = rt
            .find_http_route("x.test", "GET", "/", &[], "", 8080)
            .unwrap();

        let actions: Vec<_> = rule.backends.iter().map(|b| b.action).collect();
        assert_eq!(
            actions,
            [
                crate::routing::BackendAction::Reject,
                crate::routing::BackendAction::Forward
            ]
        );
        assert!(rule.filters.is_empty());

        let refused = config.validate().unwrap_err().to_string();
        assert!(refused.contains("no CA bundle named absent"), "{refused}");
    }

    /// Only an HTTP rule originates TLS: elsewhere the setting would be
    /// dropped and the backend reached in the clear.
    #[test]
    fn tls_on_a_ref_that_is_not_an_http_rules_fails_its_share() {
        let tls = serde_json::json!({"hostname": "svc.test", "ca": {"bundle": "ca"}});
        let config = with_tls("tcpRoutes", tls, serde_json::json!({"ca": a_bundle()}));
        let rt = config.to_route_table_strict().unwrap();
        let actions: Vec<_> = rt
            .find_tcp_backends(8080)
            .unwrap()
            .iter()
            .map(|b| b.action)
            .collect();
        assert_eq!(
            actions,
            [
                crate::routing::BackendAction::Reject,
                crate::routing::BackendAction::Forward
            ]
        );

        let refused = config.validate().unwrap_err().to_string();
        assert!(refused.contains("only an HTTP rule"), "{refused}");
    }

    /// A port that takes a PROXY header is connected to in the clear: a
    /// policy on it cannot be honoured, so its share fails.
    #[test]
    fn tls_on_a_port_that_takes_a_proxy_header_fails_its_share() {
        let tls = serde_json::json!({"hostname": "svc.test", "ca": {"bundle": "ca"}});
        let mut config = with_tls("httpRoutes", tls, serde_json::json!({"ca": a_bundle()}));
        config.app_protocol_overrides.insert(
            ("127.0.0.1".to_string(), 8001),
            PROXY_V2_APP_PROTOCOL.to_string(),
        );
        let rt = config.to_route_table_strict().unwrap();
        let rule = rt
            .find_http_route("x.test", "GET", "/", &[], "", 8080)
            .unwrap();
        let actions: Vec<_> = rule.backends.iter().map(|b| b.action).collect();
        assert_eq!(
            actions,
            [
                crate::routing::BackendAction::Reject,
                crate::routing::BackendAction::Forward
            ]
        );
    }

    /// What goes over the wire and what a file writes are one shape. A
    /// field this build does not know refuses the whole config: a data
    /// plane never drops part of what a policy asks.
    #[test]
    fn backend_tls_survives_the_wire_and_refuses_what_it_does_not_know() {
        let tls = serde_json::json!({
            "hostname": "svc.test",
            "subjectAltNames": [{"hostname": "svc.test"}, {"uri": "spiffe://td/ns/a/sa/b"}],
            "ca": "system"
        });
        let config = with_tls("httpRoutes", tls.clone(), serde_json::json!({"ca": "pem"}));
        let wire = serde_json::to_value(&config).unwrap();
        assert_eq!(
            wire["httpRoutes"][0]["rules"][0]["backendRefs"][0]["tls"],
            tls
        );
        assert_eq!(wire["backendCas"], serde_json::json!({"ca": "pem"}));
        let back: PortailConfig = serde_json::from_value(wire.clone()).unwrap();
        let back_tls = &back.http_routes[0].rules[0].backend_refs[0].tls;
        assert_eq!(
            *back_tls,
            config.http_routes[0].rules[0].backend_refs[0].tls
        );
        assert_eq!(back.backend_cas, config.backend_cas);

        let mut unknown = wire;
        unknown["httpRoutes"][0]["rules"][0]["backendRefs"][0]["tls"]["clientCertificate"] =
            serde_json::json!("c");
        assert!(serde_json::from_value::<PortailConfig>(unknown).is_err());
    }

    fn retrying(retry: serde_json::Value) -> PortailConfig {
        serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "l", "protocol": "HTTP", "port": 8080}]},
            "httpRoutes": [{
                "parentRefs": [{"name": "g", "sectionName": "l"}],
                "hostnames": ["x.test"],
                "rules": [{"retry": retry, "backendRefs": [{"name": "127.0.0.1", "port": 8001}]}]
            }]
        }))
        .unwrap()
    }

    /// The stanza as the API writes it reaches the rule; what it leaves
    /// out is the API's default, and zero attempts is no retry at all.
    #[test]
    fn a_rules_retry_stanza_reaches_its_table_rule() {
        let rule_of = |retry: serde_json::Value| {
            let rt = retrying(retry).to_route_table_strict().unwrap();
            let rule = rt.find_http_route("x.test", "GET", "/", &[], "", 8080);
            rule.unwrap().retry.clone()
        };
        let full = serde_json::json!({"codes": [500, 503], "attempts": 3, "backoff": "250ms"});
        assert_eq!(
            rule_of(full.clone()),
            Some(crate::routing::Retry {
                codes: [500, 503].into(),
                attempts: 3,
                backoff: Some(std::time::Duration::from_millis(250)),
            })
        );
        let wire = serde_json::to_value(retrying(full.clone())).unwrap();
        assert_eq!(wire["httpRoutes"][0]["rules"][0]["retry"], full);

        let bare = rule_of(serde_json::json!({})).unwrap();
        assert_eq!(
            (bare.codes.len(), bare.attempts, bare.backoff),
            (0, 1, None)
        );
        assert_eq!(
            rule_of(serde_json::json!({"codes": [500], "attempts": 0})),
            None
        );
    }

    #[test]
    fn a_retry_code_that_is_no_failure_rejects_the_route() {
        for code in [200, 399, 600] {
            let refused = retrying(serde_json::json!({"codes": [500, code]}))
                .to_route_table_strict()
                .unwrap_err();
            assert!(format!("{refused:#}").contains("400 to 599"), "{refused:#}");
        }
        retrying(serde_json::json!({"attempts": 100}))
            .to_route_table_strict()
            .unwrap();
        let refused = retrying(serde_json::json!({"attempts": 101}))
            .to_route_table_strict()
            .unwrap_err();
        assert!(format!("{refused:#}").contains("above 100"), "{refused:#}");
        let unknown = serde_json::json!({
            "gateway": {"name": "g", "listeners": []},
            "httpRoutes": [{"rules": [{"retry": {"attempts": 1, "perTryTimeout": "1s"}, "backendRefs": []}]}]
        });
        assert!(serde_json::from_value::<PortailConfig>(unknown).is_err());
    }

    /// A gRPC route and an HTTP one on the same hostname and listener,
    /// each rule's backend port telling which answered.
    fn grpc_and_http(grpc_rules: serde_json::Value) -> PortailConfig {
        serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "l", "protocol": "HTTP", "port": 8080}]},
            "grpcRoutes": [{"parentRefs": [{"name": "g", "sectionName": "l"}],
                            "hostnames": ["grpc.test"], "rules": grpc_rules}],
            "httpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "l"}],
                            "hostnames": ["grpc.test"],
                            "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 8009}]}]}]
        }))
        .unwrap()
    }

    fn to(port: u16) -> serde_json::Value {
        serde_json::json!([{"name": "127.0.0.1", "port": port}])
    }

    /// Gateway API's GRPCRoute precedence after the hostname: the longer
    /// service, then the longer method, then more header matches, then the
    /// first rule.
    #[test]
    fn a_grpc_request_takes_the_rule_with_the_most_specific_match() {
        let config = grpc_and_http(serde_json::json!([
            {"backendRefs": to(8005)},
            {"matches": [{"method": {"type": "RegularExpression", "service": "echo\\..*"}}],
             "backendRefs": to(8004)},
            {"matches": [{"method": {"method": "Say"}}], "backendRefs": to(8003)},
            {"matches": [{"method": {"service": "echo.Echo"}}], "backendRefs": to(8002)},
            {"matches": [{"method": {"service": "echo.Echo", "method": "Say"}}], "backendRefs": to(8001)},
            {"matches": [{"method": {"service": "echo.Echo", "method": "Say"},
                          "headers": [{"name": "version", "value": "2"}]}],
             "backendRefs": to(8006)}
        ]));
        config.validate().unwrap();
        let rt = config.to_route_table_strict().unwrap();
        let grpc = |path: &str, headers: &str| {
            let rule = rt.find_grpc_route("grpc.test", path, headers.as_bytes(), 8080);
            rule.map(|rule| rule.backends[0].socket_addr.port())
        };
        assert_eq!(grpc("/echo.Echo/Say", "version: 2\r\n"), Some(8006));
        assert_eq!(grpc("/echo.Echo/Say", ""), Some(8001));
        assert_eq!(grpc("/echo.Echo/Hear", ""), Some(8002));
        assert_eq!(grpc("/other.Svc/Say", ""), Some(8003));
        assert_eq!(grpc("/echo.Other/Hear", ""), Some(8004));
        assert_eq!(grpc("/x.Y/z", ""), Some(8005));
        assert_eq!(grpc("/echo.Echo/Say", ""), grpc("/echo.Echo/Say", ""));

        // The tables never meet: the HTTP route serves no gRPC request,
        // and no gRPC rule an HTTP one.
        let http = rt.find_http_route("grpc.test", "POST", "/echo.Echo/Say", &[], "", 8080);
        assert_eq!(
            http.map(|rule| rule.backends[0].socket_addr.port()),
            Some(8009)
        );
        assert!(rt
            .find_grpc_route("other.test", "/echo.Echo/Say", &[], 8080)
            .is_none());
    }

    /// An exact name is matched as written, never as a pattern.
    #[test]
    fn an_exact_grpc_name_is_not_a_pattern() {
        let config = grpc_and_http(serde_json::json!([
            {"matches": [{"method": {"service": "a.b"}}], "backendRefs": to(8001)}
        ]));
        let rt = config.to_route_table_strict().unwrap();
        assert!(rt
            .find_grpc_route("grpc.test", "/a.b/M", &[], 8080)
            .is_some());
        assert!(rt
            .find_grpc_route("grpc.test", "/aXb/M", &[], 8080)
            .is_none());
        assert!(rt
            .find_grpc_route("grpc.test", "/a.b/M/more", &[], 8080)
            .is_none());
    }

    /// What a gRPC rule cannot do fails its route, from a file or a
    /// snapshot alike, rather than be served otherwise than written.
    /// What decides h2 by ALPN on a TLS port: gRPC routes for the hostname
    /// a client names, exact or under a wildcard, or any on the port for a
    /// client naming none.
    #[test]
    fn grpc_is_served_by_the_hostname_named() {
        let config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "l", "protocol": "HTTP", "port": 8080}]},
            "grpcRoutes": [{"parentRefs": [{"name": "g", "sectionName": "l"}],
                            "hostnames": ["grpc.test", "*.rpc.test"], "rules": [{"backendRefs": to(8001)}]}],
            "httpRoutes": [{"parentRefs": [{"name": "g", "sectionName": "l"}],
                            "hostnames": ["www.test"], "rules": [{"backendRefs": to(8002)}]}]
        }))
        .unwrap();
        config.validate().unwrap();
        let rt = config.to_route_table_strict().unwrap();
        assert!(rt.grpc_serves(8080, Some("grpc.test")));
        assert!(rt.grpc_serves(8080, Some("a.rpc.test")));
        assert!(
            !rt.grpc_serves(8080, Some("rpc.test")),
            "a wildcard is not its own parent"
        );
        assert!(!rt.grpc_serves(8080, Some("www.test")));
        assert!(rt.grpc_serves(8080, None));
        assert!(!rt.grpc_serves(9090, None));
    }

    #[test]
    fn a_grpc_rule_refuses_what_it_cannot_do() {
        let gateway_ref = serde_json::json!([{"group": "gateway.networking.k8s.io", "kind": "Gateway",
                                              "name": "other.default.gateway", "port": 80}]);
        let mirror = serde_json::json!([{"type": "RequestMirror",
                                         "requestMirror": {"backendRef": {"name": "127.0.0.1", "port": 9}}}]);
        for (rule, why) in [
            (
                serde_json::json!({"filters": mirror, "backendRefs": to(8001)}),
                "cannot mirror",
            ),
            (
                serde_json::json!({"backendRefs": gateway_ref}),
                "cannot reach a Gateway",
            ),
            (
                serde_json::json!({"matches": [{"method": {"type": "Exact"}}], "backendRefs": to(8001)}),
                "names a service or a method",
            ),
            (
                serde_json::json!({"matches": [{"method": {"type": "RegularExpression", "service": "("}}],
                                "backendRefs": to(8001)}),
                "regex",
            ),
        ] {
            let config = grpc_and_http(serde_json::json!([rule]));
            let refused = format!("{:#}", config.to_route_table_strict().unwrap_err());
            assert!(refused.contains(why), "{refused}");
            let route = &config.grpc_routes[0];
            let failed = super::super::compile::judge_grpc_route(route);
            assert!(failed.map_or(true, |rules| rules.len() == 1), "{why}");
        }
    }

    /// Every call of the rule would fail on it, with nothing in the status.
    #[test]
    fn a_grpc_rule_sets_no_host_that_is_no_authority() {
        let built = |host: &str, on_backend: bool| {
            let filters = serde_json::json!([{"type": "RequestHeaderModifier",
                "requestHeaderModifier": {"set": [{"name": "host", "value": host}]}}]);
            let mut rule = serde_json::json!({"backendRefs": to(8001)});
            match on_backend {
                true => rule["backendRefs"][0]["filters"] = filters,
                false => rule["filters"] = filters,
            }
            let table = grpc_and_http(serde_json::json!([rule])).to_route_table_strict();
            table.map(drop).map_err(|e| format!("{e:#}"))
        };
        for on_backend in [false, true] {
            for host in ["inner.test", "Inner.test:8443", "[::1]:50051"] {
                assert_eq!(built(host, on_backend), Ok(()));
            }
            for host in ["", "inner.test ", "a b", "::1", "a/b", "u:hunter2@a"] {
                let refused = built(host, on_backend).expect_err(host);
                assert!(refused.contains("Host must be"), "{refused}");
                assert_eq!(refused.contains("backendRef 0"), on_backend, "{refused}");
                assert!(!refused.contains("hunter2"), "{refused}");
            }
        }
    }
}
