use anyhow::Result;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use gateway_api::experimental::grpcroutes::v1::*;
use gateway_api::experimental::httproutes::v1::*;
use gateway_api::experimental::tcproutes::v1::*;
use gateway_api::experimental::tlsroutes::v1::*;
use gateway_api::experimental::udproutes::v1::*;
use gateway_api::gateways::{Gateway, GatewayListeners, GatewayListenersTlsMode};
use gateway_api::referencegrants::v1beta1::ReferenceGrant;

use k8s_openapi::api::core::v1::Service;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::Time;

use crate::config::compile::{judge_grpc_route, judge_http_route, FailedRules};
use crate::config::*;

use super::converters::{
    convert_gateway, convert_grpc_route, convert_http_route, convert_tcp_route, convert_tls_route,
    convert_udp_route, parse_backend_dns_name, route_namespace, CertData,
};
use super::crds::{ExternalNameBackends, RateLimitPolicy};
use super::parent_ref::ParentRefAccess;
use super::reads::Recorded;
use super::reference_grants::{is_reference_allowed, listeners_for_parent_ref};
use super::services::{
    is_external_name, referenced_backends, resolve_backends, NamedTargetPortReq,
};
use k8s_openapi::api::core::v1::Namespace;

// ---------------------------------------------------------------------------
// Reconciliation input types — structured parameters for reconcile_to_config
// ---------------------------------------------------------------------------

/// Snapshot of all cluster resources needed for reconciliation.
/// Built once per reconcile from reflector stores. Routes and Services are
/// held as `Arc`s straight out of the reflector stores — snapshotting is
/// pointer work, not a deep copy of every object in the cluster. Routes may
/// additionally be pre-filtered to this Gateway by the snapshot builder;
/// `collect_routes` re-checks `Parents::targeted` either way.
pub(crate) struct ClusterSnapshot {
    pub http_routes: Vec<Arc<HttpRoute>>,
    pub tcp_routes: Vec<Arc<TcpRoute>>,
    pub tls_routes: Vec<Arc<TlsRoute>>,
    /// The ListenerSets naming this Gateway by (namespace, name), admitted
    /// or not: what a route's ref of kind ListenerSet may name.
    pub listener_sets: Vec<(String, String)>,
    pub grpc_routes: Vec<Arc<GrpcRoute>>,
    pub udp_routes: Vec<Arc<UdpRoute>>,
    /// Read through: a label lookup is a read of that namespace.
    pub namespaces: Recorded<Namespace>,
    /// Read through: a cross-namespace check reads its target namespace.
    pub reference_grants: Recorded<ReferenceGrant>,
    /// Pre-filtered to policies targeting this Gateway, like routes.
    pub rate_limit_policies: Vec<Arc<RateLimitPolicy>>,
    /// This controller's Gateways by (namespace, name), with their
    /// listener ports: what a backendRef of kind Gateway may name.
    pub gateways: HashMap<(String, String), Vec<u16>>,
}

// ---------------------------------------------------------------------------
// GatewayRoute trait — replaces the 8 closure parameters on collect_routes
// ---------------------------------------------------------------------------

/// Abstraction over the four Gateway API route types (HTTP, TCP, TLS, UDP).
/// Each method corresponds to a former closure parameter of `collect_routes`.
pub(crate) trait GatewayRoute: Sized {
    type ParentRef: ParentRefAccess;
    type Config;
    const KIND: &'static str;
    /// TCP and UDP listeners carry one route: their rules have no match to
    /// choose between routes, so the oldest takes the listener
    /// (Listener.allowedRoutes precedence). Later ones are Accepted and
    /// counted in attachedRoutes, but get no traffic (Gateway API v1.7,
    /// TCPRoute and UDPRouteMultipleRoutesAttachment).
    const ONE_ROUTE_PER_LISTENER: bool = false;

    fn parent_refs(&self) -> &Option<Vec<Self::ParentRef>>;
    fn route_namespace(&self) -> &str;
    fn identity(&self) -> (&str, Option<i64>);
    fn uid(&self) -> Option<&str>;
    fn creation_timestamp(&self) -> Option<&Time>;
    /// Default covers the hostname-less kinds (TCP/UDP).
    fn hostnames(&self) -> &[String] {
        &[]
    }
    /// The converted config carries no parentRefs: see `attach`. A failed
    /// rule lacks the part the config could not represent, and still has
    /// every backendRef.
    fn convert(&self) -> (Self::Config, FailedRules);
    /// The table build's own check of a converted route: acceptance then
    /// reports, with the spec reason, every rule the build would refuse.
    fn check(_config: &Self::Config) -> Verdict {
        Ok(FailedRules::new())
    }
    fn rule_count(config: &Self::Config) -> usize;
    /// Leave a failed rule its matches alone. Without a backend or a filter
    /// it answers its requests 500 (UNAVAILABLE over gRPC), where leaving it
    /// out would send them by a broader rule.
    fn fail_rule(_config: &mut Self::Config, _rule: usize) {}
    /// The one source of attachment for the table: one ref per listener
    /// the route was accepted on, never re-derived from the spec's refs.
    fn attach(config: &mut Self::Config, parent_refs: Vec<ParentRef>);
    fn backend_refs_mut(config: &mut Self::Config) -> Vec<&mut BackendRef>;
    /// Mirror-filter backend refs (HTTPRoute only). Validated like forward
    /// refs, but an invalid mirror drops the filter instead of the backends:
    /// a mirror the route may not reference must not break primary traffic.
    fn mirror_backend_refs(_config: &Self::Config) -> Vec<(&str, u16, &str, &str)> {
        vec![]
    }
    fn remove_invalid_mirrors(_config: &mut Self::Config, _invalid: &HashSet<(String, u16)>) {}
}

