use super::super::converters::backend_dns_name;
use super::super::reads;
use super::*;
use gateway_api::gateways::*;
use gateway_api::referencegrants::v1beta1::{
    ReferenceGrantFrom, ReferenceGrantSpec, ReferenceGrantTo,
};
use k8s_openapi::api::core::v1::{Service, ServiceSpec};
use kube::core::ObjectMeta;
use std::collections::BTreeMap;

/// A pass that remembers no verdict, as every test but the cache's wants.
fn reconcile_to_config(
    gateway: &Gateway,
    snapshot: &ClusterSnapshot,
    cert_data: &CertData,
    services: &TestServices,
) -> Result<ReconcileResult> {
    super::reconcile_to_config(
        gateway,
        snapshot,
        cert_data,
        &services.store(),
        &RouteVerdicts::default(),
        ExternalNameBackends::Refused,
        false,
    )
}

fn default_ns_labels() -> HashMap<String, BTreeMap<String, String>> {
    let mut m = HashMap::new();
    m.insert("default".to_string(), BTreeMap::new());
    m.insert("db".to_string(), BTreeMap::new());
    m.insert("other-ns".to_string(), BTreeMap::new());
    m
}

fn test_known_services() -> HashSet<(String, String)> {
    [
        ("api-svc", "default"),
        ("web-svc", "default"),
        ("db-svc", "default"),
        ("my-svc", "default"),
        ("canary", "default"),
        ("stable", "default"),
        ("coredns", "default"),
        ("backend-tls", "default"),
        ("postgres-primary", "default"),
        ("postgres-replica", "db"),
        ("echo-svc", "default"),
        ("mirror-svc", "default"),
        ("svc", "default"),
        ("v1-svc", "default"),
        ("v2-svc", "default"),
        ("127.0.0.1", "default"),
    ]
    .iter()
    .map(|(s, n)| (s.to_string(), n.to_string()))
    .collect()
}

/// Build a test ClusterSnapshot with the given routes and optional reference grants.
fn test_snapshot(
    http_routes: Vec<HttpRoute>,
    tcp_routes: Vec<TcpRoute>,
    tls_routes: Vec<TlsRoute>,
    udp_routes: Vec<UdpRoute>,
    ns_labels: &HashMap<String, BTreeMap<String, String>>,
    reference_grants: Vec<ReferenceGrant>,
) -> ClusterSnapshot {
    ClusterSnapshot {
        http_routes: http_routes.into_iter().map(Arc::new).collect(),
        tcp_routes: tcp_routes.into_iter().map(Arc::new).collect(),
        tls_routes: tls_routes.into_iter().map(Arc::new).collect(),
        grpc_routes: vec![],
        listener_sets: vec![],
        udp_routes: udp_routes.into_iter().map(Arc::new).collect(),
        namespaces: reads::namespaces(ns_labels),
        reference_grants: reads::grants(reference_grants),
        rate_limit_policies: vec![],
        gateways: HashMap::new(),
    }
}

/// The Services a test cluster holds, by (namespace, name).
#[derive(Clone, Default)]
struct TestServices(BTreeMap<(String, String), Service>);

impl TestServices {
    fn put(&mut self, name: &str, ns: &str, spec: ServiceSpec) {
        let mut svc = Service::default();
        svc.metadata.name = Some(name.into());
        svc.metadata.namespace = Some(ns.into());
        svc.spec = Some(spec);
        self.0.insert((ns.into(), name.into()), svc);
    }

    /// A Service that exists and says nothing more: no VIP, no ports.
    fn insert_known(&mut self, name: &str, ns: &str) {
        self.put(name, ns, ServiceSpec::default());
    }

    fn insert_external_name(&mut self, name: &str, ns: &str) {
        let spec = ServiceSpec {
            type_: Some("ExternalName".into()),
            ..Default::default()
        };
        self.put(name, ns, spec);
    }

    fn insert_cluster_ip(&mut self, name: &str, ns: &str) {
        let spec = ServiceSpec {
            cluster_ip: Some("10.96.0.10".into()),
            ..Default::default()
        };
        self.put(name, ns, spec);
    }

    fn store(&self) -> reads::Recorded<Service> {
        reads::Recorded::of(reads::Kind::Service, self.0.values().cloned())
    }
}

fn empty_services() -> TestServices {
    let mut services = TestServices::default();
    for (name, ns) in test_known_services() {
        services.insert_known(&name, &ns);
    }
    services
}

/// Replace DNS-style backend names (e.g. "127.0.0.1.default.svc") with raw
/// IPs so to_route_table() can resolve them without real DNS.
fn fixup_backends_for_test(config: &mut crate::config::PortailConfig) {
    fn strip_svc_suffix(name: &str) -> String {
        // "127.0.0.1.default.svc" → "127.0.0.1"
        name.strip_suffix(".svc")
            .and_then(|s| s.rsplit_once('.'))
            .map(|(ip, _ns)| ip.to_string())
            .unwrap_or_else(|| name.to_string())
    }
    for rule in config.http_routes.iter_mut().flat_map(|r| &mut r.rules) {
        for b in &mut rule.backend_refs {
            b.name = strip_svc_suffix(&b.name);
        }
        for f in &mut rule.filters {
            if let crate::config::HttpRouteFilter::RequestMirror { config: ref mut mc } = f {
                mc.backend_ref.name = strip_svc_suffix(&mc.backend_ref.name);
            }
        }
    }
    // TCP/UDP/TLS rules are all L4RouteRule; one loop covers the three kinds.
    for rule in config
        .tcp_routes
        .iter_mut()
        .flat_map(|r| &mut r.rules)
        .chain(config.udp_routes.iter_mut().flat_map(|r| &mut r.rules))
        .chain(config.tls_routes.iter_mut().flat_map(|r| &mut r.rules))
    {
        for b in &mut rule.backend_refs {
            b.name = strip_svc_suffix(&b.name);
        }
    }
}

fn test_gateway() -> Gateway {
    Gateway {
        metadata: ObjectMeta {
            name: Some("test-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![GatewayListeners {
                name: "http".to_string(),
                port: 8080,
                protocol: "HTTP".to_string(),
                hostname: Some("*.example.com".to_string()),
                tls: None,
                allowed_routes: None,
            }],
            ..Default::default()
        },
        status: None,
    }
}

fn test_http_route() -> HttpRoute {
    HttpRoute {
        metadata: ObjectMeta {
            name: Some("test-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                section_name: Some("http".to_string()),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/v1".to_string()),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "api-svc".to_string(),
                    port: Some(3000),
                    weight: Some(1),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    }
}

#[test]
fn test_reconcile_basic() {
    let gw = test_gateway();
    let route = test_http_route();
    let ns_labels = default_ns_labels();

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.gateway.name, "test-gw");
    assert_eq!(result.config.gateway.listeners.len(), 1);
    assert_eq!(result.config.gateway.listeners[0].port, 8080);
    assert_eq!(result.config.http_routes.len(), 1);
    assert_eq!(
        result.config.http_routes[0].hostnames,
        vec!["api.example.com"]
    );
    assert_eq!(
        result.config.http_routes[0].rules[0].backend_refs[0].name,
        "api-svc.default.svc"
    );
    assert_eq!(
        result.config.http_routes[0].rules[0].backend_refs[0].port,
        3000
    );
    assert!(result.route_status.iter().all(|r| r.accepted));
}

#[test]
fn test_reconcile_filters_routes_by_gateway() {
    let gw = test_gateway();
    let matching_route = test_http_route();
    let ns_labels = default_ns_labels();

    let other_route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("other-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "other-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["other.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "other-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![matching_route, other_route],
            vec![],
            vec![],
            vec![],
            &ns_labels,
            vec![],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.http_routes.len(), 1);
    assert_eq!(
        result.config.http_routes[0].hostnames,
        vec!["api.example.com"]
    );
}

#[test]
fn test_reconcile_produces_valid_config() {
    let gw = test_gateway();
    let route = test_http_route();
    let ns_labels = default_ns_labels();

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.gateway.listeners[0].protocol, Protocol::HTTP);
    assert_eq!(result.config.http_routes[0].rules.len(), 1);
    let rule = &result.config.http_routes[0].rules[0];
    assert_eq!(rule.matches.len(), 1);
    assert_eq!(
        rule.matches[0].path.as_ref().unwrap().match_type,
        HttpPathMatchType::PathPrefix
    );
    assert_eq!(rule.matches[0].path.as_ref().unwrap().value, "/v1");
    assert_eq!(rule.backend_refs[0].name, "api-svc.default.svc");
}

#[test]
fn test_backend_dns_name_with_namespace() {
    assert_eq!(
        backend_dns_name("my-svc", Some("prod"), "default"),
        "my-svc.prod.svc"
    );
    assert_eq!(
        backend_dns_name("my-svc", None, "default"),
        "my-svc.default.svc"
    );
}

/// `test_http_route` moved to `ns`, its parentRef still naming default/test-gw.
fn route_from_ns(ns: &str) -> HttpRoute {
    let mut route = test_http_route();
    route.metadata.namespace = Some(ns.to_string());
    route.spec.parent_refs.as_mut().unwrap()[0].namespace = Some("default".to_string());
    route
}

#[test]
fn test_namespace_scoping_same() {
    let mut gw = test_gateway();
    gw.metadata.namespace = Some("default".to_string());

    let route = route_from_ns("other-ns");

    let mut ns_labels = default_ns_labels();
    ns_labels.insert("other-ns".to_string(), BTreeMap::new());

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.http_routes.len(), 0);
    assert!(!result.route_status[0].accepted);
}

#[test]
fn test_namespace_scoping_all() {
    use gateway_api::gateways::{
        GatewayListenersAllowedRoutes, GatewayListenersAllowedRoutesNamespaces,
    };

    let mut gw = test_gateway();
    gw.spec.listeners[0].allowed_routes = Some(GatewayListenersAllowedRoutes {
        namespaces: Some(GatewayListenersAllowedRoutesNamespaces {
            from: Some(GatewayListenersAllowedRoutesNamespacesFrom::All),
            selector: None,
        }),
        kinds: None,
    });

    let route = route_from_ns("other-ns");

    let mut ns_labels = default_ns_labels();
    ns_labels.insert("other-ns".to_string(), BTreeMap::new());

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.http_routes.len(), 1);
    assert!(result.route_status[0].accepted);
}

#[test]
fn test_namespace_scoping_selector() {
    use gateway_api::gateways::*;

    let mut gw = test_gateway();
    gw.spec.listeners[0].allowed_routes = Some(GatewayListenersAllowedRoutes {
        namespaces: Some(GatewayListenersAllowedRoutesNamespaces {
            from: Some(GatewayListenersAllowedRoutesNamespacesFrom::Selector),
            selector: Some(GatewayListenersAllowedRoutesNamespacesSelector {
                match_labels: Some(BTreeMap::from([("env".to_string(), "prod".to_string())])),
                match_expressions: None,
            }),
        }),
        kinds: None,
    });

    let route = route_from_ns("prod-ns");

    let mut ns_labels = default_ns_labels();
    ns_labels.insert(
        "prod-ns".to_string(),
        BTreeMap::from([("env".to_string(), "prod".to_string())]),
    );

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![route.clone()],
            vec![],
            vec![],
            vec![],
            &ns_labels,
            vec![],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.http_routes.len(), 1);

    ns_labels.insert(
        "prod-ns".to_string(),
        BTreeMap::from([("env".to_string(), "staging".to_string())]),
    );
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.http_routes.len(), 0);
}

// ---- No routes edge case ----

#[test]
fn test_reconcile_no_routes() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.gateway.name, "test-gw");
    assert!(result.config.http_routes.is_empty());
    assert!(result.config.tcp_routes.is_empty());
    assert!(result.config.tls_routes.is_empty());
    assert!(result.config.udp_routes.is_empty());
    assert!(result.route_status.is_empty());
}

#[test]
fn test_route_without_parent_refs_excluded() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let orphan = HttpRoute {
        metadata: ObjectMeta {
            name: Some("orphan".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: None,
            hostnames: Some(vec!["orphan.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "orphan-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![orphan], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert!(result.config.http_routes.is_empty());
}

// ---- Backend DNS naming ----

#[test]
fn test_backend_dns_name_cross_namespace() {
    assert_eq!(
        backend_dns_name("db-svc", Some("database"), "app"),
        "db-svc.database.svc"
    );
}

// ---- Multiple listeners ----

fn multi_listener_gateway() -> Gateway {
    Gateway {
        metadata: ObjectMeta {
            name: Some("multi-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![
                GatewayListeners {
                    name: "http".to_string(),
                    port: 8080,
                    protocol: "HTTP".to_string(),
                    hostname: None,
                    tls: None,
                    allowed_routes: None,
                },
                GatewayListeners {
                    name: "https".to_string(),
                    port: 8443,
                    protocol: "HTTPS".to_string(),
                    hostname: None,
                    tls: Some(GatewayListenersTls {
                        certificate_refs: Some(vec![GatewayListenersTlsCertificateRefs {
                            name: "my-cert".to_string(),
                            ..Default::default()
                        }]),
                        mode: Some(GatewayListenersTlsMode::Terminate),
                        ..Default::default()
                    }),
                    allowed_routes: None,
                },
                GatewayListeners {
                    name: "tcp".to_string(),
                    port: 5432,
                    protocol: "TCP".to_string(),
                    hostname: None,
                    tls: None,
                    allowed_routes: None,
                },
                GatewayListeners {
                    name: "tls-passthrough".to_string(),
                    port: 6443,
                    protocol: "TLS".to_string(),
                    hostname: None,
                    tls: Some(GatewayListenersTls {
                        mode: Some(GatewayListenersTlsMode::Passthrough),
                        ..Default::default()
                    }),
                    allowed_routes: None,
                },
                GatewayListeners {
                    name: "udp".to_string(),
                    port: 5353,
                    protocol: "UDP".to_string(),
                    hostname: None,
                    tls: None,
                    allowed_routes: None,
                },
            ],
            ..Default::default()
        },
        status: None,
    }
}

#[test]
fn test_multiple_listeners() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.gateway.listeners.len(), 5);
    assert_eq!(result.config.gateway.listeners[0].protocol, Protocol::HTTP);
    assert_eq!(result.config.gateway.listeners[1].protocol, Protocol::HTTPS);
    assert_eq!(result.config.gateway.listeners[2].protocol, Protocol::TCP);
    assert_eq!(result.config.gateway.listeners[3].protocol, Protocol::TLS);
    assert_eq!(result.config.gateway.listeners[4].protocol, Protocol::UDP);
}

#[test]
fn test_tls_terminate_listener() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let certs = HashMap::from([(
        ("my-cert".to_string(), "default".to_string()),
        (b"cert".to_vec(), b"key".to_vec()),
    )]);
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![], &ns_labels, vec![]),
        &certs,
        &empty_services(),
    )
    .unwrap();

    let https = &result.config.gateway.listeners[1];
    let tls = https.tls.as_ref().unwrap();
    assert_eq!(tls.mode, TlsMode::Terminate);
    assert_eq!(tls.certificate_refs[0].name, "my-cert");
}