/// Implement GatewayRoute for a concrete route type. Only the two type-specific
/// expressions (parent_refs field path, convert function) differ; the remaining
/// methods are identical across HTTP/TCP/TLS/UDP. `extras` splices type-specific
/// overrides of the defaulted trait methods (hostnames, mirrors) into the impl.
macro_rules! impl_gateway_route {
    ($ty:ty, $parent:ty, $config:ty, $kind:literal,
     parent_refs: self.spec.$pr:ident,
     convert: $cv:path) => {
        impl_gateway_route!($ty, $parent, $config, $kind,
            parent_refs: self.spec.$pr,
            convert: $cv,
            extras: {});
    };
    ($ty:ty, $parent:ty, $config:ty, $kind:literal,
     parent_refs: self.spec.$pr:ident,
     convert: $cv:path,
     extras: { $($extra:item)* }) => {
        impl GatewayRoute for $ty {
            type ParentRef = $parent;
            type Config = $config;
            const KIND: &'static str = $kind;

            fn parent_refs(&self) -> &Option<Vec<Self::ParentRef>> {
                &self.spec.$pr
            }
            fn route_namespace(&self) -> &str {
                route_namespace(&self.metadata)
            }
            fn identity(&self) -> (&str, Option<i64>) {
                (
                    self.metadata.name.as_deref().unwrap_or("unknown"),
                    self.metadata.generation,
                )
            }
            fn uid(&self) -> Option<&str> {
                self.metadata.uid.as_deref()
            }
            fn creation_timestamp(&self) -> Option<&Time> {
                self.metadata.creation_timestamp.as_ref()
            }
            fn convert(&self) -> (Self::Config, FailedRules) {
                $cv(self)
            }
            fn rule_count(config: &Self::Config) -> usize {
                config.rules.len()
            }
            fn attach(config: &mut Self::Config, parent_refs: Vec<ParentRef>) {
                config.parent_refs = parent_refs;
            }
            fn backend_refs_mut(config: &mut Self::Config) -> Vec<&mut BackendRef> {
                config
                    .rules
                    .iter_mut()
                    .flat_map(|r| r.backend_refs.iter_mut())
                    .collect()
            }
            $($extra)*
        }
    };
}

impl_gateway_route!(HttpRoute, HttpRouteParentRefs, HttpRouteConfig, "HTTPRoute",
parent_refs: self.spec.parent_refs,
convert:     convert_http_route,
extras: {
    fn hostnames(&self) -> &[String] {
        self.spec.hostnames.as_deref().unwrap_or(&[])
    }
    fn check(config: &HttpRouteConfig) -> Verdict {
        judge_http_route(config)
    }
    fn fail_rule(config: &mut HttpRouteConfig, rule: usize) {
        let rule = &mut config.rules[rule];
        *rule = HttpRouteRule {
            matches: std::mem::take(&mut rule.matches),
            filters: Vec::new(),
            backend_refs: Vec::new(),
            timeouts: None,
            retry: None,
        };
    }
    fn mirror_backend_refs(config: &HttpRouteConfig) -> Vec<(&str, u16, &str, &str)> {
        config
            .rules
            .iter()
            .flat_map(|r| {
                r.filters.iter().filter_map(|f| match f {
                    HttpRouteFilter::RequestMirror { config: mc } => Some((
                        mc.backend_ref.name.as_str(),
                        mc.backend_ref.port,
                        mc.backend_ref.group.as_str(),
                        mc.backend_ref.kind.as_str(),
                    )),
                    _ => None,
                })
            })
            .collect()
    }
    fn remove_invalid_mirrors(config: &mut HttpRouteConfig, invalid: &HashSet<(String, u16)>) {
        for rule in &mut config.rules {
            rule.filters.retain(|f| match f {
                HttpRouteFilter::RequestMirror { config: mc } => {
                    !invalid.contains(&(mc.backend_ref.name.clone(), mc.backend_ref.port))
                }
                _ => true,
            });
        }
    }
});

impl_gateway_route!(GrpcRoute, GrpcRouteParentRefs, GrpcRouteConfig, "GRPCRoute",
parent_refs: self.spec.parent_refs,
convert:     convert_grpc_route,
extras: {
    fn hostnames(&self) -> &[String] {
        self.spec.hostnames.as_deref().unwrap_or(&[])
    }
    fn check(config: &GrpcRouteConfig) -> Verdict {
        judge_grpc_route(config)
    }
    fn fail_rule(config: &mut GrpcRouteConfig, rule: usize) {
        let rule = &mut config.rules[rule];
        rule.filters.clear();
        rule.backend_refs.clear();
    }
    fn mirror_backend_refs(config: &GrpcRouteConfig) -> Vec<(&str, u16, &str, &str)> {
        config
            .rules
            .iter()
            .flat_map(|r| {
                r.filters.iter().filter_map(|f| match f {
                    HttpRouteFilter::RequestMirror { config: mc } => Some((
                        mc.backend_ref.name.as_str(),
                        mc.backend_ref.port,
                        mc.backend_ref.group.as_str(),
                        mc.backend_ref.kind.as_str(),
                    )),
                    _ => None,
                })
            })
            .collect()
    }
    fn remove_invalid_mirrors(config: &mut GrpcRouteConfig, invalid: &HashSet<(String, u16)>) {
        for rule in &mut config.rules {
            rule.filters.retain(|f| match f {
                HttpRouteFilter::RequestMirror { config: mc } => {
                    !invalid.contains(&(mc.backend_ref.name.clone(), mc.backend_ref.port))
                }
                _ => true,
            });
        }
    }
});

impl_gateway_route!(TcpRoute, TcpRouteParentRefs, TcpRouteConfig, "TCPRoute",
parent_refs: self.spec.parent_refs,
convert:     convert_tcp_route,
extras: {
    const ONE_ROUTE_PER_LISTENER: bool = true;
});

impl_gateway_route!(TlsRoute, TlsRouteParentRefs, TlsRouteConfig, "TLSRoute",
parent_refs: self.spec.parent_refs,
convert:     convert_tls_route,
extras: {
    fn hostnames(&self) -> &[String] {
        &self.spec.hostnames
    }
});

impl_gateway_route!(UdpRoute, UdpRouteParentRefs, UdpRouteConfig, "UDPRoute",
parent_refs: self.spec.parent_refs,
convert:     convert_udp_route,
extras: {
    const ONE_ROUTE_PER_LISTENER: bool = true;
});

pub struct ReconcileResult {
    pub config: PortailConfig,
    pub route_status: Vec<RouteAcceptance>,
    pub policy_status: Vec<PolicyAcceptance>,
    /// (namespace, name) of each Gateway a backendRef names past its
    /// ReferenceGrant, valid or not.
    pub gateway_targets: BTreeSet<(String, String)>,
    /// The headless Services this Gateway routes to whose targetPort is
    /// named, for a one-shot EndpointSlice list.
    pub(crate) named_target_ports: Vec<NamedTargetPortReq>,
}

/// Computed Accepted condition for one RateLimitPolicy against this Gateway.
#[derive(Debug)]
pub struct PolicyAcceptance {
    pub name: String,
    pub namespace: String,
    pub accepted: bool,
    pub reason: &'static str,
    pub message: String,
    pub generation: Option<i64>,
}

#[derive(Debug)]
pub struct RouteAcceptance {
    /// What its parentRef names: the Gateway, or one of its ListenerSets.
    pub parent: crate::kubernetes::parent_ref::Named,
    pub name: String,
    pub namespace: String,
    pub kind: &'static str,
    pub accepted: bool,
    pub accepted_reason: &'static str,
    pub message: String,
    /// Some rules are refused and the others served: why, for the
    /// PartiallyInvalid condition.
    pub partially_invalid: Option<(&'static str, String)>,
    pub refs_resolved: bool,
    pub refs_reason: &'static str,
    pub refs_message: String,
    pub generation: Option<i64>,
    /// The parentRef sectionName (for route status reporting)
    pub section_name: Option<String>,
    /// The parentRef port (status parentRef must mirror the spec's ref exactly)
    pub port: Option<i32>,
    /// The listeners this parentRef attaches to by allowedRoutes, whether or
    /// not the route is accepted on them (Listener.attachedRoutes counts them)
    pub listener_names: Vec<String>,
}

/// `Err` rejects the whole route.
type Verdict = Result<FailedRules, RouteError>;

/// One Gateway-matching parentRef of a route, evaluated on its own.
struct ParentOutcome {
    parent: crate::kubernetes::parent_ref::Named,
    section_name: Option<String>,
    port: Option<i32>,
    /// The listeners it attaches to by allowedRoutes, before an older
    /// route's claim: attachedRoutes counts them, accepted or not.
    attached: Vec<String>,
    /// The listeners it is served on, or why its listeners refuse it.
    served: Result<Vec<String>, &'static str>,
    /// Every listener it selects is an older route's.
    lost: bool,
}

/// Route check verdicts per Gateway, by route uid, with the generation they
/// were taken at. The check compiles every regex of a route; a pass whose
/// routes did not change (a status echo, a requeue) takes the verdict
/// instead. The table build still compiles for the table.
#[derive(Default)]
pub(crate) struct RouteVerdicts(
    std::sync::Mutex<HashMap<(String, String), HashMap<String, (i64, Verdict)>>>,
);

impl RouteVerdicts {
    fn take(&self, gateway: &(String, String)) -> HashMap<String, (i64, Verdict)> {
        let mut by_gateway = self.0.lock().unwrap_or_else(|p| p.into_inner());
        by_gateway.remove(gateway).unwrap_or_default()
    }

    fn put(&self, gateway: (String, String), verdicts: HashMap<String, (i64, Verdict)>) {
        let mut by_gateway = self.0.lock().unwrap_or_else(|p| p.into_inner());
        by_gateway.insert(gateway, verdicts);
    }