#[test]
fn test_tls_passthrough_listener() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    let tls_listener = &result.config.gateway.listeners[3];
    let tls = tls_listener.tls.as_ref().unwrap();
    assert_eq!(tls.mode, TlsMode::Passthrough);
    assert!(tls.certificate_refs.is_empty());
}

#[test]
fn test_unsupported_protocol_listener_isolated() {
    // A GRPC listener must not take down the HTTP listener beside it —
    // previously one bad listener failed conversion of the whole Gateway.
    let mut gw = test_gateway();
    gw.spec.listeners.push(GatewayListeners {
        name: "grpc".to_string(),
        port: 9090,
        protocol: "GRPC".to_string(),
        hostname: None,
        tls: None,
        allowed_routes: None,
    });
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.gateway.listeners.len(), 1);
    assert_eq!(result.config.gateway.listeners[0].name, "http");
}

// ---- TCP route conversion ----

#[test]
fn test_tcp_route_conversion() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let tcp_route = TcpRoute {
        metadata: ObjectMeta {
            name: Some("db-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TcpRouteSpec {
            parent_refs: Some(vec![TcpRouteParentRefs {
                name: "multi-gw".to_string(),
                section_name: Some("tcp".to_string()),
                ..Default::default()
            }]),
            rules: vec![TcpRouteRules {
                backend_refs: vec![
                    TcpRouteRulesBackendRefs {
                        name: "postgres-primary".to_string(),
                        port: Some(5432),
                        weight: Some(3),
                        ..Default::default()
                    },
                    TcpRouteRulesBackendRefs {
                        name: "postgres-replica".to_string(),
                        port: Some(5432),
                        weight: Some(1),
                        namespace: Some("db".to_string()),
                        ..Default::default()
                    },
                ],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };

    // ReferenceGrant allowing TCPRoute in default NS to reference Service in db NS
    let ref_grant = ReferenceGrant {
        metadata: ObjectMeta {
            name: Some("allow-db".to_string()),
            namespace: Some("db".to_string()),
            ..Default::default()
        },
        spec: ReferenceGrantSpec {
            from: vec![ReferenceGrantFrom {
                group: "gateway.networking.k8s.io".to_string(),
                kind: "TCPRoute".to_string(),
                namespace: "default".to_string(),
            }],
            to: vec![ReferenceGrantTo {
                group: "".to_string(),
                kind: "Service".to_string(),
                name: None,
            }],
        },
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![],
            vec![tcp_route],
            vec![],
            vec![],
            &ns_labels,
            vec![ref_grant],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.tcp_routes.len(), 1);
    let rule = &result.config.tcp_routes[0].rules[0];
    assert_eq!(rule.backend_refs.len(), 2);
    assert_eq!(rule.backend_refs[0].name, "postgres-primary.default.svc");
    assert_eq!(rule.backend_refs[0].port, 5432);
    assert_eq!(rule.backend_refs[0].weight, 3);
    assert_eq!(rule.backend_refs[1].name, "postgres-replica.db.svc");
}

// ---- TLS route conversion ----

#[test]
fn test_tls_route_conversion() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let tls_route = TlsRoute {
        metadata: ObjectMeta {
            name: Some("tls-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TlsRouteSpec {
            parent_refs: Some(vec![TlsRouteParentRefs {
                name: "multi-gw".to_string(),
                section_name: Some("tls-passthrough".to_string()),
                ..Default::default()
            }]),
            hostnames: vec![
                "secure.example.com".to_string(),
                "*.internal.example.com".to_string(),
            ],
            rules: vec![TlsRouteRules {
                backend_refs: vec![TlsRouteRulesBackendRefs {
                    name: "backend-tls".to_string(),
                    port: Some(8443),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![tls_route], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.tls_routes.len(), 1);
    assert_eq!(
        result.config.tls_routes[0].hostnames,
        vec!["secure.example.com", "*.internal.example.com"]
    );
    assert_eq!(
        result.config.tls_routes[0].rules[0].backend_refs[0].name,
        "backend-tls.default.svc"
    );
    assert_eq!(
        result.config.tls_routes[0].rules[0].backend_refs[0].port,
        8443
    );
}

// ---- UDP route conversion ----

#[test]
fn test_udp_route_conversion() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();
    let udp_route = UdpRoute {
        metadata: ObjectMeta {
            name: Some("dns-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: UdpRouteSpec {
            parent_refs: Some(vec![UdpRouteParentRefs {
                name: "multi-gw".to_string(),
                section_name: Some("udp".to_string()),
                ..Default::default()
            }]),
            rules: vec![UdpRouteRules {
                backend_refs: vec![UdpRouteRulesBackendRefs {
                    name: "coredns".to_string(),
                    port: Some(53),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![], vec![], vec![udp_route], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.udp_routes.len(), 1);
    assert_eq!(
        result.config.udp_routes[0].rules[0].backend_refs[0].name,
        "coredns.default.svc"
    );
    assert_eq!(
        result.config.udp_routes[0].rules[0].backend_refs[0].port,
        53
    );
}

// ---- HTTP path match types ----

#[test]
fn test_exact_path_match() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("exact-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::Exact),
                        value: Some("/health".to_string()),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "health-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let m = &result.config.http_routes[0].rules[0].matches[0];
    assert_eq!(
        m.path.as_ref().unwrap().match_type,
        HttpPathMatchType::Exact
    );
    assert_eq!(m.path.as_ref().unwrap().value, "/health");
}

#[test]
fn test_regex_path_match() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("regex-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::RegularExpression),
                        value: Some("/users/\\d+".to_string()),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "users-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let m = &result.config.http_routes[0].rules[0].matches[0];
    assert_eq!(
        m.path.as_ref().unwrap().match_type,
        HttpPathMatchType::RegularExpression
    );
    assert_eq!(m.path.as_ref().unwrap().value, "/users/\\d+");
}

// ---- Header and query param matching ----

#[test]
fn test_header_match_exact_and_regex() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("header-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/".to_string()),
                    }),
                    headers: Some(vec![
                        HttpRouteRulesMatchesHeaders {
                            name: "X-Env".to_string(),
                            value: "canary".to_string(),
                            r#type: Some(HttpRouteRulesMatchesHeadersType::Exact),
                        },
                        HttpRouteRulesMatchesHeaders {
                            name: "X-Request-Id".to_string(),
                            value: "^[a-f0-9-]+$".to_string(),
                            r#type: Some(HttpRouteRulesMatchesHeadersType::RegularExpression),
                        },
                    ]),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "canary-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let headers = &result.config.http_routes[0].rules[0].matches[0].headers;
    assert_eq!(headers.len(), 2);
    assert_eq!(headers[0].name, "X-Env");
    assert_eq!(headers[0].match_type, StringMatchType::Exact);
    assert_eq!(headers[1].name, "X-Request-Id");
    assert_eq!(headers[1].match_type, StringMatchType::RegularExpression);
}

#[test]
fn test_query_param_match() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("qp-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/search".to_string()),
                    }),
                    query_params: Some(vec![
                        HttpRouteRulesMatchesQueryParams {
                            name: "format".to_string(),
                            value: "json".to_string(),
                            r#type: Some(HttpRouteRulesMatchesQueryParamsType::Exact),
                        },
                        HttpRouteRulesMatchesQueryParams {
                            name: "id".to_string(),
                            value: "^\\d+$".to_string(),
                            r#type: Some(HttpRouteRulesMatchesQueryParamsType::RegularExpression),
                        },
                    ]),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "search-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let qps = &result.config.http_routes[0].rules[0].matches[0].query_params;
    assert_eq!(qps.len(), 2);
    assert_eq!(qps[0].name, "format");
    assert_eq!(qps[0].match_type, StringMatchType::Exact);
    assert_eq!(qps[1].name, "id");
    assert_eq!(qps[1].match_type, StringMatchType::RegularExpression);
}

// ---- Weighted backends ----

#[test]
fn test_weighted_backends() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("weighted-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![
                    HttpRouteRulesBackendRefs {
                        name: "stable".to_string(),
                        port: Some(80),
                        weight: Some(90),
                        ..Default::default()
                    },
                    HttpRouteRulesBackendRefs {
                        name: "canary".to_string(),
                        port: Some(80),
                        weight: Some(10),
                        ..Default::default()
                    },
                ]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let backends = &result.config.http_routes[0].rules[0].backend_refs;
    assert_eq!(backends.len(), 2);
    assert_eq!(backends[0].name, "stable.default.svc");
    assert_eq!(backends[0].weight, 90);
    assert_eq!(backends[1].name, "canary.default.svc");
    assert_eq!(backends[1].weight, 10);
}

#[test]
fn test_default_weight_and_port() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("defaults-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let br = &result.config.http_routes[0].rules[0].backend_refs[0];
    assert_eq!(br.port, 80);
    assert_eq!(br.weight, 1);
}

// ---- Multiple rules per route ----

#[test]
fn test_multiple_rules_per_route() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("multi-rule".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![
                HttpRouteRules {
                    matches: Some(vec![HttpRouteRulesMatches {
                        path: Some(HttpRouteRulesMatchesPath {
                            r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                            value: Some("/v1".to_string()),
                        }),
                        ..Default::default()
                    }]),
                    backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                        name: "v1-svc".to_string(),
                        port: Some(80),
                        ..Default::default()
                    }]),
                    ..Default::default()
                },
                HttpRouteRules {
                    matches: Some(vec![HttpRouteRulesMatches {
                        path: Some(HttpRouteRulesMatchesPath {
                            r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                            value: Some("/v2".to_string()),
                        }),
                        ..Default::default()
                    }]),
                    backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                        name: "v2-svc".to_string(),
                        port: Some(80),
                        ..Default::default()
                    }]),
                    ..Default::default()
                },
            ]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    assert_eq!(result.config.http_routes[0].rules.len(), 2);
    assert_eq!(
        result.config.http_routes[0].rules[0].backend_refs[0].name,
        "v1-svc.default.svc"
    );
    assert_eq!(
        result.config.http_routes[0].rules[1].backend_refs[0].name,
        "v2-svc.default.svc"
    );
}

// ---- HTTP filters ----