    /// Forget the Gateways `live` rejects.
    pub fn retain(&self, live: impl Fn(&(String, String)) -> bool) {
        let mut by_gateway = self.0.lock().unwrap_or_else(|p| p.into_inner());
        by_gateway.retain(|gateway, _| live(gateway));
    }
}

/// One pass's verdicts: the last pass's while a route's generation stands,
/// a new check otherwise. A route the pass does not see drops out.
struct Checks {
    last: HashMap<String, (i64, Verdict)>,
    now: HashMap<String, (i64, Verdict)>,
}

impl Checks {
    fn verdict<R: GatewayRoute>(&mut self, route: &R, config: &R::Config) -> Verdict {
        let (Some(uid), (_, Some(generation))) = (route.uid(), route.identity()) else {
            return R::check(config);
        };
        let verdict = match self.last.remove(uid) {
            Some((taken_at, verdict)) if taken_at == generation => verdict,
            _ => R::check(config),
        };
        self.now
            .insert(uid.to_string(), (generation, verdict.clone()));
        verdict
    }
}

/// Convert Kubernetes Gateway API resources into a PortailConfig.
/// This reuses all existing validation, conversion, hostname intersection,
/// and regex compilation logic via `to_route_table()`.
pub(crate) fn reconcile_to_config(
    gateway: &Gateway,
    snapshot: &ClusterSnapshot,
    cert_data: &CertData,
    services: &Recorded<Service>,
    verdicts: &RouteVerdicts,
    external_name_backends: ExternalNameBackends,
    dials_out: bool,
) -> Result<ReconcileResult> {
    let mut gateway_config = convert_gateway(gateway, cert_data)?;
    let gateway_name = gateway.metadata.name.as_deref().unwrap_or("default");
    let gateway_ns = gateway.metadata.namespace.as_deref().unwrap_or("default");

    // Gateway API v1.4.1 GatewaySpec.listeners: "ALL indistinct Listeners
    // must not be accepted for processing". A conflicted listener binds
    // nothing and takes no route; no winner is picked among them.
    let conflicts = listener_conflicts(&gateway.spec.listeners);
    gateway_config
        .listeners
        .retain(|l| !conflicts.contains_key(l.name.as_str()));
    let listeners: Vec<GatewayListeners> = gateway
        .spec
        .listeners
        .iter()
        .filter(|l| !conflicts.contains_key(l.name.as_str()))
        .cloned()
        .collect();

    let policy_status = apply_rate_limit_policies(
        &mut gateway_config.listeners,
        &snapshot.rate_limit_policies,
        gateway_ns,
        gateway_name,
    );

    let mut route_status = Vec::new();

    let cx = RouteCollectCtx {
        gateway_name,
        gateway_ns,
        parents: crate::kubernetes::parent_ref::Parents {
            gateway_name,
            gateway_ns,
            sets: &snapshot.listener_sets,
        },
        on_network: dials_out
            || gateway.spec.addresses.iter().flatten().any(|a| {
                a.r#type.as_deref() == Some(crate::kubernetes::addresses::NETWORK_ADDRESS_TYPE)
            }),
        gateways: &snapshot.gateways,
        watched: Default::default(),
        listeners: &listeners,
        namespaces: &snapshot.namespaces,
        reference_grants: &snapshot.reference_grants,
        services,
        refuse_external_names: external_name_backends == ExternalNameBackends::Refused,
    };
    let gateway_key = (gateway_ns.to_string(), gateway_name.to_string());
    let mut checks = Checks {
        last: verdicts.take(&gateway_key),
        now: HashMap::new(),
    };
    let http_route_configs =
        collect_routes::<HttpRoute>(&snapshot.http_routes, &cx, &mut checks, &mut route_status);
    let grpc_route_configs =
        collect_routes::<GrpcRoute>(&snapshot.grpc_routes, &cx, &mut checks, &mut route_status);
    let tcp_route_configs =
        collect_routes::<TcpRoute>(&snapshot.tcp_routes, &cx, &mut checks, &mut route_status);
    let tls_route_configs =
        collect_routes::<TlsRoute>(&snapshot.tls_routes, &cx, &mut checks, &mut route_status);
    let udp_route_configs =
        collect_routes::<UdpRoute>(&snapshot.udp_routes, &cx, &mut checks, &mut route_status);
    verdicts.put(gateway_key, checks.now);

    let mut config = PortailConfig {
        gateway: gateway_config,
        http_routes: http_route_configs,
        grpc_routes: grpc_route_configs,
        tcp_routes: tcp_route_configs,
        tls_routes: tls_route_configs,
        udp_routes: udp_route_configs,
        ..Default::default()
    };
    // Only the Services this Gateway routes to: the cluster's every Service
    // would grow each snapshot and move its version on any Service change.
    // A refused ref reads nothing: no output depends on its Service.
    let referenced = referenced_backends(&config);
    let (resolved, named_target_ports) =
        resolve_backends(services, referenced.iter().map(|(name, _)| name.as_str()));
    config.endpoint_overrides = resolved.endpoint_overrides;
    config.app_protocol_overrides = resolved.app_protocol_overrides;
    config.headless_target_ports = resolved.headless_target_ports;
    config.cluster_ip_backends = resolved.cluster_ip_backends.into_iter().collect();
    Ok(ReconcileResult {
        config,
        route_status,
        policy_status,
        gateway_targets: cx.watched.into_inner(),
        named_target_ports,
    })
}

/// A backend name that is an IP address: the data plane dials such a name
/// unchecked (tests feed it 127.0.0.1), so the controller never publishes
/// one. Converted names never are one (`{svc}.{ns}.svc`, `{gw}.{ns}.gateway`);
/// this holds if a future path ever made one.
pub(crate) fn literal_backend_name(name: &str) -> Option<(&'static str, String)> {
    name.parse::<std::net::IpAddr>().is_ok().then(|| {
        (
            "InvalidKind",
            format!("Backend name {name} is an IP address, which this controller never dials"),
        )
    })
}

/// Resolve RateLimitPolicies onto this Gateway's listeners (GEP-713 direct
/// attachment). A `sectionName`-scoped policy beats a Gateway-wide one for
/// its listener; among equal specificity the OLDEST policy wins
/// (creationTimestamp, then name — the GEP-713 conflict rule) and later
/// ones report Conflicted.
pub(crate) fn apply_rate_limit_policies(
    listeners: &mut [ListenerConfig],
    policies: &[Arc<RateLimitPolicy>],
    gw_ns: &str,
    gw_name: &str,
) -> Vec<PolicyAcceptance> {
    use kube::ResourceExt;

    let mut ordered: Vec<&Arc<RateLimitPolicy>> = policies
        .iter()
        .filter(|p| p.targets_gateway(gw_ns, gw_name))
        .collect();
    ordered.sort_by_key(|p| (p.metadata.creation_timestamp.clone(), p.name_any()));

    // Winner per listener: first (oldest) sectionName match, else first
    // Gateway-wide policy.
    let mut applied: HashSet<String> = HashSet::new();
    for l in listeners.iter_mut() {
        let winner = ordered
            .iter()
            .find(|p| p.spec.target_ref.section_name.as_deref() == Some(l.name.as_str()))
            .or_else(|| {
                ordered
                    .iter()
                    .find(|p| p.spec.target_ref.section_name.is_none())
            });
        if let Some(p) = winner {
            l.rate_limit = Some(RateLimitSpec {
                requests_per_second: p.spec.requests_per_second,
                burst: Some(p.effective_burst()),
            });
            applied.insert(p.name_any());
        }
    }

    ordered
        .iter()
        .map(|p| {
            let name = p.name_any();
            let (accepted, reason, message) = match &p.spec.target_ref.section_name {
                Some(section) if !listeners.iter().any(|l| l.name == *section) => (
                    false,
                    "TargetNotFound",
                    format!("Gateway has no accepted listener named '{}'", section),
                ),
                _ if !applied.contains(&name) => (
                    false,
                    "Conflicted",
                    "An older policy already limits every listener this policy targets".to_string(),
                ),
                _ => (true, "Accepted", "Rate limit programmed".to_string()),
            };
            PolicyAcceptance {
                name,
                namespace: p.namespace().unwrap_or_default(),
                accepted,
                reason,
                message,
                generation: p.metadata.generation,
            }
        })
        .collect()
}

#[cfg(test)]
mod policy_tests {
    use super::*;
    use crate::kubernetes::crds::{PolicyTargetRef, RateLimitPolicySpec};
    use kube::ResourceExt;

    fn listener(name: &str, port: u16) -> ListenerConfig {
        ListenerConfig {
            name: name.to_string(),
            protocol: Protocol::HTTP,
            port,
            target_port: None,
            hostname: None,
            address: None,
            interface: None,
            tls: None,
            rate_limit: None,
        }
    }

    fn policy(name: &str, section: Option<&str>, rps: u32, age_secs: i64) -> Arc<RateLimitPolicy> {
        let mut p = RateLimitPolicy::new(
            name,
            RateLimitPolicySpec {
                target_ref: PolicyTargetRef {
                    group: "gateway.networking.k8s.io".into(),
                    kind: "Gateway".into(),
                    name: "gw".into(),
                    section_name: section.map(str::to_string),
                },
                requests_per_second: rps,
                burst: None,
            },
        );
        p.metadata.namespace = Some("edge".into());
        p.metadata.creation_timestamp = Some(k8s_openapi::apimachinery::pkg::apis::meta::v1::Time(
            k8s_openapi::jiff::Timestamp::from_second(age_secs).unwrap(),
        ));
        Arc::new(p)
    }

    #[test]
    fn section_scoped_beats_gateway_wide() {
        let mut listeners = vec![listener("web", 443), listener("alt", 8443)];
        let policies = vec![
            policy("wide", None, 10, 100),
            policy("web-only", Some("web"), 2, 200),
        ];
        let status = apply_rate_limit_policies(&mut listeners, &policies, "edge", "gw");
        assert_eq!(
            listeners[0]
                .rate_limit
                .as_ref()
                .unwrap()
                .requests_per_second,
            2
        );
        assert_eq!(
            listeners[1]
                .rate_limit
                .as_ref()
                .unwrap()
                .requests_per_second,
            10
        );
        assert!(status.iter().all(|pa| pa.accepted));
    }

    #[test]
    fn oldest_policy_wins_conflicts() {
        let mut listeners = vec![listener("web", 443)];
        let policies = vec![policy("newer", None, 5, 200), policy("older", None, 1, 100)];
        let status = apply_rate_limit_policies(&mut listeners, &policies, "edge", "gw");
        assert_eq!(
            listeners[0]
                .rate_limit
                .as_ref()
                .unwrap()
                .requests_per_second,
            1
        );
        let by_name = |n: &str| status.iter().find(|pa| pa.name == n).unwrap();
        assert!(by_name("older").accepted);
        assert!(!by_name("newer").accepted);
        assert_eq!(by_name("newer").reason, "Conflicted");
    }

    #[test]
    fn unknown_section_reports_target_not_found() {
        let mut listeners = vec![listener("web", 443)];
        let policies = vec![policy("typo", Some("wbe"), 2, 100)];
        let status = apply_rate_limit_policies(&mut listeners, &policies, "edge", "gw");
        assert!(listeners[0].rate_limit.is_none());
        assert!(!status[0].accepted);
        assert_eq!(status[0].reason, "TargetNotFound");
    }

    #[test]
    fn wrong_gateway_is_ignored_entirely() {
        let mut listeners = vec![listener("web", 443)];
        let policies = vec![policy("other", None, 2, 100)];
        let status = apply_rate_limit_policies(&mut listeners, &policies, "edge", "not-gw");
        assert!(listeners[0].rate_limit.is_none());
        assert!(status.is_empty());
        // Sanity: the fixture policy does target "gw".
        assert!(policies[0].targets_gateway("edge", "gw"));
        assert_eq!(policies[0].name_any(), "other");
    }
}

/// Listeners that are not distinct, with their Conflicted reason. Gateway
/// API, Listener: listeners sharing a port need distinct protocols, or
/// distinct hostnames for HTTP, HTTPS and TLS; TCP and UDP have none. All
/// indistinct listeners are rejected: the spec forbids picking a winner.
/// HTTPS and TLS passthrough are one family here: one socket serves both,
/// told apart by SNI, so only their hostnames must differ. A UDP listener
/// shares its port with any TCP-borne one: distinct by protocol, and
/// compatible, as its socket is its own. A listener the data plane does
/// not serve conflicts with none: it is rejected alone, as
/// GatewaySpec.listeners has it for TCP listeners an implementation does
/// not support ("the previous rule does not apply").
///
/// Across objects, the merged Gateway's listeners (its own, then each
/// ListenerSet's in turn) have an order, and the earlier keeps its port:
/// only the later of two indistinct listeners of different objects is
/// rejected (ListenerSetSpec.listeners).
pub(crate) fn listener_conflicts(listeners: &[GatewayListeners]) -> HashMap<&str, &'static str> {
    fn reject<'a>(
        conflicts: &mut HashMap<&'a str, &'static str>,
        l: &'a GatewayListeners,
        reason: &'static str,
    ) {
        let slot = conflicts.entry(l.name.as_str()).or_insert(reason);
        if reason == "ProtocolConflict" {
            *slot = reason;
        }
    }
    fn object(l: &GatewayListeners) -> Option<(&str, &str)> {
        crate::kubernetes::listener_sets::owner(&l.name).map(|o| (o.namespace, o.set))
    }
    fn family(protocol: &str) -> &str {
        match protocol {
            "HTTPS" => "TLS",
            other => other,
        }
    }
    let udp = |l: &GatewayListeners| l.protocol == "UDP";
    let conflict = |a: &GatewayListeners, b: &GatewayListeners| -> Option<&'static str> {
        if a.port != b.port || udp(a) != udp(b) {
            None
        } else if family(&a.protocol) != family(&b.protocol) {
            Some("ProtocolConflict")
        } else if matches!(a.protocol.as_str(), "TCP" | "UDP") || a.hostname == b.hostname {
            Some("HostnameConflict")
        } else {
            None
        }
    };
    let mut conflicts: HashMap<&str, &'static str> = HashMap::new();
    // Objects in precedence order, the Gateway's listeners first: one that
    // loses to a listener of an earlier object is out before its own
    // siblings are compared, so it takes none of them down with it.
    let served: Vec<&GatewayListeners> =
        listeners.iter().filter(|l| listener_is_served(l)).collect();
    let mut kept: Vec<&GatewayListeners> = Vec::new();
    for group in served.chunk_by(|a, b| object(a) == object(b)) {
        let mut standing: Vec<&GatewayListeners> = Vec::new();
        for l in group {
            let lost: Vec<&'static str> = kept.iter().filter_map(|k| conflict(k, l)).collect();
            if lost.is_empty() {
                standing.push(l);
            }
            for reason in lost {
                reject(&mut conflicts, l, reason);
            }
        }
        let mut out = vec![false; standing.len()];
        for (i, a) in standing.iter().enumerate() {
            for (j, b) in standing.iter().enumerate().skip(i + 1) {
                if let Some(reason) = conflict(a, b) {
                    reject(&mut conflicts, a, reason);
                    reject(&mut conflicts, b, reason);
                    (out[i], out[j]) = (true, true);
                }
            }
        }
        kept.extend(
            standing
                .iter()
                .zip(&out)
                .filter(|(_, out)| !**out)
                .map(|(l, _)| *l),
        );
    }
    conflicts
}