#[test]
fn test_request_header_modifier_filter() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("hdr-mod-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::RequestHeaderModifier,
                    request_header_modifier: Some(HttpRouteRulesFiltersRequestHeaderModifier {
                        add: Some(vec![HttpRouteRulesFiltersRequestHeaderModifierAdd {
                            name: "X-Added".to_string(),
                            value: "yes".to_string(),
                        }]),
                        set: Some(vec![HttpRouteRulesFiltersRequestHeaderModifierSet {
                            name: "X-Set".to_string(),
                            value: "always".to_string(),
                        }]),
                        remove: Some(vec!["X-Remove".to_string()]),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let filters = &result.config.http_routes[0].rules[0].filters;
    assert_eq!(filters.len(), 1);
    match &filters[0] {
        HttpRouteFilter::RequestHeaderModifier { config } => {
            assert_eq!(config.add[0].name, "X-Added");
            assert_eq!(config.set[0].name, "X-Set");
            assert_eq!(config.remove, vec!["X-Remove"]);
        }
        _ => panic!("expected RequestHeaderModifier"),
    }
}

#[test]
fn test_response_header_modifier_filter() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("resp-hdr-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::ResponseHeaderModifier,
                    response_header_modifier: Some(HttpRouteRulesFiltersResponseHeaderModifier {
                        add: Some(vec![HttpRouteRulesFiltersResponseHeaderModifierAdd {
                            name: "X-Response".to_string(),
                            value: "modified".to_string(),
                        }]),
                        set: None,
                        remove: Some(vec!["Server".to_string()]),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    match &result.config.http_routes[0].rules[0].filters[0] {
        HttpRouteFilter::ResponseHeaderModifier { config } => {
            assert_eq!(config.add[0].name, "X-Response");
            assert_eq!(config.remove, vec!["Server"]);
        }
        _ => panic!("expected ResponseHeaderModifier"),
    }
}

#[test]
fn test_request_redirect_filter() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("redirect-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::RequestRedirect,
                    request_redirect: Some(HttpRouteRulesFiltersRequestRedirect {
                        scheme: Some(HttpRouteRulesFiltersRequestRedirectScheme::Https),
                        hostname: Some("secure.example.com".to_string()),
                        port: Some(443),
                        path: Some(HttpRouteRulesFiltersRequestRedirectPath {
                            r#type: HttpRouteRulesFiltersRequestRedirectPathType::ReplaceFullPath,
                            replace_full_path: Some("/new-path".to_string()),
                            replace_prefix_match: None,
                        }),
                        status_code: Some(301),
                    }),
                    ..Default::default()
                }]),
                backend_refs: None,
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    match &result.config.http_routes[0].rules[0].filters[0] {
        HttpRouteFilter::RequestRedirect { config } => {
            assert_eq!(config.scheme.as_deref(), Some("https"));
            assert_eq!(config.hostname.as_deref(), Some("secure.example.com"));
            assert_eq!(config.port, Some(443));
            assert_eq!(config.status_code, 301);
            assert!(
                matches!(&config.path, Some(HttpURLRewritePath::ReplaceFullPath { value }) if value == "/new-path")
            );
        }
        _ => panic!("expected RequestRedirect"),
    }
}

#[test]
fn test_url_rewrite_filter() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("rewrite-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::UrlRewrite,
                    url_rewrite: Some(HttpRouteRulesFiltersUrlRewrite {
                        hostname: Some("internal.example.com".to_string()),
                        path: Some(HttpRouteRulesFiltersUrlRewritePath {
                            r#type: HttpRouteRulesFiltersUrlRewritePathType::ReplacePrefixMatch,
                            replace_prefix_match: Some("/new".to_string()),
                            replace_full_path: None,
                        }),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    match &result.config.http_routes[0].rules[0].filters[0] {
        HttpRouteFilter::URLRewrite { config } => {
            assert_eq!(config.hostname.as_deref(), Some("internal.example.com"));
            assert!(
                matches!(&config.path, Some(HttpURLRewritePath::ReplacePrefixMatch { value }) if value == "/new")
            );
        }
        _ => panic!("expected URLRewrite"),
    }
}

#[test]
fn test_request_mirror_filter() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("mirror-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::RequestMirror,
                    request_mirror: Some(HttpRouteRulesFiltersRequestMirror {
                        backend_ref: HttpRouteRulesFiltersRequestMirrorBackendRef {
                            name: "mirror-svc".to_string(),
                            port: Some(9090),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "api-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    match &result.config.http_routes[0].rules[0].filters[0] {
        HttpRouteFilter::RequestMirror { config } => {
            assert_eq!(config.backend_ref.name, "mirror-svc.default.svc");
            assert_eq!(config.backend_ref.port, 9090);
        }
        _ => panic!("expected RequestMirror"),
    }
}

/// A route with one matching and one dangling parentRef must get one
/// Accepted and one rejected status entry — previously every parentRef
/// inherited the route-wide verdict, so the dangling ref read Accepted.
#[test]
fn test_multi_parentref_mixed_acceptance() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let mut route = test_http_route();
    route
        .spec
        .parent_refs
        .as_mut()
        .unwrap()
        .push(HttpRouteParentRefs {
            name: "test-gw".to_string(),
            section_name: Some("nonexistent".to_string()),
            ..Default::default()
        });

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.route_status.len(), 2);
    let ok = result
        .route_status
        .iter()
        .find(|ra| ra.section_name.as_deref() == Some("http"))
        .unwrap();
    assert!(ok.accepted);
    assert_eq!(ok.listener_names, vec!["http".to_string()]);

    let dangling = result
        .route_status
        .iter()
        .find(|ra| ra.section_name.as_deref() == Some("nonexistent"))
        .unwrap();
    assert!(!dangling.accepted);
    assert_eq!(dangling.accepted_reason, "NoMatchingParent");
    assert!(dangling.listener_names.is_empty());

    // The route still serves via its valid parentRef.
    assert_eq!(result.config.http_routes.len(), 1);
}

/// Cross-namespace mirror ref helper: HTTPRoute in default mirroring to
/// postgres-replica in db (a known service).
fn mirror_route_to_db() -> HttpRoute {
    HttpRoute {
        metadata: ObjectMeta {
            name: Some("mirror-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::RequestMirror,
                    request_mirror: Some(HttpRouteRulesFiltersRequestMirror {
                        backend_ref: HttpRouteRulesFiltersRequestMirrorBackendRef {
                            name: "postgres-replica".to_string(),
                            port: Some(9090),
                            namespace: Some("db".to_string()),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "api-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    }
}

fn http_mirror_grant() -> ReferenceGrant {
    ReferenceGrant {
        metadata: ObjectMeta {
            name: Some("allow-mirror".to_string()),
            namespace: Some("db".to_string()),
            ..Default::default()
        },
        spec: ReferenceGrantSpec {
            from: vec![ReferenceGrantFrom {
                group: "gateway.networking.k8s.io".to_string(),
                kind: "HTTPRoute".to_string(),
                namespace: "default".to_string(),
            }],
            to: vec![ReferenceGrantTo {
                group: "".to_string(),
                kind: "Service".to_string(),
                name: None,
            }],
        },
    }
}

/// A cross-namespace mirror without a ReferenceGrant previously bypassed
/// grant validation entirely — any route could shadow traffic into any
/// namespace. The mirror must be dropped (primary traffic unaffected)
/// and reported as RefNotPermitted.
#[test]
fn test_mirror_cross_ns_without_grant_dropped() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![mirror_route_to_db()],
            vec![],
            vec![],
            vec![],
            &ns_labels,
            vec![],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    let rule = &result.config.http_routes[0].rules[0];
    assert!(rule.filters.is_empty(), "ungranted mirror must be dropped");
    assert_eq!(rule.backend_refs.len(), 1, "primary backends untouched");

    let ra = &result.route_status[0];
    assert!(ra.accepted, "route itself stays accepted");
    assert!(!ra.refs_resolved);
    assert_eq!(ra.refs_reason, "RefNotPermitted");
}

#[test]
fn test_mirror_cross_ns_with_grant_kept() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![mirror_route_to_db()],
            vec![],
            vec![],
            vec![],
            &ns_labels,
            vec![http_mirror_grant()],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    let rule = &result.config.http_routes[0].rules[0];
    assert_eq!(rule.filters.len(), 1, "granted mirror is kept");
    assert!(result.route_status[0].refs_resolved);
}

#[test]
fn test_mirror_to_unknown_service_dropped() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let mut route = mirror_route_to_db();
    if let Some(rules) = route.spec.rules.as_mut() {
        let f = rules[0].filters.as_mut().unwrap();
        let rm = f[0].request_mirror.as_mut().unwrap();
        rm.backend_ref.name = "ghost-svc".to_string();
        rm.backend_ref.namespace = None;
    }
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    let rule = &result.config.http_routes[0].rules[0];
    assert!(rule.filters.is_empty());
    let ra = &result.route_status[0];
    assert!(!ra.refs_resolved);
    assert_eq!(ra.refs_reason, "BackendNotFound");
}

/// `test_http_route`'s backend, `api-svc`, as an ExternalName Service.
fn api_svc_external_name() -> (ClusterSnapshot, TestServices) {
    let snapshot = test_snapshot(
        vec![test_http_route()],
        vec![],
        vec![],
        vec![],
        &default_ns_labels(),
        vec![],
    );
    let mut services = empty_services();
    services.insert_external_name("api-svc", "default");
    (snapshot, services)
}

/// Gateway API BackendObjectReference: implementations SHOULD NOT support
/// ExternalName Services. The Service's own namespace picks the name the
/// Gateway would dial.
#[test]
fn external_name_backend_is_refused_by_default() {
    let (snapshot, services) = api_svc_external_name();
    let result =
        reconcile_to_config(&test_gateway(), &snapshot, &HashMap::new(), &services).unwrap();

    let ra = &result.route_status[0];
    assert!(ra.accepted);
    assert!(!ra.refs_resolved);
    assert_eq!(ra.refs_reason, "InvalidKind");
    assert!(
        ra.refs_message.contains("ExternalName"),
        "{}",
        ra.refs_message
    );
    assert!(result.config.http_routes[0].rules[0].backend_refs[0].invalid);
    assert!(
        crate::kubernetes::services::referenced_backends(&result.config).is_empty(),
        "the name it holds never reaches the data plane"
    );
}

#[test]
fn external_name_backend_is_followed_when_allowed() {
    let (snapshot, services) = api_svc_external_name();
    let result = super::reconcile_to_config(
        &test_gateway(),
        &snapshot,
        &HashMap::new(),
        &services.store(),
        &RouteVerdicts::default(),
        ExternalNameBackends::Allowed,
        false,
    )
    .unwrap();

    assert!(result.route_status[0].refs_resolved);
    assert!(!result.config.http_routes[0].rules[0].backend_refs[0].invalid);
}

// ---- Filter values spliced into HTTP/1 bytes ----

fn route_with_filters(
    name: &str,
    filters: Vec<HttpRouteRulesFilters>,
    backend_filters: Vec<HttpRouteRulesBackendRefsFilters>,
) -> HttpRoute {
    HttpRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                filters: Some(filters),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    port: Some(80),
                    filters: Some(backend_filters),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    }
}

fn reconcile_http(routes: Vec<HttpRoute>) -> ReconcileResult {
    reconcile_to_config(
        &test_gateway(),
        &test_snapshot(routes, vec![], vec![], vec![], &default_ns_labels(), vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap()
}

/// The CRD patterns header names but not values, and nothing on this path
/// runs `PortailConfig::validate()`: a CRLF value used to reach the backend
/// as an injected header. Its rule must reach the data plane without
/// it and say why in status, while the other routes keep serving.
#[test]
fn test_crlf_header_value_fails_its_rule_and_reports_it() {
    let crlf_set = HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::RequestHeaderModifier,
        request_header_modifier: Some(HttpRouteRulesFiltersRequestHeaderModifier {
            set: Some(vec![HttpRouteRulesFiltersRequestHeaderModifierSet {
                name: "X-Tenant".to_string(),
                value: "a\r\nX-Injected: 1".to_string(),
            }]),
            ..Default::default()
        }),
        ..Default::default()
    };
    let result = reconcile_http(vec![
        route_with_filters("crlf-route", vec![crlf_set], vec![]),
        test_http_route(),
    ]);

    let refs: Vec<usize> = result
        .config
        .http_routes
        .iter()
        .map(|r| r.rules[0].backend_refs.len())
        .collect();
    assert_eq!(refs, [0, 1], "the sibling alone forwards");
    assert!(result.config.http_routes[0].rules[0].filters.is_empty());

    let ra = result
        .route_status
        .iter()
        .find(|ra| ra.name == "crlf-route")
        .unwrap();
    assert!(!ra.accepted);
    assert_eq!(ra.accepted_reason, "UnsupportedValue");
    assert!(
        ra.message.contains(
            "rule 0: filter 0: RequestHeaderModifier set[0].value (header \"X-Tenant\"): control character 0x0d"
        ),
        "{}",
        ra.message
    );
    assert!(!ra.message.contains("X-Injected"), "{}", ra.message);
    // Still attached by allowedRoutes and parentRef: attachedRoutes counts it.
    assert_eq!(ra.listener_names, vec!["http".to_string()]);

    let sibling = result
        .route_status
        .iter()
        .find(|ra| ra.name == "test-route")
        .unwrap();
    assert!(sibling.accepted);
}

#[test]
fn test_injection_in_any_wire_bound_filter_field_rejects_route() {
    let response_add_lf = HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::ResponseHeaderModifier,
        response_header_modifier: Some(HttpRouteRulesFiltersResponseHeaderModifier {
            add: Some(vec![HttpRouteRulesFiltersResponseHeaderModifierAdd {
                name: "X-A".to_string(),
                value: "a\nSet-Cookie: s=1".to_string(),
            }]),
            ..Default::default()
        }),
        ..Default::default()
    };
    let remove_crlf = HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::RequestHeaderModifier,
        request_header_modifier: Some(HttpRouteRulesFiltersRequestHeaderModifier {
            remove: Some(vec!["X-A\r\nX-B".to_string()]),
            ..Default::default()
        }),
        ..Default::default()
    };
    let redirect = |hostname: Option<&str>, full_path: Option<&str>| HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::RequestRedirect,
        request_redirect: Some(HttpRouteRulesFiltersRequestRedirect {
            hostname: hostname.map(str::to_string),
            path: full_path.map(|p| HttpRouteRulesFiltersRequestRedirectPath {
                r#type: HttpRouteRulesFiltersRequestRedirectPathType::ReplaceFullPath,
                replace_full_path: Some(p.to_string()),
                replace_prefix_match: None,
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    let rewrite = |hostname: Option<&str>, prefix: Option<&str>| HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::UrlRewrite,
        url_rewrite: Some(HttpRouteRulesFiltersUrlRewrite {
            hostname: hostname.map(str::to_string),
            path: prefix.map(|p| HttpRouteRulesFiltersUrlRewritePath {
                r#type: HttpRouteRulesFiltersUrlRewritePathType::ReplacePrefixMatch,
                replace_prefix_match: Some(p.to_string()),
                replace_full_path: None,
            }),
        }),
        ..Default::default()
    };

    let cases = [
        (response_add_lf, "ResponseHeaderModifier add[0].value"),
        (remove_crlf, "RequestHeaderModifier remove[0]"),
        (
            redirect(Some("evil.com\r\nSet-Cookie: s=1"), None),
            "RequestRedirect hostname",
        ),
        (
            redirect(None, Some("/a\r\nSet-Cookie: s=1")),
            "RequestRedirect path.replaceFullPath",
        ),
        (rewrite(Some("a b"), None), "URLRewrite hostname"),
        (
            rewrite(None, Some("/x HTTP/1.1\r\n\r\nGET /admin")),
            "URLRewrite path.replacePrefixMatch",
        ),
    ];
    for (filter, field) in cases {
        // The CRD refuses a redirect beside backendRefs.
        let redirects = filter.r#type == HttpRouteRulesFiltersType::RequestRedirect;
        let mut route = route_with_filters("inj", vec![filter], vec![]);
        if redirects {
            route.spec.rules.as_mut().unwrap()[0].backend_refs = None;
        }
        let result = reconcile_http(vec![route]);
        assert_answers_errors_only(&result, 1);
        let ra = &result.route_status[0];
        assert!(!ra.accepted, "{field}");
        assert!(
            ra.message.contains(&format!("rule 0: filter 0: {field}")),
            "{}",
            ra.message
        );
    }
}

fn backend_set_header(value: &str) -> HttpRouteRulesBackendRefsFilters {
    HttpRouteRulesBackendRefsFilters {
        r#type: HttpRouteRulesBackendRefsFiltersType::RequestHeaderModifier,
        request_header_modifier: Some(HttpRouteRulesBackendRefsFiltersRequestHeaderModifier {
            set: Some(vec![
                HttpRouteRulesBackendRefsFiltersRequestHeaderModifierSet {
                    name: "X-Backend".to_string(),
                    value: value.to_string(),
                },
            ]),
            ..Default::default()
        }),
        ..Default::default()
    }
}

#[test]
fn test_backend_ref_header_modifier_values_are_checked() {
    let result = reconcile_http(vec![route_with_filters(
        "backend-hdr",
        vec![],
        vec![backend_set_header("v1")],
    )]);
    assert!(result.route_status[0].accepted);
    let backend = &result.config.http_routes[0].rules[0].backend_refs[0];
    assert!(matches!(
        &backend.filters[..],
        [HttpRouteFilter::RequestHeaderModifier { config }] if config.set[0].value == "v1"
    ));

    let result = reconcile_http(vec![route_with_filters(
        "backend-crlf",
        vec![],
        vec![backend_set_header("v1\r\nX-Injected: 1")],
    )]);
    assert_answers_errors_only(&result, 1);
    let ra = &result.route_status[0];
    assert!(!ra.accepted);
    assert!(
        ra.message
            .contains("rule 0: backendRef 0: filter 0: RequestHeaderModifier set[0].value"),
        "{}",
        ra.message
    );
}

/// Backend-level filters other than header modifiers used to be dropped
/// silently: the data plane never runs them, so the route served without.
#[test]
fn test_unsupported_backend_ref_filter_rejects_route() {
    let redirect = HttpRouteRulesBackendRefsFilters {
        r#type: HttpRouteRulesBackendRefsFiltersType::RequestRedirect,
        request_redirect: Some(HttpRouteRulesBackendRefsFiltersRequestRedirect {
            hostname: Some("example.org".to_string()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let result = reconcile_http(vec![route_with_filters(
        "backend-redirect",
        vec![],
        vec![redirect],
    )]);
    assert_answers_errors_only(&result, 1);
    let ra = &result.route_status[0];
    assert!(!ra.accepted);
    assert!(
        ra.message.contains(
            "rule 0: backendRef 0: filter 0: RequestRedirect is not supported on a backendRef"
        ),
        "{}",
        ra.message
    );
}

/// One rule under `parentRefs: [test-gw]` and `api.example.com`.
fn route_with_rule(name: &str, rule: serde_json::Value) -> HttpRoute {
    serde_json::from_value(serde_json::json!({
        "apiVersion": "gateway.networking.k8s.io/v1",
        "kind": "HTTPRoute",
        "metadata": {"name": name, "namespace": "default"},
        "spec": {
            "parentRefs": [{"name": "test-gw"}],
            "hostnames": ["api.example.com"],
            "rules": [rule]
        }
    }))
    .unwrap()
}

fn rejection<'a>(result: &'a ReconcileResult, name: &str) -> &'a RouteAcceptance {
    let ra = result
        .route_status
        .iter()
        .find(|ra| ra.name == name)
        .unwrap();
    assert!(!ra.accepted, "{name}: {}", ra.message);
    ra
}

/// Every route's every rule has its matches alone: no filter runs, nothing
/// is forwarded, and the table build takes it.
fn assert_answers_errors_only(result: &ReconcileResult, routes: usize) {
    assert_eq!(result.config.http_routes.len(), routes);
    for rule in result.config.http_routes.iter().flat_map(|r| &r.rules) {
        assert!(rule.filters.is_empty() && rule.backend_refs.is_empty());
        assert!(rule.timeouts.is_none() && rule.retry.is_none());
    }
    result.config.to_route_table_strict().unwrap();
}

/// A redirect rule never forwards. A cluster that skips the CRD's CEL
/// check can still send backendRefs beside it, and one naming no Service
/// turned ResolvedRefs False (BackendNotFound). They are left out: never
/// checked, resolved or probed.
#[test]
fn a_redirect_rule_leaves_its_backend_refs_out() {
    let route = route_with_rule(
        "redirect",
        serde_json::json!({"filters": [
            {"type": "RequestRedirect", "requestRedirect": {"scheme": "https"}}
        ], "backendRefs": [{"name": "ghost-svc", "port": 80}]}),
    );
    let result = reconcile_http(vec![route]);
    let ra = status_of(&result, "redirect");
    assert!(ra.accepted, "{}", ra.message);
    assert!(ra.refs_resolved, "{}: {}", ra.refs_reason, ra.refs_message);
    assert!(result.config.http_routes[0].rules[0]
        .backend_refs
        .is_empty());
    assert!(crate::kubernetes::services::referenced_backends(&result.config).is_empty());
}

/// Acceptance never compiled regexes: the route read Accepted, then failed
/// the table build for the whole Gateway.
#[test]
fn test_bad_regex_route_is_rejected_alone() {
    let bad = route_with_rule(
        "bad-regex",
        serde_json::json!({"matches": [{"path": {"type": "RegularExpression", "value": "/(?=x)"}}],
                           "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let result = reconcile_http(vec![bad, test_http_route()]);
    let ra = rejection(&result, "bad-regex");
    assert_eq!(ra.accepted_reason, "UnsupportedValue");
    assert!(
        ra.message
            .contains("rule 0: match 0: Invalid path regex '/(?=x)'"),
        "{}",
        ra.message
    );
    // Still attached by allowedRoutes: Listener.attachedRoutes counts it.
    assert_eq!(ra.listener_names, vec!["http".to_string()]);
    assert_eq!(result.config.http_routes.len(), 1, "only the sibling");
    let mut config = result.config.clone();
    fixup_backends_for_test(&mut config);
    assert!(config.to_route_table().is_ok());
}

/// Acceptance compiled every route's regexes on every pass, status echoes
/// and requeues included. A verdict now stands while the route's
/// generation does, and leaves with the route.
#[test]
fn a_route_verdict_stands_until_its_generation_moves() {
    let mut route = route_with_rule(
        "r",
        serde_json::json!({"matches": [{"path": {"type": "RegularExpression", "value": "/a.*"}}],
                           "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    route.metadata.uid = Some("r-uid".to_string());
    route.metadata.generation = Some(1);
    let verdicts = RouteVerdicts::default();
    let pass = |routes: Vec<HttpRoute>| {
        let snapshot = test_snapshot(routes, vec![], vec![], vec![], &default_ns_labels(), vec![]);
        super::reconcile_to_config(
            &test_gateway(),
            &snapshot,
            &HashMap::new(),
            &empty_services().store(),
            &verdicts,
            ExternalNameBackends::Refused,
            false,
        )
        .unwrap()
    };
    let gateway = ("default".to_string(), "test-gw".to_string());

    assert!(pass(vec![route.clone()]).route_status[0].accepted);
    // A planted verdict stands in for the check: the pass reports it.
    verdicts
        .0
        .lock()
        .unwrap()
        .get_mut(&gateway)
        .unwrap()
        .insert(
            "r-uid".to_string(),
            (1, Err(RouteError::unsupported("planted"))),
        );
    let ra = &pass(vec![route.clone()]).route_status[0];
    assert!(!ra.accepted);
    assert_eq!(ra.message, "Conversion failed: planted");

    route.metadata.generation = Some(2);
    assert!(pass(vec![route]).route_status[0].accepted, "checked again");
    pass(vec![]);
    assert!(verdicts.0.lock().unwrap()[&gateway].is_empty());
}

/// A route that fails its check still reports ResolvedRefs from its refs.
/// It said False with InvalidKind whatever they were: a bad regex is not a
/// ref problem, and a ref problem beside a bad filter kept its own reason.
#[test]
fn rejected_route_reports_resolved_refs_from_its_refs() {
    let bad_regex = route_with_rule(
        "bad-regex",
        serde_json::json!({"matches": [{"path": {"type": "RegularExpression", "value": "/(?=x)"}}],
                           "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let bad_filter_and_ref = route_with_rule(
        "bad-filter-and-ref",
        serde_json::json!({"filters": [
            {"type": "ExtensionRef", "extensionRef": {"group": "x.io", "kind": "Auth", "name": "a"}}
        ], "backendRefs": [{"name": "svc", "namespace": "db", "port": 80}]}),
    );
    let result = reconcile_http(vec![bad_regex, bad_filter_and_ref]);

    let ra = rejection(&result, "bad-regex");
    assert_eq!(ra.accepted_reason, "UnsupportedValue");
    assert!(ra.refs_resolved, "{}", ra.refs_message);
    assert_eq!(ra.refs_reason, "ResolvedRefs");

    let ra = rejection(&result, "bad-filter-and-ref");
    assert_eq!(ra.accepted_reason, "UnsupportedValue");
    assert!(!ra.refs_resolved);
    assert_eq!(ra.refs_reason, "RefNotPermitted", "{}", ra.refs_message);
}

/// GEP-1364: a route with valid and invalid rules is Accepted, and
/// PartiallyInvalid says which are not served. A rule whose filters fail
/// keeps its matches, so its requests get an error; dropped, they would go
/// by a broader rule, without the filter.
#[test]
fn a_bad_filter_fails_its_rule_alone() {
    let filter = serde_json::json!([{"type": "ExtensionRef",
        "extensionRef": {"group": "x.io", "kind": "Auth", "name": "a"}}]);
    let framing = serde_json::json!([{"type": "RequestHeaderModifier",
        "requestHeaderModifier": {"remove": ["Content-Length"]}}]);
    let on = |path: &str| serde_json::json!([{"path": {"type": "PathPrefix", "value": path}}]);
    let to = serde_json::json!([{"name": "svc", "port": 80}]);
    let rules = serde_json::json!([
        {"backendRefs": to},
        {"matches": on("/admin"), "filters": filter, "backendRefs": to,
         "timeouts": {"request": "1s"}},
        {"matches": on("/upload"), "filters": framing, "backendRefs": to},
    ]);
    let mut route = route_with_rule("mixed", rules[0].clone());
    route.spec.rules = serde_json::from_value(rules).unwrap();
    let result = reconcile_http(vec![route.clone()]);

    let ra = status_of(&result, "mixed");
    assert!(ra.accepted, "{}", ra.message);
    assert_eq!(ra.accepted_reason, "Accepted");
    let (reason, message) = ra.partially_invalid.as_ref().unwrap();
    assert_eq!(*reason, "UnsupportedValue");
    for part in [
        "Dropped Rule(s) 1, 2,",
        "rule 1: filter 0: unsupported filter type",
        "rule 2: filter 0: RequestHeaderModifier remove[0]",
    ] {
        assert!(message.contains(part), "{message}");
    }

    let served = &result.config.http_routes[0].rules;
    assert_eq!(served.len(), 3);
    assert_eq!(served[0].backend_refs.len(), 1);
    for (rule, path) in served[1..].iter().zip(["/admin", "/upload"]) {
        assert_eq!(rule.matches[0].path.as_ref().unwrap().value, path);
        assert!(rule.filters.is_empty() && rule.backend_refs.is_empty());
        assert!(rule.timeouts.is_none());
    }

    // A match that cannot be read tells no request: the whole route is out.
    let bad = serde_json::json!({"matches": [{"path": {"type": "RegularExpression", "value": "("}}],
                                 "backendRefs": [{"name": "svc", "port": 80}]});
    let rules = route.spec.rules.as_mut().unwrap();
    rules.push(serde_json::from_value(bad).unwrap());
    let result = reconcile_http(vec![route]);
    let ra = rejection(&result, "mixed");
    assert!(ra.message.contains("rule 3: match 0"), "{}", ra.message);
    assert!(ra.partially_invalid.is_none());
    assert!(result.config.http_routes.is_empty());
}

/// A port asking for h2c is served HTTP/1.1 by an HTTPRoute, and the status
/// says so; by a GRPCRoute it gets what it asks for.
#[test]
fn an_h2c_port_of_an_http_route_is_served_and_noted() {
    let mut services = empty_services();
    let spec = serde_json::json!({"clusterIP": "10.0.0.7", "ports": [
        {"name": "h2c", "port": 8080, "appProtocol": "kubernetes.io/h2c"},
        {"name": "web", "port": 80},
    ]});
    services.put("api", "default", serde_json::from_value(spec).unwrap());
    let mirror = serde_json::json!([{"type": "RequestMirror",
        "requestMirror": {"backendRef": {"name": "api", "port": 8080}}}]);
    let to = |port: u16| serde_json::json!([{"name": "api", "port": port}]);
    let routes = vec![
        route_with_rule("h2c", serde_json::json!({"backendRefs": to(8080)})),
        route_with_rule(
            "mirror",
            serde_json::json!({"filters": mirror, "backendRefs": to(80)}),
        ),
        route_with_rule("plain", serde_json::json!({"backendRefs": to(80)})),
    ];
    let mut snapshot = test_snapshot(routes, vec![], vec![], vec![], &default_ns_labels(), vec![]);
    let grpc = serde_json::json!({
        "metadata": {"name": "grpc", "namespace": "default"},
        "spec": {"parentRefs": [{"name": "test-gw"}], "rules": [{"backendRefs": to(8080)}]},
    });
    snapshot.grpc_routes = vec![Arc::new(serde_json::from_value(grpc).unwrap())];
    let result =
        reconcile_to_config(&test_gateway(), &snapshot, &HashMap::new(), &services).unwrap();

    for (name, noted) in [
        ("h2c", true),
        ("mirror", true),
        ("plain", false),
        ("grpc", false),
    ] {
        let ra = status_of(&result, name);
        assert!(ra.accepted && ra.refs_resolved, "{name}: {}", ra.message);
        assert_eq!(ra.refs_reason, "ResolvedRefs");
        let message = &ra.refs_message;
        assert!(message.starts_with("All references resolved"), "{message}");
        assert_eq!(
            message.ends_with("only: api.default:8080"),
            noted,
            "{message}"
        );
    }
    assert!(!result.config.http_routes[0].rules[0].backend_refs[0].invalid);
}

/// Gateway API v1.4.1 RouteReasonIncompatibleFilters: "incompatible filters
/// present on a route rule (for example if the URLRewrite and
/// RequestRedirect are both present on an HTTPRoute)".
#[test]
fn test_incompatible_filters_reason() {
    let redirect_and_rewrite = route_with_rule(
        "redirect-and-rewrite",
        serde_json::json!({"filters": [
            {"type": "RequestRedirect", "requestRedirect": {"scheme": "https"}},
            {"type": "URLRewrite", "urlRewrite": {"hostname": "x.example.com"}}
        ], "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let two_hosts = route_with_rule(
        "two-hosts",
        serde_json::json!({"filters": [
            {"type": "RequestHeaderModifier", "requestHeaderModifier": {"set": [{"name": "Host", "value": "a"}]}},
            {"type": "URLRewrite", "urlRewrite": {"hostname": "b.example.com"}}
        ], "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    // The data plane applies the first modifier and skips the second.
    let repeated = route_with_rule(
        "repeated",
        serde_json::json!({"filters": [
            {"type": "RequestHeaderModifier", "requestHeaderModifier": {"set": [{"name": "X-A", "value": "a"}]}},
            {"type": "RequestHeaderModifier", "requestHeaderModifier": {"set": [{"name": "X-B", "value": "b"}]}}
        ], "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let prefix_on_exact = route_with_rule(
        "prefix-on-exact",
        serde_json::json!({"matches": [{"path": {"type": "Exact", "value": "/a"}}],
            "filters": [{"type": "URLRewrite", "urlRewrite": {"path": {"type": "ReplacePrefixMatch", "replacePrefixMatch": "/b"}}}],
            "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let result = reconcile_http(vec![
        redirect_and_rewrite,
        two_hosts,
        repeated,
        prefix_on_exact,
    ]);
    for (name, message) in [
        (
            "redirect-and-rewrite",
            "rule 0: URLRewrite and RequestRedirect are mutually exclusive",
        ),
        (
            "two-hosts",
            "rule 0: URLRewrite hostname and RequestHeaderModifier set \"Host\"",
        ),
        (
            "repeated",
            "rule 0: filter 1: RequestHeaderModifier filter cannot be repeated",
        ),
        (
            "prefix-on-exact",
            "rule 0: match 0: ReplacePrefixMatch requires a PathPrefix path match, got Exact",
        ),
    ] {
        let ra = rejection(&result, name);
        assert_eq!(ra.accepted_reason, "IncompatibleFilters", "{name}");
        assert!(ra.message.contains(message), "{name}: {}", ra.message);
    }
    assert_answers_errors_only(&result, 4);
}

/// Gateway API v1.4.1 filter type: "Unknown values here must result in the
/// implementation setting the Accepted Condition for the Route to
/// `status: False`, with a Reason of `UnsupportedValue`." Backend-level
/// filters the data plane cannot apply say the same.
#[test]
fn test_unsupported_filters_reason() {
    let extension_ref = route_with_rule(
        "extension-ref",
        serde_json::json!({"filters": [
            {"type": "ExtensionRef", "extensionRef": {"group": "x.io", "kind": "Auth", "name": "a"}}
        ], "backendRefs": [{"name": "svc", "port": 80}]}),
    );
    let backend_redirect = route_with_rule(
        "backend-redirect",
        serde_json::json!({"backendRefs": [{"name": "svc", "port": 80, "filters": [
            {"type": "RequestRedirect", "requestRedirect": {"hostname": "example.org"}}
        ]}]}),
    );
    let backend_missing_config = route_with_rule(
        "backend-missing-config",
        serde_json::json!({"backendRefs": [{"name": "svc", "port": 80, "filters": [
            {"type": "RequestHeaderModifier"}
        ]}]}),
    );
    let result = reconcile_http(vec![
        extension_ref,
        backend_redirect,
        backend_missing_config,
    ]);
    for (name, message) in [
        (
            "extension-ref",
            "rule 0: filter 0: unsupported filter type ExtensionRef",
        ),
        (
            "backend-redirect",
            "rule 0: backendRef 0: filter 0: RequestRedirect is not supported on a backendRef",
        ),
        (
            "backend-missing-config",
            "rule 0: backendRef 0: filter 0: RequestHeaderModifier filter missing config",
        ),
    ] {
        let ra = rejection(&result, name);
        assert_eq!(ra.accepted_reason, "UnsupportedValue", "{name}");
        assert!(ra.message.contains(message), "{name}: {}", ra.message);
    }
    assert_answers_errors_only(&result, 3);
}

fn request_header_modifier(set: Vec<(&str, &str)>, remove: Vec<&str>) -> HttpRouteRulesFilters {
    HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::RequestHeaderModifier,
        request_header_modifier: Some(HttpRouteRulesFiltersRequestHeaderModifier {
            set: Some(
                set.into_iter()
                    .map(
                        |(name, value)| HttpRouteRulesFiltersRequestHeaderModifierSet {
                            name: name.to_string(),
                            value: value.to_string(),
                        },
                    )
                    .collect(),
            ),
            remove: Some(remove.into_iter().map(str::to_string).collect()),
            ..Default::default()
        }),
        ..Default::default()
    }
}

/// The proxy relays the body by the client's framing: with Content-Length
/// removed the backend reads the body as the next request on its connection.
#[test]
fn test_removing_content_length_rejects_route() {
    let result = reconcile_http(vec![route_with_filters(
        "strip-cl",
        vec![request_header_modifier(vec![], vec!["Content-Length"])],
        vec![],
    )]);
    assert_answers_errors_only(&result, 1);
    let ra = &result.route_status[0];
    assert!(!ra.accepted);
    assert_eq!(ra.accepted_reason, "UnsupportedValue");
    assert!(
        ra.message.contains(
            "rule 0: filter 0: RequestHeaderModifier remove[0]: \"Content-Length\": framing header is owned by the proxy"
        ),
        "{}",
        ra.message
    );
}

#[test]
fn test_set_host_converts_unless_url_rewrite_also_sets_it() {
    let set_host = || request_header_modifier(vec![("Host", "internal.example.com")], vec![]);
    let result = reconcile_http(vec![route_with_filters(
        "set-host",
        vec![set_host()],
        vec![],
    )]);
    assert!(result.route_status[0].accepted);
    assert!(matches!(
        &result.config.http_routes[0].rules[0].filters[..],
        [HttpRouteFilter::RequestHeaderModifier { config }]
            if config.set[0].name == "Host" && config.set[0].value == "internal.example.com"
    ));

    let rewrite_host = HttpRouteRulesFilters {
        r#type: HttpRouteRulesFiltersType::UrlRewrite,
        url_rewrite: Some(HttpRouteRulesFiltersUrlRewrite {
            hostname: Some("other.example.com".to_string()),
            path: None,
        }),
        ..Default::default()
    };
    let result = reconcile_http(vec![route_with_filters(
        "two-hosts",
        vec![set_host(), rewrite_host],
        vec![],
    )]);
    assert_answers_errors_only(&result, 1);
    let ra = &result.route_status[0];
    assert!(!ra.accepted);
    assert!(
        ra.message
            .contains("rule 0: URLRewrite hostname and RequestHeaderModifier set \"Host\""),
        "{}",
        ra.message
    );
}

// ---- Timeouts ----

#[test]
fn test_timeouts_conversion() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("timeout-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "test-gw".to_string(),
                ..Default::default()
            }]),
            hostnames: Some(vec!["api.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                timeouts: Some(HttpRouteRulesTimeouts {
                    request: Some("30s".to_string()),
                    backend_request: Some("10s".to_string()),
                }),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let timeouts = result.config.http_routes[0].rules[0]
        .timeouts
        .as_ref()
        .unwrap();
    assert_eq!(timeouts.request, Some(std::time::Duration::from_secs(30)));
    assert_eq!(
        timeouts.backend_request,
        Some(std::time::Duration::from_secs(10))
    );
}

// ---- Mixed route types ----

#[test]
fn test_mixed_route_types() {
    let gw = multi_listener_gateway();
    let ns_labels = default_ns_labels();

    let http_route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("http-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "multi-gw".to_string(),
                section_name: Some("http".to_string()),
                ..Default::default()
            }]),
            hostnames: Some(vec!["web.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "web-svc".to_string(),
                    port: Some(80),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let tcp_route = TcpRoute {
        metadata: ObjectMeta {
            name: Some("tcp-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TcpRouteSpec {
            parent_refs: Some(vec![TcpRouteParentRefs {
                name: "multi-gw".to_string(),
                section_name: Some("tcp".to_string()),
                ..Default::default()
            }]),
            rules: vec![TcpRouteRules {
                backend_refs: vec![TcpRouteRulesBackendRefs {
                    name: "db-svc".to_string(),
                    port: Some(5432),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(
            vec![http_route],
            vec![tcp_route],
            vec![],
            vec![],
            &ns_labels,
            vec![],
        ),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.config.http_routes.len(), 1);
    assert_eq!(result.config.tcp_routes.len(), 1);
    assert_eq!(
        result.config.http_routes[0].rules[0].backend_refs[0].name,
        "web-svc.default.svc"
    );
    assert_eq!(
        result.config.tcp_routes[0].rules[0].backend_refs[0].name,
        "db-svc.default.svc"
    );
    assert_eq!(result.route_status.len(), 2);
    assert!(result.route_status.iter().all(|r| r.accepted));
}

// ---- Integration: reconcile to route table (localhost backends to avoid DNS) ----

#[test]
fn test_reconcile_to_route_table_http() {
    let gw = Gateway {
        metadata: ObjectMeta {
            name: Some("rt-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![GatewayListeners {
                name: "http".to_string(),
                port: 8080,
                protocol: "HTTP".to_string(),
                hostname: Some("*.example.com".to_string()),
                tls: None,
                allowed_routes: None,
            }],
            ..Default::default()
        },
        status: None,
    };

    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("rt-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "rt-gw".to_string(),
                section_name: Some("http".to_string()),
                ..Default::default()
            }]),
            hostnames: Some(vec!["app.example.com".to_string()]),
            rules: Some(vec![
                HttpRouteRules {
                    matches: Some(vec![HttpRouteRulesMatches {
                        path: Some(HttpRouteRulesMatchesPath {
                            r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                            value: Some("/api".to_string()),
                        }),
                        ..Default::default()
                    }]),
                    backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                        name: "127.0.0.1".to_string(),
                        port: Some(3000),
                        ..Default::default()
                    }]),
                    ..Default::default()
                },
                HttpRouteRules {
                    matches: Some(vec![HttpRouteRulesMatches {
                        path: Some(HttpRouteRulesMatchesPath {
                            r#type: Some(HttpRouteRulesMatchesPathType::Exact),
                            value: Some("/health".to_string()),
                        }),
                        ..Default::default()
                    }]),
                    backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                        name: "127.0.0.1".to_string(),
                        port: Some(3001),
                        ..Default::default()
                    }]),
                    ..Default::default()
                },
            ]),
        },
        status: None,
    };

    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let mut config = result.config;
    fixup_backends_for_test(&mut config);
    let rt = config.to_route_table().unwrap();

    let rule = rt
        .find_http_route("app.example.com", "GET", "/health", &[], "", 8080)
        .unwrap();
    assert_eq!(rule.backends[0].socket_addr.port(), 3001);

    let rule = rt
        .find_http_route("app.example.com", "GET", "/api/users", &[], "", 8080)
        .unwrap();
    assert_eq!(rule.backends[0].socket_addr.port(), 3000);

    assert!(rt
        .find_http_route("other.com", "GET", "/api", &[], "", 8080)
        .is_none());
}

#[test]
fn test_reconcile_to_route_table_tcp() {
    let gw = Gateway {
        metadata: ObjectMeta {
            name: Some("tcp-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![GatewayListeners {
                name: "tcp".to_string(),
                port: 5432,
                protocol: "TCP".to_string(),
                hostname: None,
                tls: None,
                allowed_routes: None,
            }],
            ..Default::default()
        },
        status: None,
    };

    let tcp_route = TcpRoute {
        metadata: ObjectMeta {
            name: Some("db-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TcpRouteSpec {
            parent_refs: Some(vec![TcpRouteParentRefs {
                name: "tcp-gw".to_string(),
                section_name: Some("tcp".to_string()),
                ..Default::default()
            }]),
            rules: vec![TcpRouteRules {
                backend_refs: vec![TcpRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(5432),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };

    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![], vec![tcp_route], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let mut config = result.config;
    fixup_backends_for_test(&mut config);
    let rt = config.to_route_table().unwrap();

    let backends = rt.find_tcp_backends(5432).unwrap();
    assert_eq!(backends[0].socket_addr.port(), 5432);
}

#[test]
fn test_reconcile_to_route_table_with_filters() {
    let gw = Gateway {
        metadata: ObjectMeta {
            name: Some("filter-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![GatewayListeners {
                name: "http".to_string(),
                port: 8080,
                protocol: "HTTP".to_string(),
                hostname: None,
                tls: None,
                allowed_routes: None,
            }],
            ..Default::default()
        },
        status: None,
    };

    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("filter-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "filter-gw".to_string(),
                section_name: Some("http".to_string()),
                ..Default::default()
            }]),
            hostnames: Some(vec!["example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/".to_string()),
                    }),
                    ..Default::default()
                }]),
                filters: Some(vec![HttpRouteRulesFilters {
                    r#type: HttpRouteRulesFiltersType::RequestHeaderModifier,
                    request_header_modifier: Some(HttpRouteRulesFiltersRequestHeaderModifier {
                        add: Some(vec![HttpRouteRulesFiltersRequestHeaderModifierAdd {
                            name: "X-Gateway".to_string(),
                            value: "portail".to_string(),
                        }]),
                        set: None,
                        remove: None,
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![HttpRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(8001),
                    ..Default::default()
                }]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let mut config = result.config;
    fixup_backends_for_test(&mut config);
    let rt = config.to_route_table().unwrap();

    let rule = rt
        .find_http_route("example.com", "GET", "/anything", &[], "", 8080)
        .unwrap();
    assert_eq!(rule.filters.len(), 1);
    assert!(rule.has_filters);
}

#[test]
fn test_reconcile_to_route_table_weighted_backends() {
    let gw = Gateway {
        metadata: ObjectMeta {
            name: Some("wt-gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners: vec![GatewayListeners {
                name: "http".to_string(),
                port: 8080,
                protocol: "HTTP".to_string(),
                hostname: None,
                tls: None,
                allowed_routes: None,
            }],
            ..Default::default()
        },
        status: None,
    };

    let route = HttpRoute {
        metadata: ObjectMeta {
            name: Some("wt-route".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(vec![HttpRouteParentRefs {
                name: "wt-gw".to_string(),
                section_name: Some("http".to_string()),
                ..Default::default()
            }]),
            hostnames: Some(vec!["app.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/".to_string()),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(vec![
                    HttpRouteRulesBackendRefs {
                        name: "127.0.0.1".to_string(),
                        port: Some(8001),
                        weight: Some(3),
                        ..Default::default()
                    },
                    HttpRouteRulesBackendRefs {
                        name: "127.0.0.1".to_string(),
                        port: Some(8002),
                        weight: Some(1),
                        ..Default::default()
                    },
                ]),
                ..Default::default()
            }]),
        },
        status: None,
    };

    let ns_labels = default_ns_labels();
    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let mut config = result.config;
    fixup_backends_for_test(&mut config);
    let rt = config.to_route_table().unwrap();

    let rule = rt
        .find_http_route("app.com", "GET", "/", &[], "", 8080)
        .unwrap();
    assert_eq!(rule.backends.len(), 2);
    assert_eq!(rule.total_weight, 4);
    assert_eq!(rule.cumulative_weights, vec![3, 4]);
}

// ---- Route acceptance tracking ----

#[test]
fn test_route_acceptance_tracked() {
    let gw = test_gateway();
    let ns_labels = default_ns_labels();
    let route = test_http_route();

    let result = reconcile_to_config(
        &gw,
        &test_snapshot(vec![route], vec![], vec![], vec![], &ns_labels, vec![]),
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();

    assert_eq!(result.route_status.len(), 1);
    assert!(result.route_status[0].accepted);
    assert_eq!(result.route_status[0].kind, "HTTPRoute");
    assert_eq!(result.route_status[0].name, "test-route");
    assert_eq!(result.route_status[0].namespace, "default");
}

// ---- Attachment: the table serves a route exactly where status attaches it ----

use crate::routing::RouteTable;
use k8s_openapi::apimachinery::pkg::apis::meta::v1::Time;

fn created(secs: i64) -> Option<Time> {
    Some(Time(
        k8s_openapi::jiff::Timestamp::from_second(secs).unwrap(),
    ))
}

fn gw_listener(name: &str, port: i32, protocol: &str) -> GatewayListeners {
    GatewayListeners {
        name: name.to_string(),
        port,
        protocol: protocol.to_string(),
        hostname: None,
        tls: None,
        allowed_routes: None,
    }
}

/// `default/gw` with the given listeners.
fn attach_gateway(listeners: Vec<GatewayListeners>) -> Gateway {
    Gateway {
        metadata: ObjectMeta {
            name: Some("gw".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: GatewaySpec {
            gateway_class_name: "portail".to_string(),
            listeners,
            ..Default::default()
        },
        status: None,
    }
}

fn http_parent(ns: Option<&str>, section: Option<&str>) -> HttpRouteParentRefs {
    HttpRouteParentRefs {
        name: "gw".to_string(),
        namespace: ns.map(String::from),
        section_name: section.map(String::from),
        ..Default::default()
    }
}

/// app.example.com, PathPrefix "/", backends as (name, namespace, port, weight).
fn app_route(
    name: &str,
    ns: &str,
    parent_refs: Vec<HttpRouteParentRefs>,
    backends: &[(&str, Option<&str>, i32, i32)],
) -> HttpRoute {
    HttpRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some(ns.to_string()),
            ..Default::default()
        },
        spec: HttpRouteSpec {
            use_default_gateways: None,
            parent_refs: Some(parent_refs),
            hostnames: Some(vec!["app.example.com".to_string()]),
            rules: Some(vec![HttpRouteRules {
                matches: Some(vec![HttpRouteRulesMatches {
                    path: Some(HttpRouteRulesMatchesPath {
                        r#type: Some(HttpRouteRulesMatchesPathType::PathPrefix),
                        value: Some("/".to_string()),
                    }),
                    ..Default::default()
                }]),
                backend_refs: Some(
                    backends
                        .iter()
                        .map(|(svc, svc_ns, port, weight)| HttpRouteRulesBackendRefs {
                            name: svc.to_string(),
                            namespace: svc_ns.map(String::from),
                            port: Some(*port),
                            weight: Some(*weight),
                            ..Default::default()
                        })
                        .collect(),
                ),
                ..Default::default()
            }]),
        },
        status: None,
    }
}

/// The "127.0.0.1" Service exists in every namespace these tests use.
fn loopback_services() -> TestServices {
    let mut services = empty_services();
    for ns in ["other-ns", "db"] {
        services.insert_known("127.0.0.1", ns);
    }
    services
}

fn snapshot_of(http: Vec<HttpRoute>, tcp: Vec<TcpRoute>, udp: Vec<UdpRoute>) -> ClusterSnapshot {
    test_snapshot(http, tcp, vec![], udp, &default_ns_labels(), vec![])
}

/// Reconcile, then build the table the data plane would run.
fn reconcile_table(gw: &Gateway, snapshot: &ClusterSnapshot) -> (ReconcileResult, RouteTable) {
    let result = reconcile_to_config(gw, snapshot, &HashMap::new(), &loopback_services()).unwrap();
    let mut config = result.config.clone();
    fixup_backends_for_test(&mut config);
    let table = config.to_route_table().unwrap();
    (result, table)
}

fn from_all_namespaces() -> Option<GatewayListenersAllowedRoutes> {
    Some(GatewayListenersAllowedRoutes {
        namespaces: Some(GatewayListenersAllowedRoutesNamespaces {
            from: Some(GatewayListenersAllowedRoutesNamespacesFrom::All),
            selector: None,
        }),
        kinds: None,
    })
}

fn app_served_on(table: &RouteTable, port: u16) -> bool {
    table
        .find_http_route("app.example.com", "GET", "/", &[], "", port)
        .is_some()
}

fn status_of<'a>(result: &'a ReconcileResult, name: &str) -> &'a RouteAcceptance {
    result
        .route_status
        .iter()
        .find(|ra| ra.name == name)
        .unwrap()
}

/// k8s #1: status attached a route from another namespace only to the
/// listener admitting every namespace, yet the table re-derived attachment
/// from the raw parentRef and also served it on the Same-namespace listener.
#[test]
fn attachment_follows_allowed_routes_namespaces() {
    let mut all = gw_listener("all", 8080, "HTTP");
    all.allowed_routes = from_all_namespaces();
    let gw = attach_gateway(vec![gw_listener("same", 80, "HTTP"), all]);
    let route = app_route(
        "r",
        "other-ns",
        vec![http_parent(Some("default"), None)],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));

    assert!(status_of(&result, "r").accepted);
    assert_eq!(status_of(&result, "r").listener_names, vec!["all"]);
    let attached: Vec<_> = result.config.http_routes[0]
        .parent_refs
        .iter()
        .map(|pr| pr.section_name.as_deref())
        .collect();
    assert_eq!(attached, vec![Some("all")], "the config names the listener");
    assert!(app_served_on(&table, 8080));
    assert!(
        !app_served_on(&table, 80),
        "served on a listener that does not admit the route's namespace"
    );
}

/// k8s #1: allowedRoutes.kinds was bypassed the same way.
#[test]
fn attachment_follows_allowed_routes_kinds() {
    let mut grpc_only = gw_listener("grpc-only", 8080, "HTTP");
    grpc_only.allowed_routes = Some(GatewayListenersAllowedRoutes {
        namespaces: None,
        kinds: Some(vec![GatewayListenersAllowedRoutesKinds {
            group: None,
            kind: "GRPCRoute".to_string(),
        }]),
    });
    let gw = attach_gateway(vec![gw_listener("web", 80, "HTTP"), grpc_only]);
    let route = app_route(
        "r",
        "default",
        vec![http_parent(None, None)],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));

    assert_eq!(status_of(&result, "r").listener_names, vec!["web"]);
    assert!(app_served_on(&table, 80));
    assert!(
        !app_served_on(&table, 8080),
        "served on a listener whose allowedRoutes.kinds excludes HTTPRoute"
    );
}

/// k8s #1: a ref to other-ns/gw's listener "b" attached to default/gw's
/// listener "b": the table filtered parentRefs by Gateway name only.
#[test]
fn attachment_ignores_a_same_named_gateway_elsewhere() {
    let gw = attach_gateway(vec![
        gw_listener("a", 80, "HTTP"),
        gw_listener("b", 8080, "HTTP"),
    ]);
    let route = app_route(
        "r",
        "default",
        vec![
            http_parent(None, Some("a")),
            http_parent(Some("other-ns"), Some("b")),
        ],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));

    assert_eq!(
        result.route_status.len(),
        1,
        "only the ref to default/gw is ours"
    );
    assert!(app_served_on(&table, 80));
    assert!(
        !app_served_on(&table, 8080),
        "served through a ref to another namespace's Gateway"
    );
}

/// A listener the data plane cannot run (unsupported protocol) accepted the
/// route; no configured listener matched its ref, so it fell into the
/// any-port scope and was served on every port.
#[test]
fn route_on_an_unservable_listener_is_served_nowhere() {
    let gw = attach_gateway(vec![
        gw_listener("web", 80, "HTTP"),
        gw_listener("grpc", 9090, "GRPC"),
    ]);
    let route = app_route(
        "r",
        "default",
        vec![http_parent(None, Some("grpc"))],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));

    let status = status_of(&result, "r");
    assert!(!status.accepted);
    assert_eq!(status.accepted_reason, "NotAllowedByListeners");
    assert!(!app_served_on(&table, 80), "leaked onto every port");
}

fn tcp_parent(section: Option<&str>, port: Option<i32>) -> TcpRouteParentRefs {
    TcpRouteParentRefs {
        name: "gw".to_string(),
        section_name: section.map(String::from),
        port,
        ..Default::default()
    }
}

/// One rule per entry of `rules`, each a list of (backend name, port, weight).
fn tcp_route(
    name: &str,
    secs: i64,
    parent_refs: Vec<TcpRouteParentRefs>,
    rules: &[&[(&str, i32, i32)]],
) -> TcpRoute {
    TcpRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some("default".to_string()),
            creation_timestamp: created(secs),
            ..Default::default()
        },
        spec: TcpRouteSpec {
            parent_refs: Some(parent_refs),
            rules: rules
                .iter()
                .map(|backends| TcpRouteRules {
                    backend_refs: backends
                        .iter()
                        .map(|(svc, port, weight)| TcpRouteRulesBackendRefs {
                            name: svc.to_string(),
                            port: Some(*port),
                            weight: Some(*weight),
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        },
        status: None,
    }
}

fn tcp_backend_port(table: &RouteTable, port: u16) -> Option<u16> {
    table
        .find_tcp_backends(port)
        .map(|b| b[0].socket_addr.port())
}

/// k8s #2: an accepted TCPRoute whose parentRef names no sectionName (bare,
/// or port only) was programmed nowhere.
#[test]
fn tcp_route_attaches_without_section_name() {
    let gw = attach_gateway(vec![
        gw_listener("db", 5432, "TCP"),
        gw_listener("cache", 6379, "TCP"),
    ]);
    for (parent, served) in [
        (tcp_parent(None, None), [true, true]),
        (tcp_parent(None, Some(6379)), [false, true]),
    ] {
        let route = tcp_route("t", 100, vec![parent], &[&[("127.0.0.1", 7001, 1)]]);
        let (result, table) = reconcile_table(&gw, &snapshot_of(vec![], vec![route], vec![]));
        assert!(status_of(&result, "t").accepted);
        for (port, want) in [5432, 6379].into_iter().zip(served) {
            assert_eq!(
                tcp_backend_port(&table, port).is_some(),
                want,
                "port {}",
                port
            );
        }
    }
}

/// k8s #2: only the first parentRef of a TCPRoute was ever programmed.
#[test]
fn tcp_route_attaches_through_every_parent_ref() {
    let gw = attach_gateway(vec![
        gw_listener("db", 5432, "TCP"),
        gw_listener("cache", 6379, "TCP"),
    ]);
    let route = tcp_route(
        "t",
        100,
        vec![
            tcp_parent(Some("db"), None),
            tcp_parent(Some("cache"), None),
        ],
        &[&[("127.0.0.1", 7001, 1)]],
    );
    let (_, table) = reconcile_table(&gw, &snapshot_of(vec![], vec![route], vec![]));
    assert_eq!(tcp_backend_port(&table, 5432), Some(7001));
    assert_eq!(tcp_backend_port(&table, 6379), Some(7001));
}

/// config-routing #7: TCPRoutes on one listener overwrote each other in
/// input order. Listener.allowedRoutes precedence: the oldest Route, then
/// namespace/name, gets the traffic; the other is Accepted all the same
/// (Gateway API v1.7, TCPRouteMultipleRoutesAttachment).
#[test]
fn oldest_tcp_route_owns_its_listener() {
    let gw = attach_gateway(vec![gw_listener("db", 5432, "TCP")]);
    let older = tcp_route(
        "older",
        100,
        vec![tcp_parent(Some("db"), None)],
        &[&[("127.0.0.1", 7001, 1)]],
    );
    let newer = tcp_route(
        "newer",
        200,
        vec![tcp_parent(None, None)],
        &[&[("127.0.0.1", 7002, 1)]],
    );
    for routes in [
        vec![newer.clone(), older.clone()],
        vec![older.clone(), newer.clone()],
    ] {
        let (result, table) = reconcile_table(&gw, &snapshot_of(vec![], routes, vec![]));
        assert_eq!(tcp_backend_port(&table, 5432), Some(7001));
        assert!(status_of(&result, "older").accepted);
        let loser = status_of(&result, "newer");
        assert!(loser.accepted);
        assert_eq!(loser.accepted_reason, "Accepted");
        assert!(loser.message.contains("no traffic"), "{}", loser.message);
        // Attached by allowedRoutes and parentRef: attachedRoutes counts it.
        assert_eq!(loser.listener_names, vec!["db".to_string()]);
    }
}

/// Two TCP listeners on one port are not distinct. Gateway API v1.4.1
/// GatewaySpec.listeners: "ALL indistinct Listeners must not be accepted
/// for processing". Both were bound and given routes, and the older route
/// won their port.
#[test]
fn conflicted_listeners_serve_nothing() {
    let gw = attach_gateway(vec![
        gw_listener("a", 5432, "TCP"),
        gw_listener("b", 5432, "TCP"),
        gw_listener("c", 6379, "TCP"),
    ]);
    let older = tcp_route(
        "older",
        100,
        vec![tcp_parent(Some("a"), None)],
        &[&[("127.0.0.1", 7001, 1)]],
    );
    let newer = tcp_route(
        "newer",
        200,
        vec![tcp_parent(Some("b"), None)],
        &[&[("127.0.0.1", 7002, 1)]],
    );
    let distinct = tcp_route(
        "distinct",
        300,
        vec![tcp_parent(None, None)],
        &[&[("127.0.0.1", 7003, 1)]],
    );
    let (result, table) = reconcile_table(
        &gw,
        &snapshot_of(vec![], vec![newer, older, distinct], vec![]),
    );

    let listeners: Vec<&str> = result
        .config
        .gateway
        .listeners
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    assert_eq!(listeners, vec!["c"], "conflicted listeners bind nothing");
    assert_eq!(tcp_backend_port(&table, 5432), None);
    for name in ["older", "newer"] {
        let status = status_of(&result, name);
        assert!(!status.accepted, "{name}");
        assert_eq!(status.accepted_reason, "NoMatchingParent", "{name}");
        assert!(status.listener_names.is_empty(), "{name}: no attachment");
    }
    let distinct = status_of(&result, "distinct");
    assert!(distinct.accepted);
    assert_eq!(distinct.listener_names, vec!["c".to_string()]);
    assert_eq!(tcp_backend_port(&table, 6379), Some(7003));
}

/// HTTPS and TLS passthrough on one port are distinct by hostname: one
/// socket serves both, by SNI. Gateway API v1.4.1 GatewaySpec.listeners,
/// Compatible Listeners: an implementation that cannot mix them on a port
/// would not consider them compatible; this one can. Both were dropped as
/// ProtocolConflict, and nothing served the port.
#[test]
fn https_and_tls_passthrough_share_a_port() {
    let mut https = gw_listener("web", 443, "HTTPS");
    https.hostname = Some("app.example.com".to_string());
    https.tls = Some(GatewayListenersTls {
        mode: Some(GatewayListenersTlsMode::Terminate),
        certificate_refs: Some(vec![GatewayListenersTlsCertificateRefs {
            name: "cert".to_string(),
            ..Default::default()
        }]),
        ..Default::default()
    });
    let mut passthrough = gw_listener("db", 443, "TLS");
    passthrough.hostname = Some("secure.example.com".to_string());
    passthrough.tls = Some(GatewayListenersTls {
        mode: Some(GatewayListenersTlsMode::Passthrough),
        ..Default::default()
    });
    let gw = attach_gateway(vec![passthrough, https]);
    let app = app_route(
        "app",
        "default",
        vec![http_parent(None, Some("web"))],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let tls = TlsRoute {
        metadata: ObjectMeta {
            name: Some("secure".to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TlsRouteSpec {
            parent_refs: Some(vec![TlsRouteParentRefs {
                name: "gw".to_string(),
                section_name: Some("db".to_string()),
                ..Default::default()
            }]),
            hostnames: vec!["secure.example.com".to_string()],
            rules: vec![TlsRouteRules {
                backend_refs: vec![TlsRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(7001),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };
    let snapshot = test_snapshot(
        vec![app],
        vec![],
        vec![tls],
        vec![],
        &default_ns_labels(),
        vec![],
    );
    let (result, table) = reconcile_table(&gw, &snapshot);

    let listeners: Vec<&str> = result
        .config
        .gateway
        .listeners
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    assert_eq!(listeners, vec!["db", "web"]);
    for name in ["app", "secure"] {
        assert!(status_of(&result, name).accepted, "{name}");
    }
    assert!(app_served_on(&table, 443));
    let (selector, health) = (
        crate::routing::BackendSelector::new(),
        crate::proxy::health::HealthRegistry::new(),
    );
    let backend = table
        .resolve_tls_passthrough(
            Some("secure.example.com"),
            443,
            Some("secure.example.com"),
            &selector,
            &health,
        )
        .unwrap();
    assert_eq!(backend.socket_addr.port(), 7001);
    assert!(table
        .resolve_tls_passthrough(
            Some("app.example.com"),
            443,
            Some("secure.example.com"),
            &selector,
            &health
        )
        .is_err());
}

/// `default/name`, on listener `section` of `default/gw`, for `hostname`,
/// to 127.0.0.1:`port`.
fn tls_route_on(name: &str, section: &str, hostname: &str, port: i32) -> TlsRoute {
    TlsRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some("default".to_string()),
            ..Default::default()
        },
        spec: TlsRouteSpec {
            parent_refs: Some(vec![TlsRouteParentRefs {
                name: "gw".to_string(),
                section_name: Some(section.to_string()),
                ..Default::default()
            }]),
            hostnames: vec![hostname.to_string()],
            rules: vec![TlsRouteRules {
                backend_refs: vec![TlsRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(port),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    }
}

/// TLSRoute is served as passthrough only. A TLS Terminate listener was
/// converted and bound, and its TLSRoutes forwarded raw TLS, never
/// terminated; it also shared its port with HTTPS as one family. It is
/// not served now: nothing attaches to it, and its HTTPS sibling stays.
#[test]
fn a_tls_terminate_listener_is_not_served() {
    let mut https = gw_listener("web", 443, "HTTPS");
    https.hostname = Some("app.example.com".to_string());
    https.tls = Some(GatewayListenersTls {
        mode: Some(GatewayListenersTlsMode::Terminate),
        certificate_refs: Some(vec![GatewayListenersTlsCertificateRefs {
            name: "cert".to_string(),
            ..Default::default()
        }]),
        ..Default::default()
    });
    let mut terminate = https.clone();
    terminate.name = "db".to_string();
    terminate.protocol = "TLS".to_string();
    terminate.hostname = Some("secure.example.com".to_string());
    let gw = attach_gateway(vec![terminate, https]);
    let app = app_route(
        "app",
        "default",
        vec![http_parent(None, Some("web"))],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let tls = tls_route_on("secure", "db", "secure.example.com", 7001);
    let snapshot = test_snapshot(
        vec![app],
        vec![],
        vec![tls],
        vec![],
        &default_ns_labels(),
        vec![],
    );
    let (result, table) = reconcile_table(&gw, &snapshot);

    let listeners: Vec<&str> = result
        .config
        .gateway
        .listeners
        .iter()
        .map(|l| l.name.as_str())
        .collect();
    assert_eq!(listeners, vec!["web"]);
    assert!(status_of(&result, "app").accepted);
    let secure = status_of(&result, "secure");
    assert!(!secure.accepted);
    assert_eq!(secure.accepted_reason, "NotAllowedByListeners");
    assert!(app_served_on(&table, 443));
    assert!(result.config.tls_routes.is_empty());
}

/// config-routing #7: every rule overwrote the previous one on the same
/// port. TCPRoute rules have no match to choose between, so the first rule
/// takes the listener, as ties go to the first rule (HTTPRouteRule.matches).
#[test]
fn tcp_route_first_rule_owns_the_listener() {
    let gw = attach_gateway(vec![gw_listener("db", 5432, "TCP")]);
    let route = tcp_route(
        "t",
        100,
        vec![tcp_parent(Some("db"), None)],
        &[&[("127.0.0.1", 7001, 1)], &[("127.0.0.1", 7002, 1)]],
    );
    let (_, table) = reconcile_table(&gw, &snapshot_of(vec![], vec![route], vec![]));
    assert_eq!(tcp_backend_port(&table, 5432), Some(7001));
}

/// k8s #2 for UDPRoute: a bare parentRef is programmed, and the oldest
/// route owns the listener.
#[test]
fn udp_route_attaches_like_tcp() {
    let gw = attach_gateway(vec![gw_listener("dns", 5353, "UDP")]);
    let udp = |name: &str, secs: i64, port: i32| UdpRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some("default".to_string()),
            creation_timestamp: created(secs),
            ..Default::default()
        },
        spec: UdpRouteSpec {
            parent_refs: Some(vec![UdpRouteParentRefs {
                name: "gw".to_string(),
                ..Default::default()
            }]),
            rules: vec![UdpRouteRules {
                backend_refs: vec![UdpRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(port),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };
    let (result, table) = reconcile_table(
        &gw,
        &snapshot_of(
            vec![],
            vec![],
            vec![udp("newer", 200, 7002), udp("older", 100, 7001)],
        ),
    );
    assert_eq!(
        table.find_udp_backends(5353).unwrap()[0].socket_addr.port(),
        7001
    );
    assert!(status_of(&result, "older").accepted);
    let newer = status_of(&result, "newer");
    assert!(newer.accepted);
    assert_eq!(newer.listener_names.len(), 1, "attachedRoutes counts it");
}

/// DNS over TCP and UDP on one port: both listeners are served, each with
/// its own kind of route. They were ProtocolConflict, and neither bound.
#[test]
fn tcp_and_udp_listeners_on_one_port_both_serve() {
    let gw = attach_gateway(vec![
        gw_listener("dns-tcp", 53, "TCP"),
        gw_listener("dns-udp", 53, "UDP"),
    ]);
    let tcp = tcp_route(
        "t",
        100,
        vec![tcp_parent(None, None)],
        &[&[("127.0.0.1", 7001, 1)]],
    );
    let udp = UdpRoute {
        metadata: ObjectMeta {
            name: Some("u".to_string()),
            namespace: Some("default".to_string()),
            creation_timestamp: created(100),
            ..Default::default()
        },
        spec: UdpRouteSpec {
            parent_refs: Some(vec![UdpRouteParentRefs {
                name: "gw".to_string(),
                port: Some(53),
                ..Default::default()
            }]),
            rules: vec![UdpRouteRules {
                backend_refs: vec![UdpRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(7002),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![], vec![tcp], vec![udp]));

    let listeners: Vec<(&str, Protocol)> = result
        .config
        .gateway
        .listeners
        .iter()
        .map(|l| (l.name.as_str(), l.protocol.clone()))
        .collect();
    assert_eq!(
        listeners,
        vec![("dns-tcp", Protocol::TCP), ("dns-udp", Protocol::UDP)]
    );
    for (name, listener) in [("t", "dns-tcp"), ("u", "dns-udp")] {
        let status = status_of(&result, name);
        assert!(status.accepted, "{name}");
        assert_eq!(status.listener_names, vec![listener.to_string()], "{name}");
    }
    assert_eq!(tcp_backend_port(&table, 53), Some(7001));
    assert_eq!(
        table.find_udp_backends(53).unwrap()[0].socket_addr.port(),
        7002
    );
}

/// TLSRoutes claiming the same SNI on one listener overwrote each other in
/// input order; the oldest wins, as for any tie.
#[test]
fn oldest_tls_route_owns_its_hostname() {
    let mut passthrough = gw_listener("tls", 6443, "TLS");
    passthrough.tls = Some(GatewayListenersTls {
        mode: Some(GatewayListenersTlsMode::Passthrough),
        ..Default::default()
    });
    let gw = attach_gateway(vec![passthrough]);
    let tls = |name: &str, secs: i64, port: i32| TlsRoute {
        metadata: ObjectMeta {
            name: Some(name.to_string()),
            namespace: Some("default".to_string()),
            creation_timestamp: created(secs),
            ..Default::default()
        },
        spec: TlsRouteSpec {
            parent_refs: Some(vec![TlsRouteParentRefs {
                name: "gw".to_string(),
                ..Default::default()
            }]),
            hostnames: vec!["secure.example.com".to_string()],
            rules: vec![TlsRouteRules {
                backend_refs: vec![TlsRouteRulesBackendRefs {
                    name: "127.0.0.1".to_string(),
                    port: Some(port),
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        },
        status: None,
    };
    let (selector, health) = (
        crate::routing::BackendSelector::new(),
        crate::proxy::health::HealthRegistry::new(),
    );
    for routes in [
        vec![tls("newer", 200, 7002), tls("older", 100, 7001)],
        vec![tls("older", 100, 7001), tls("newer", 200, 7002)],
    ] {
        let snapshot = test_snapshot(vec![], vec![], routes, vec![], &default_ns_labels(), vec![]);
        let (_, table) = reconcile_table(&gw, &snapshot);
        let backend = table
            .resolve_tls_passthrough(Some("secure.example.com"), 6443, None, &selector, &health)
            .unwrap();
        assert_eq!(backend.socket_addr.port(), 7001);
    }
}

/// k8s #7: an invalid backendRef was removed, so its weight went to the
/// valid ones. HTTPRouteRule.backendRefs: the share of requests that would
/// have gone to an invalid backend gets a 500.
#[test]
fn invalid_backend_share_answers_500() {
    use crate::proxy::request_processor::{analyze_request, RoutingResult};
    let gw = attach_gateway(vec![gw_listener("web", 80, "HTTP")]);
    let route = app_route(
        "r",
        "default",
        vec![http_parent(None, None)],
        &[
            ("127.0.0.1", None, 8001, 2),
            // BackendNotFound
            ("ghost-svc", None, 8002, 1),
            // RefNotPermitted: no ReferenceGrant in db
            ("127.0.0.1", Some("db"), 8003, 1),
        ],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));
    assert!(!status_of(&result, "r").refs_resolved);

    let (selector, health) = (
        crate::routing::BackendSelector::new(),
        crate::proxy::health::HealthRegistry::new(),
    );
    let request = b"GET / HTTP/1.1\r\nHost: app.example.com\r\n\r\n";
    let (mut forwarded, mut failed) = (0, 0);
    for _ in 0..400 {
        match analyze_request(
            &table,
            &selector,
            request,
            80,
            &health,
            false,
            &mut Vec::new(),
        )
        .unwrap()
        {
            RoutingResult::HttpForward { backend, .. } => {
                assert_eq!(backend.socket_addr.port(), 8001);
                forwarded += 1;
            }
            RoutingResult::LocalReply(reply) => {
                assert_eq!(reply.status, 500);
                failed += 1;
            }
            _ => panic!("unexpected routing result"),
        }
    }
    assert_eq!((forwarded, failed), (200, 200));
}

/// k8s #7 for TCPRoute: connections for an invalid backend's share are
/// rejected (TCPRouteRule.backendRefs), not sent to the valid backend.
#[test]
fn invalid_tcp_backend_share_is_rejected() {
    use crate::proxy::request_processor::{analyze_tcp_request, RoutingResult};
    let gw = attach_gateway(vec![gw_listener("db", 5432, "TCP")]);
    let route = tcp_route(
        "t",
        100,
        vec![tcp_parent(Some("db"), None)],
        &[&[("127.0.0.1", 7001, 1), ("ghost-svc", 7002, 1)]],
    );
    let (_, table) = reconcile_table(&gw, &snapshot_of(vec![], vec![route], vec![]));

    let (selector, health) = (
        crate::routing::BackendSelector::new(),
        crate::proxy::health::HealthRegistry::new(),
    );
    let (mut forwarded, mut rejected) = (0, 0);
    for _ in 0..400 {
        match analyze_tcp_request(&table, &selector, 5432, &health).unwrap() {
            RoutingResult::TcpForward { backend_addr, .. } => {
                assert_eq!(backend_addr.port(), 7001);
                forwarded += 1;
            }
            RoutingResult::CloseConnection => rejected += 1,
            _ => panic!("unexpected routing result"),
        }
    }
    assert_eq!((forwarded, rejected), (200, 200));
}

/// An unset parentRef namespace is the route's own: a route in other-ns
/// naming "gw" targets other-ns/gw, never default/gw, even where default/gw
/// admits every namespace.
#[test]
fn parent_ref_without_namespace_targets_the_routes_namespace() {
    let mut all = gw_listener("all", 8080, "HTTP");
    all.allowed_routes = from_all_namespaces();
    let gw = attach_gateway(vec![all]);
    let route = app_route(
        "r",
        "other-ns",
        vec![http_parent(None, None)],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let (result, table) = reconcile_table(&gw, &snapshot_of(vec![route], vec![], vec![]));

    assert!(
        result.route_status.is_empty(),
        "no status on a Gateway the route does not target"
    );
    assert!(!app_served_on(&table, 8080));
}

/// config-routing #5: equally specific routes tie-broke by reflector order.
/// Listener.allowedRoutes: the oldest Route wins, then namespace/name.
#[test]
fn equally_specific_http_routes_oldest_wins() {
    let gw = attach_gateway(vec![gw_listener("web", 80, "HTTP")]);
    let route = |name: &str, secs: i64, port: i32| {
        let mut r = app_route(
            name,
            "default",
            vec![http_parent(None, None)],
            &[("127.0.0.1", None, port, 1)],
        );
        r.metadata.creation_timestamp = created(secs);
        r
    };
    let winner = |routes: Vec<HttpRoute>| {
        let (_, table) = reconcile_table(&gw, &snapshot_of(routes, vec![], vec![]));
        table
            .find_http_route("app.example.com", "GET", "/", &[], "", 80)
            .unwrap()
            .backends[0]
            .socket_addr
            .port()
    };

    let (older, newer) = (route("older", 100, 8001), route("newer", 200, 8002));
    assert_eq!(winner(vec![newer.clone(), older.clone()]), 8001);
    assert_eq!(winner(vec![older, newer]), 8001);

    // Same age: namespace/name decides.
    let (a, b) = (route("a", 100, 8003), route("b", 100, 8004));
    assert_eq!(winner(vec![b.clone(), a.clone()]), 8003);
    assert_eq!(winner(vec![a, b]), 8003);
}

/// Same age: the route first by "{namespace}/{name}" wins (HTTPRouteRule
/// matches). The (namespace, name) pair put a/z before a-b/c; the string
/// puts "a-b/c" first, as '-' sorts before '/'.
#[test]
fn same_age_routes_tie_break_on_the_namespace_slash_name_string() {
    let mut web = gw_listener("web", 80, "HTTP");
    web.allowed_routes = from_all_namespaces();
    let gw = attach_gateway(vec![web]);
    let route = |ns: &str, name: &str, port: i32| {
        let mut r = app_route(
            name,
            ns,
            vec![http_parent(Some("default"), None)],
            &[("127.0.0.1", None, port, 1)],
        );
        r.metadata.creation_timestamp = created(100);
        r
    };
    let mut services = loopback_services();
    for ns in ["a", "a-b"] {
        services.insert_known("127.0.0.1", ns);
    }
    let winner = |routes: Vec<HttpRoute>| {
        let snapshot = snapshot_of(routes, vec![], vec![]);
        let mut config = reconcile_to_config(&gw, &snapshot, &HashMap::new(), &services)
            .unwrap()
            .config;
        fixup_backends_for_test(&mut config);
        config
            .to_route_table()
            .unwrap()
            .find_http_route("app.example.com", "GET", "/", &[], "", 80)
            .unwrap()
            .backends[0]
            .socket_addr
            .port()
    };
    let (a_z, a_b_c) = (route("a", "z", 8001), route("a-b", "c", 8002));
    assert_eq!(winner(vec![a_z.clone(), a_b_c.clone()]), 8002);
    assert_eq!(winner(vec![a_b_c, a_z]), 8002);
}

/// `multi-gw`, on the Network `transit` when `on_network`: an edge in
/// front of other Gateways.
fn edge_gateway(on_network: bool) -> Gateway {
    let mut gw = multi_listener_gateway();
    if on_network {
        gw.spec.addresses = serde_json::from_value(serde_json::json!(
            [{"type": "portail.epheo.eu/Network", "value": "transit"}]
        ))
        .unwrap();
    }
    gw
}

/// A network the edge's parameters attach to dial out on shares it as a
/// Network address would: its Gateway backends resolve.
#[test]
fn a_gateway_dialing_out_on_a_network_reaches_gateway_backends() {
    let route: HttpRoute = edge_route(
        "HTTPRoute",
        "edge",
        serde_json::json!({"backendRefs": [gateway_ref("publish", Some("p-publish"), 80)]}),
    );
    let snapshot = with_gateways(test_snapshot(
        vec![route],
        vec![],
        vec![],
        vec![],
        &default_ns_labels(),
        vec![gateway_grant()],
    ));
    let resolve = |dials_out| {
        super::reconcile_to_config(
            &edge_gateway(false),
            &snapshot,
            &HashMap::new(),
            &empty_services().store(),
            &RouteVerdicts::default(),
            ExternalNameBackends::Refused,
            dials_out,
        )
        .unwrap()
    };
    let off = resolve(false);
    assert!(!off.route_status[0].refs_resolved);
    let on = resolve(true);
    assert!(
        on.route_status[0].refs_resolved,
        "{}",
        on.route_status[0].refs_message
    );
    assert!(!on.config.http_routes[0].rules[0].backend_refs[0].invalid);
}

fn gateway_ref(name: &str, namespace: Option<&str>, port: u16) -> serde_json::Value {
    let mut r = serde_json::json!({
        "group": "gateway.networking.k8s.io", "kind": "Gateway", "name": name, "port": port
    });
    if let Some(ns) = namespace {
        r["namespace"] = serde_json::json!(ns);
    }
    r
}

fn edge_route<K: serde::de::DeserializeOwned>(
    kind: &str,
    name: &str,
    rule: serde_json::Value,
) -> K {
    serde_json::from_value(serde_json::json!({
        "apiVersion": "gateway.networking.k8s.io/v1",
        "kind": kind,
        "metadata": {"name": name, "namespace": "default"},
        "spec": {"parentRefs": [{"name": "multi-gw"}], "rules": [rule]}
    }))
    .unwrap()
}

/// HTTPRoutes in `default` may name Gateways in `p-publish`.
fn gateway_grant() -> ReferenceGrant {
    serde_json::from_value(serde_json::json!({
        "apiVersion": "gateway.networking.k8s.io/v1beta1",
        "kind": "ReferenceGrant",
        "metadata": {"name": "edge", "namespace": "p-publish"},
        "spec": {
            "from": [{"group": "gateway.networking.k8s.io", "kind": "HTTPRoute", "namespace": "default"},
                     {"group": "gateway.networking.k8s.io", "kind": "TCPRoute", "namespace": "default"}],
            "to": [{"group": "gateway.networking.k8s.io", "kind": "Gateway"}]
        }
    }))
    .unwrap()
}

fn with_gateways(mut snapshot: ClusterSnapshot) -> ClusterSnapshot {
    snapshot.gateways = [
        (
            ("p-publish".to_string(), "publish".to_string()),
            vec![80, 443],
        ),
        (("default".to_string(), "multi-gw".to_string()), vec![8080]),
    ]
    .into();
    snapshot
}

/// A backendRef of kind Gateway names another of this controller's
/// Gateways, on a listener it has, past a ReferenceGrant, from a Gateway
/// on a Network: anything else is ResolvedRefs=False and its share fails.
#[test]
fn a_gateway_backend_resolves_only_when_it_may() {
    let cases: [(&str, bool, serde_json::Value, bool, Option<(&str, &str)>); 6] = [
        (
            "granted",
            true,
            gateway_ref("publish", Some("p-publish"), 80),
            true,
            None,
        ),
        (
            "ungranted",
            true,
            gateway_ref("publish", Some("p-publish"), 80),
            false,
            Some(("RefNotPermitted", "not allowed by ReferenceGrant")),
        ),
        (
            "missing",
            true,
            gateway_ref("absent", None, 80),
            false,
            Some(("BackendNotFound", "default/absent not found")),
        ),
        (
            "itself",
            true,
            gateway_ref("multi-gw", None, 8080),
            false,
            Some(("BackendNotFound", "its own backend")),
        ),
        (
            "unlistened port",
            true,
            gateway_ref("publish", Some("p-publish"), 8443),
            true,
            Some(("BackendNotFound", "no listener on port 8443")),
        ),
        (
            "off any network",
            false,
            gateway_ref("publish", Some("p-publish"), 80),
            true,
            Some(("BackendNotFound", "portail.epheo.eu/Network")),
        ),
    ];
    for (case, on_network, backend, granted, want) in cases {
        let route: HttpRoute = edge_route(
            "HTTPRoute",
            "edge",
            serde_json::json!({"backendRefs": [backend]}),
        );
        let grants = if granted {
            vec![gateway_grant()]
        } else {
            vec![]
        };
        let snapshot = with_gateways(test_snapshot(
            vec![route],
            vec![],
            vec![],
            vec![],
            &default_ns_labels(),
            grants,
        ));
        let result = reconcile_to_config(
            &edge_gateway(on_network),
            &snapshot,
            &HashMap::new(),
            &empty_services(),
        )
        .unwrap();
        let ra = &result.route_status[0];
        let backend = &result.config.http_routes[0].rules[0].backend_refs[0];
        // Past the grant and not itself: the target's own events wake it.
        let watched = !matches!(case, "ungranted" | "itself");
        assert_eq!(!result.gateway_targets.is_empty(), watched, "{case}");
        match want {
            None => {
                assert!(ra.refs_resolved, "{case}: {}", ra.refs_message);
                assert!(!backend.invalid, "{case}");
                assert_eq!(backend.name, "publish.p-publish.gateway", "{case}");
                assert!(backend.is_gateway(), "{case}");
            }
            Some((reason, message)) => {
                assert!(!ra.refs_resolved, "{case}");
                assert_eq!(ra.refs_reason, reason, "{case}: {}", ra.refs_message);
                assert!(
                    ra.refs_message.contains(message),
                    "{case}: {}",
                    ra.refs_message
                );
                assert!(backend.invalid, "{case}");
            }
        }
    }
}

/// TCPRoutes and TLSRoutes may name a Gateway; a UDPRoute or a request
/// mirror may not: neither has a PROXY header to carry the client.
#[test]
fn only_tcp_borne_forward_refs_name_a_gateway() {
    let backend =
        || serde_json::json!({"backendRefs": [gateway_ref("publish", Some("p-publish"), 443)]});
    let tcp: TcpRoute = edge_route("TCPRoute", "tcp", backend());
    let udp: UdpRoute = edge_route("UDPRoute", "udp", backend());
    let mirror: HttpRoute = edge_route(
        "HTTPRoute",
        "mirror",
        serde_json::json!({
            "filters": [{"type": "RequestMirror",
                         "requestMirror": {"backendRef": gateway_ref("publish", Some("p-publish"), 80)}}],
            "backendRefs": [gateway_ref("publish", Some("p-publish"), 80)]
        }),
    );
    let snapshot = with_gateways(test_snapshot(
        vec![mirror],
        vec![tcp],
        vec![],
        vec![udp],
        &default_ns_labels(),
        vec![gateway_grant()],
    ));
    let result = reconcile_to_config(
        &edge_gateway(true),
        &snapshot,
        &HashMap::new(),
        &empty_services(),
    )
    .unwrap();
    let status = |name: &str| {
        result
            .route_status
            .iter()
            .find(|ra| ra.name == name)
            .unwrap()
    };

    assert!(
        status("tcp").refs_resolved,
        "{}",
        status("tcp").refs_message
    );
    assert!(!result.config.tcp_routes[0].rules[0].backend_refs[0].invalid);

    assert_eq!(status("udp").refs_reason, "InvalidKind");
    assert!(status("udp")
        .refs_message
        .contains("A UDPRoute cannot name a Gateway"));
    assert!(result.config.udp_routes[0].rules[0].backend_refs[0].invalid);

    assert_eq!(status("mirror").refs_reason, "InvalidKind");
    assert!(status("mirror")
        .refs_message
        .contains("A request mirror cannot name a Gateway"));
    let rule = &result.config.http_routes[0].rules[0];
    assert!(rule.filters.is_empty(), "the mirror is left out");
    assert!(!rule.backend_refs[0].invalid, "the forward ref stands");
}

/// A Gateway backend's name the converter did not write names nothing:
/// BackendNotFound, never a resolved ref, and nothing watched.
#[test]
fn an_unreadable_gateway_backend_name_is_not_found() {
    let gateways = HashMap::new();
    let (namespaces, grants) = (reads::namespaces(&HashMap::new()), reads::grants([]));
    let services = TestServices::default().store();
    let cx = RouteCollectCtx {
        gateway_name: "multi-gw",
        gateway_ns: "default",
        parents: crate::kubernetes::parent_ref::Parents {
            gateway_name: "multi-gw",
            gateway_ns: "default",
            sets: &[],
        },
        on_network: true,
        gateways: &gateways,
        watched: Default::default(),
        listeners: &[],
        namespaces: &namespaces,
        reference_grants: &grants,
        services: &services,
        refuse_external_names: true,
    };
    let (reason, message) = check_gateway(&cx, "HTTPRoute", "default", "nodots", 80).unwrap();
    assert_eq!(reason, "BackendNotFound");
    assert!(message.contains("names no Gateway"), "{message}");
    assert!(cx.watched.into_inner().is_empty());
}

/// A backend name that is an IP address would reach the data plane
/// unchecked: the reconciler refuses one, however it arrived.
#[test]
fn a_literal_backend_name_is_invalid() {
    for name in ["127.0.0.1", "::1", "10.250.0.7"] {
        let (reason, why) = literal_backend_name(name).expect(name);
        assert_eq!(reason, "InvalidKind");
        assert!(why.contains(name), "{why}");
    }
    assert_eq!(literal_backend_name("web.p.svc"), None);
    assert_eq!(literal_backend_name("127.0.0.1.default.svc"), None);
    assert_eq!(literal_backend_name("edge.p.gateway"), None);
}

/// Only the names this Gateway routes to are marked as a ClusterIP's:
/// the cluster's every Service would grow each snapshot.
#[test]
fn only_routed_cluster_ip_names_are_marked() {
    let mut all = gw_listener("all", 8080, "HTTP");
    all.allowed_routes = from_all_namespaces();
    let gw = attach_gateway(vec![all]);
    let route = app_route(
        "r",
        "other-ns",
        vec![http_parent(Some("default"), None)],
        &[("127.0.0.1", None, 8001, 1)],
    );
    let mut services = loopback_services();
    services.insert_cluster_ip("127.0.0.1", "other-ns");
    services.insert_cluster_ip("unused", "x");
    let result = reconcile_to_config(
        &gw,
        &snapshot_of(vec![route], vec![], vec![]),
        &HashMap::new(),
        &services,
    )
    .unwrap();
    assert_eq!(
        result
            .config
            .cluster_ip_backends
            .into_iter()
            .collect::<Vec<_>>(),
        ["127.0.0.1.other-ns.svc"]
    );
}

/// ListenerSetProtocolConflict's layout: a set's listener losing to the
/// Gateway's is out before its siblings are compared, and a later set's
/// loses to an earlier set's; within one object both lose.
#[test]
fn a_listener_loses_to_an_earlier_object_before_its_siblings() {
    let l = |name: &str, protocol: &str, hostname: Option<&str>| -> GatewayListeners {
        serde_json::from_value(serde_json::json!({
            "name": name, "port": 80, "protocol": protocol, "hostname": hostname,
        }))
        .unwrap()
    };
    let listeners = [
        l("gw", "HTTP", Some("gw.example")),
        l("ls/ns/a/web", "HTTP", Some("a.example")),
        l("ls/ns/a/tcp", "TCP", None),
        l("ls/ns/a/other", "HTTP", Some("other.example")),
        l("ls/ns/b/other", "HTTP", Some("other.example")),
        l("ls/ns/c/x", "HTTP", Some("same.example")),
        l("ls/ns/c/y", "HTTP", Some("same.example")),
    ];
    let mut got: Vec<(&str, &str)> = listener_conflicts(&listeners).into_iter().collect();
    got.sort();
    assert_eq!(
        got,
        [
            ("ls/ns/a/tcp", "ProtocolConflict"),
            ("ls/ns/b/other", "HostnameConflict"),
            ("ls/ns/c/x", "HostnameConflict"),
            ("ls/ns/c/y", "HostnameConflict"),
        ]
    );
}

/// Errors quote the route's values: a status over the message's limit is
/// refused whole, and the route would keep an old one.
#[test]
fn a_dropped_rules_message_fits_a_condition() {
    let quoted = "\u{a0}".repeat(MAX_CONDITION_MESSAGE);
    let failed = vec![(3, RouteError::unsupported(quoted))];
    let message = dropped_rules(&failed);
    assert!(
        message.starts_with("Dropped Rule(s) 3,"),
        "{}",
        &message[..40]
    );
    assert_eq!(message.chars().count(), MAX_CONDITION_MESSAGE);
}