/// Whether the data plane serves this listener: a protocol it runs, and a
/// TLS listener in Passthrough mode only. TLSRoute is served as passthrough
/// alone; an HTTPS listener terminates.
pub(crate) fn listener_is_served(l: &GatewayListeners) -> bool {
    match l.protocol.as_str() {
        "HTTP" | "HTTPS" | "TCP" | "UDP" => true,
        "TLS" => l
            .tls
            .as_ref()
            .is_some_and(|tls| tls.mode == Some(GatewayListenersTlsMode::Passthrough)),
        _ => false,
    }
}

/// Per-Gateway inputs shared by every `collect_routes` call of one pass.
struct RouteCollectCtx<'a> {
    gateway_name: &'a str,
    gateway_ns: &'a str,
    /// The Gateway and the ListenerSets naming it: what a parentRef may name.
    parents: crate::kubernetes::parent_ref::Parents<'a>,
    /// The Gateway has a portail.epheo.eu/Network address, or a network its
    /// parameters attach to dial out on: the only ways it shares a network
    /// with a Gateway backend.
    on_network: bool,
    gateways: &'a HashMap<(String, String), Vec<u16>>,
    /// The Gateways this one's refs name past their ReferenceGrant.
    watched: std::cell::RefCell<BTreeSet<(String, String)>>,
    listeners: &'a [GatewayListeners],
    namespaces: &'a Recorded<Namespace>,
    reference_grants: &'a Recorded<ReferenceGrant>,
    /// Each backendRef's Service is looked up here: a read of that one.
    services: &'a Recorded<Service>,
    refuse_external_names: bool,
}

/// Gateway API precedence between routes whose matches tie: the oldest
/// creationTimestamp, then "{namespace}/{name}" in alphabetical order
/// (HTTPRouteRule.matches). The string, not the (namespace, name) pair:
/// "a-b/c" sorts before "a/z".
fn precedence<R: GatewayRoute>(a: &R, b: &R) -> std::cmp::Ordering {
    fn key<R: GatewayRoute>(r: &R) -> impl Iterator<Item = u8> + '_ {
        r.route_namespace()
            .bytes()
            .chain(std::iter::once(b'/'))
            .chain(r.identity().0.bytes())
    }
    a.creation_timestamp()
        .cmp(&b.creation_timestamp())
        .then_with(|| key(a).cmp(key(b)))
}

fn asks_for_h2c(service: &Service, port: u16) -> bool {
    let ports = service.spec.iter().flat_map(|s| s.ports.iter().flatten());
    ports
        .filter(|p| p.port == i32::from(port))
        .any(|p| p.app_protocol.as_deref() == Some("kubernetes.io/h2c"))
}

/// Generic route collection with namespace scoping and acceptance tracking.
/// Configs come out in precedence order: the table keeps insertion order
/// among equally specific rules.
/// A backendRef naming another Gateway of this controller, reached on a
/// network both share. One past the ReferenceGrant and not the Gateway
/// itself is watched, valid or not: the target's own events then wake
/// this Gateway. A ref a grant refused subscribes to nothing.
fn check_gateway(
    cx: &RouteCollectCtx,
    kind: &str,
    route_ns: &str,
    backend_name: &str,
    port: u16,
) -> Option<(&'static str, String)> {
    let Some((gw, gw_ns)) = parse_gateway_backend_name(backend_name) else {
        return Some((
            "BackendNotFound",
            format!("Backend Gateway {:?} names no Gateway", backend_name),
        ));
    };
    if !is_reference_allowed(
        cx.reference_grants,
        GATEWAY_GROUP,
        kind,
        route_ns,
        GATEWAY_GROUP,
        "Gateway",
        &gw_ns,
        &gw,
    ) {
        return Some((
            "RefNotPermitted",
            format!(
                "Cross-namespace reference to Gateway {}/{} not allowed by ReferenceGrant",
                gw_ns, gw
            ),
        ));
    }
    if gw == cx.gateway_name && gw_ns == cx.gateway_ns {
        return Some((
            "BackendNotFound",
            "A Gateway cannot be its own backend".into(),
        ));
    }
    cx.watched.borrow_mut().insert((gw_ns.clone(), gw.clone()));
    let Some(ports) = cx.gateways.get(&(gw_ns.clone(), gw.clone())) else {
        return Some((
            "BackendNotFound",
            format!(
                "Backend Gateway {}/{} not found, or not served by this controller",
                gw_ns, gw
            ),
        ));
    };
    if !ports.contains(&port) {
        return Some((
            "BackendNotFound",
            format!(
                "Backend Gateway {}/{} has no listener on port {}",
                gw_ns, gw, port
            ),
        ));
    }
    if !cx.on_network {
        return Some((
            "BackendNotFound",
            format!(
                "Backend Gateway {}/{} is reached on a network both share: this Gateway \
                 needs a portail.epheo.eu/Network address, or a network its parameters \
                 attach with listeners: false",
                gw_ns, gw
            ),
        ));
    }
    None
}

/// A condition's longest message, in characters. The apiserver refuses the
/// whole status over it.
const MAX_CONDITION_MESSAGE: usize = 32_768;

/// The PartiallyInvalid message: Gateway API has it start with "Dropped Rule"
/// and name the rules.
fn dropped_rules(failed: &FailedRules) -> String {
    let rules: Vec<String> = failed.iter().map(|(i, _)| i.to_string()).collect();
    let errors: Vec<String> = failed.iter().map(|(_, e)| e.to_string()).collect();
    let message = format!(
        "Dropped Rule(s) {}, whose requests are answered with an error: {}",
        rules.join(", "),
        errors.join("; ")
    );
    // The errors quote the route's values.
    message.chars().take(MAX_CONDITION_MESSAGE).collect()
}

fn collect_routes<R: GatewayRoute>(
    routes: &[Arc<R>],
    cx: &RouteCollectCtx,
    checks: &mut Checks,
    route_status: &mut Vec<RouteAcceptance>,
) -> Vec<R::Config> {
    let kind = R::KIND;
    let mut ordered: Vec<&R> = routes
        .iter()
        .map(|r| &**r)
        .filter(|r| cx.parents.targeted(r.parent_refs(), r.route_namespace()))
        .collect();
    ordered.sort_by(|a, b| precedence(*a, *b));

    // Ports an older route already serves (ONE_ROUTE_PER_LISTENER kinds).
    // Keyed by port like the table: two listeners on one port share a socket.
    let port_of = |listener: &str| {
        cx.listeners
            .iter()
            .find(|l| l.name == listener)
            .map(|l| l.port)
    };
    let mut claimed: HashSet<i32> = HashSet::new();
    let mut configs = Vec::new();
    for route in ordered {
        let route_ns = route.route_namespace();
        let (name, generation) = route.identity();

        // Evaluate each Gateway-matching parentRef independently: which
        // listeners it selects and whether they admit the route. One status
        // entry per parentRef — a ref pinned to a rejecting section must not
        // inherit Accepted from a sibling ref (previously every ref got the
        // route-wide verdict, and every entry claimed every listener).
        let route_hostnames = route.hostnames();
        let per_parent: Vec<ParentOutcome> = route
            .parent_refs()
            .as_ref()
            .map(|refs| {
                refs.iter()
                    .filter_map(|pr| cx.parents.named(pr, route_ns).map(|parent| (pr, parent)))
                    .map(|(pr, parent)| {
                        let mut served = listeners_for_parent_ref(
                            pr,
                            &parent,
                            cx.listeners,
                            cx.gateway_ns,
                            route_ns,
                            kind,
                            route_hostnames,
                            cx.namespaces,
                        );
                        let attached = served.clone().unwrap_or_default();
                        let mut lost = false;
                        if R::ONE_ROUTE_PER_LISTENER {
                            if let Ok(listeners) = &mut served {
                                listeners
                                    .retain(|l| !port_of(l).is_some_and(|p| claimed.contains(&p)));
                                lost = listeners.is_empty();
                            }
                        }
                        ParentOutcome {
                            parent,
                            section_name: pr.ref_section_name().map(String::from),
                            port: pr.ref_port(),
                            attached,
                            served,
                            lost,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let rejection = |parent: &crate::kubernetes::parent_ref::Named,
                         section_name: &Option<String>,
                         port,
                         reason: &'static str| {
            let message = match reason {
                "NoMatchingListenerHostname" => {
                    "Route hostnames do not intersect with any listener hostname"
                }
                "NoMatchingParent" => "No matching listener found for route parentRef",
                _ => "Route not allowed by any listener policy (namespace/hostname/kind)",
            };
            RouteAcceptance {
                parent: parent.clone(),
                name: name.to_string(),
                namespace: route_ns.to_string(),
                kind,
                accepted: false,
                accepted_reason: reason,
                message: message.to_string(),
                partially_invalid: None,
                refs_resolved: true,
                refs_reason: "ResolvedRefs",
                refs_message: "All references resolved".to_string(),
                generation,
                section_name: section_name.clone(),
                port,
                listener_names: vec![],
            }
        };

        if per_parent.iter().all(|p| p.served.is_err()) {
            for p in &per_parent {
                let reason = p
                    .served
                    .as_ref()
                    .err()
                    .copied()
                    .unwrap_or("NoMatchingParent");
                route_status.push(RouteAcceptance {
                    listener_names: p.attached.clone(),
                    ..rejection(&p.parent, &p.section_name, p.port, reason)
                });
            }
            continue;
        }

        let (mut config, mut failed) = route.convert();
        let refused = match checks.verdict(route, &config) {
            Ok(judged) => {
                for (rule, e) in judged {
                    if !failed.iter().any(|(earlier, _)| *earlier == rule) {
                        failed.push((rule, e));
                    }
                }
                failed.sort_by_key(|(rule, _)| *rule);
                None
            }
            Err(e) => Some(e),
        };

        let mut refs_resolved = true;
        let mut refs_messages = Vec::new();
        let mut as_http1: BTreeSet<String> = BTreeSet::new();
        let mut refs_reason = "ResolvedRefs";
        let mut invalid_mirrors: HashSet<(String, u16)> = HashSet::new();

        // Group/kind (core Service only), cross-namespace ReferenceGrant,
        // service existence and ExternalName refusal: one checker for
        // forward and mirror refs.
        let check_ref =
            |backend_name: &str, group: &str, ref_kind: &str| -> Option<(&'static str, String)> {
                if (!group.is_empty() && group != "core")
                    || (ref_kind != "Service" && !ref_kind.is_empty())
                {
                    return Some((
                        "InvalidKind",
                        format!("Unsupported backend ref group/kind: {}/{}", group, ref_kind),
                    ));
                }
                // backend_name is "{svc}.{ns}.svc"; unparseable names get no
                // further checks (None here means "no error", not failure)
                let (svc_name, svc_ns) = parse_backend_dns_name(backend_name)?;
                if svc_ns != route_ns
                    && !is_reference_allowed(
                        cx.reference_grants,
                        "gateway.networking.k8s.io",
                        kind,
                        route_ns,
                        "",
                        "Service",
                        &svc_ns,
                        &svc_name,
                    )
                {
                    return Some((
                        "RefNotPermitted",
                        format!(
                            "Cross-namespace reference to {}.{} not allowed by ReferenceGrant",
                            svc_name, svc_ns
                        ),
                    ));
                }
                let Some(svc) = cx.services.get(&svc_ns, &svc_name) else {
                    return Some((
                        "BackendNotFound",
                        format!("Backend service {}.{} not found", svc_name, svc_ns),
                    ));
                };
                if cx.refuse_external_names && is_external_name(&svc) {
                    return Some((
                        "InvalidKind",
                        format!(
                            "Backend service {}.{} is of type ExternalName, which this Gateway \
                             refuses unless its GatewayParameters set externalNameBackends: \
                             Allowed",
                            svc_name, svc_ns
                        ),
                    ));
                }
                None
            };

        // A Gateway only by a forward ref of a TCP-borne route: a UDPRoute
        // or a mirror has no PROXY header to carry the client.
        let check_any = |backend_name: &str,
                         port: u16,
                         group: &str,
                         ref_kind: &str,
                         forward: bool|
         -> Option<(&'static str, String)> {
            if let Some(refused) = literal_backend_name(backend_name) {
                return Some(refused);
            }
            if group != GATEWAY_GROUP || ref_kind != "Gateway" {
                return check_ref(backend_name, group, ref_kind);
            }
            if !forward || kind == "UDPRoute" {
                let by = if forward { kind } else { "request mirror" };
                return Some(("InvalidKind", format!("A {} cannot name a Gateway", by)));
            }
            check_gateway(cx, kind, route_ns, backend_name, port)
        };

        // Gateway API has such a ref refused, UnsupportedProtocol. Many of
        // these servers take HTTP/1.1 on the port too: they are served, and
        // the status says how.
        let mut note_h2c = |backend_name: &str, port: u16| {
            let service = parse_backend_dns_name(backend_name);
            if let Some((name, ns)) = service.filter(|_| kind == "HTTPRoute") {
                let service = cx.services.get(&ns, &name);
                if service.is_some_and(|s| asks_for_h2c(&s, port)) {
                    as_http1.insert(format!("{name}.{ns}:{port}"));
                }
            }
        };

        // An invalid ref keeps its weight so its share fails rather
        // than moving to the valid refs (HTTPRouteRule.backendRefs).
        for backend in R::backend_refs_mut(&mut config) {
            if let Some((reason, message)) = check_any(
                &backend.name,
                backend.port,
                &backend.group,
                &backend.kind,
                true,
            ) {
                refs_resolved = false;
                refs_reason = reason;
                refs_messages.push(message);
                backend.invalid = true;
            } else {
                note_h2c(&backend.name, backend.port);
            }
        }
        for (backend_name, port, group, ref_kind) in R::mirror_backend_refs(&config) {
            if let Some((reason, message)) = check_any(backend_name, port, group, ref_kind, false) {
                refs_resolved = false;
                refs_reason = reason;
                refs_messages.push(message);
                invalid_mirrors.insert((backend_name.to_string(), port));
            } else {
                note_h2c(backend_name, port);
            }
        }

        if !invalid_mirrors.is_empty() {
            R::remove_invalid_mirrors(&mut config, &invalid_mirrors);
        }

        if refs_resolved {
            refs_messages.push("All references resolved".to_string());
        }
        if !as_http1.is_empty() {
            let ports: Vec<String> = as_http1.into_iter().collect();
            refs_messages.push(format!(
                "Warning: these ports ask for h2c and get HTTP/1.1, as portail speaks \
                 h2c for a GRPCRoute only: {}",
                ports.join(", ")
            ));
        }
        let refs_message = refs_messages.join("; ");

        // The refs of a refused rule still decide ResolvedRefs, above.
        for (rule, _) in &failed {
            R::fail_rule(&mut config, *rule);
        }
        let all_failed = !failed.is_empty() && failed.len() == R::rule_count(&config);
        let refusal = refused
            .as_ref()
            .or_else(|| failed.first().map(|(_, e)| e).filter(|_| all_failed));
        let (accepted_reason, message) = match refusal {
            None => ("Accepted", "Accepted".to_string()),
            Some(e) => (e.reason.as_str(), format!("Conversion failed: {}", e)),
        };
        let partially_invalid = match (&refusal, failed.first()) {
            (None, Some((_, first))) => Some((first.reason.as_str(), dropped_rules(&failed))),
            _ => None,
        };
        for p in &per_parent {
            match &p.served {
                // A parentRef the listeners admit. One they reject keeps
                // its own rejection reason.
                Ok(_) => route_status.push(RouteAcceptance {
                    parent: p.parent.clone(),
                    name: name.to_string(),
                    namespace: route_ns.to_string(),
                    kind,
                    accepted: refusal.is_none(),
                    accepted_reason,
                    message: if p.lost && refusal.is_none() {
                        "Accepted; an older route serves every listener this parentRef \
                         selects, so this one gets no traffic"
                            .to_string()
                    } else {
                        message.clone()
                    },
                    partially_invalid: partially_invalid.clone(),
                    refs_resolved,
                    refs_reason,
                    refs_message: refs_message.clone(),
                    generation,
                    section_name: p.section_name.clone(),
                    port: p.port,
                    listener_names: p.attached.clone(),
                }),
                Err(reason) => route_status.push(RouteAcceptance {
                    listener_names: p.attached.clone(),
                    ..rejection(&p.parent, &p.section_name, p.port, reason)
                }),
            }
        }
        if refused.is_some() {
            continue;
        }

        let mut attached: Vec<&String> = Vec::new();
        for listener in per_parent
            .iter()
            .filter_map(|p| p.served.as_ref().ok())
            .flatten()
        {
            if !attached.contains(&listener) {
                attached.push(listener);
            }
        }
        if attached.is_empty() {
            continue;
        }
        if R::ONE_ROUTE_PER_LISTENER {
            claimed.extend(attached.iter().filter_map(|l| port_of(l)));
        }
        R::attach(
            &mut config,
            attached
                .into_iter()
                .map(|listener| ParentRef {
                    name: cx.gateway_name.to_string(),
                    section_name: Some(listener.clone()),
                    port: None,
                })
                .collect(),
        );
        configs.push(config);
    }
    configs
}

#[cfg(test)]
mod tests;
