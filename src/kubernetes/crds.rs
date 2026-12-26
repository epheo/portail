//! Portail's own CRDs: RateLimitPolicy (GEP-713 direct policy attachment)
//! and GatewayParameters (the parametersRef target of a GatewayClass or a
//! Gateway's infrastructure).
//!
//! Gateway API defines no rate-limit filter, so the limit rides portail's
//! API group as a policy attached to a Gateway (optionally narrowed to one
//! listener via `sectionName`). The Rust types here are the single source
//! of truth: the checked-in CRD manifests under deploy/crds/ are generated
//! from them by `portail --print-crd` and a test asserts they never drift.

use k8s_openapi::api::core::v1::ResourceRequirements;
use k8s_openapi::apiextensions_apiserver::pkg::apis::apiextensions::v1::{
    JSONSchemaProps, JSONSchemaPropsOrArray, JSONSchemaPropsOrBool,
};
use kube::CustomResource;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Per-client-IP token-bucket rate limit for one Gateway or one listener.
///
/// Clients are keyed by source address (IPv4) or /64 prefix (IPv6). The
/// bucket holds `burst` requests and refills at `requestsPerSecond`; a
/// request finding the bucket empty is answered 429 without touching any
/// backend. Policy edits keep existing per-client state: a throttled
/// crawler stays throttled across a rate change.
#[derive(CustomResource, Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "portail.epheo.eu",
    version = "v1alpha1",
    kind = "RateLimitPolicy",
    namespaced,
    status = "RateLimitPolicyStatus",
    shortname = "rlp",
    printcolumn = r#"{"name":"Target","type":"string","jsonPath":".spec.targetRef.name"}"#,
    printcolumn = r#"{"name":"Listener","type":"string","jsonPath":".spec.targetRef.sectionName"}"#,
    printcolumn = r#"{"name":"Req/s","type":"integer","jsonPath":".spec.requestsPerSecond"}"#,
    printcolumn = r#"{"name":"Burst","type":"integer","jsonPath":".spec.burst"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitPolicySpec {
    /// The Gateway this policy attaches to. Same-namespace only, per
    /// GEP-713 direct attachment.
    pub target_ref: PolicyTargetRef,

    /// Sustained per-client budget. Bucket refill rate.
    #[schemars(range(min = 1, max = 1_000_000))]
    pub requests_per_second: u32,

    /// Bucket capacity: how many requests a client may spend at once before
    /// the sustained rate applies. Sized to absorb a human page load (a page
    /// plus its assets), not a crawl. Defaults to `requestsPerSecond`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1, max = 4_000_000))]
    pub burst: Option<u32>,
}

/// LocalPolicyTargetReferenceWithSectionName (GEP-713 shape).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyTargetRef {
    /// Only "gateway.networking.k8s.io" is meaningful today.
    pub group: String,
    /// Only "Gateway" is meaningful today.
    pub kind: String,
    pub name: String,
    /// Listener name to narrow the policy to. Absent = whole Gateway.
    /// A listener-scoped policy beats a Gateway-wide one for its listener.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_name: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RateLimitPolicyStatus {
    /// GEP-713 ancestor status: one entry per Gateway this controller
    /// evaluated the policy against.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ancestors: Vec<PolicyAncestorStatus>,
}

#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PolicyAncestorStatus {
    pub ancestor_ref: PolicyAncestorRef,
    pub controller_name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<PolicyCondition>,
}

/// ParentReference shape, reduced to what a Gateway ancestor needs.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PolicyAncestorRef {
    pub group: String,
    pub kind: String,
    pub namespace: String,
    pub name: String,
}

/// metav1.Condition shape (typed rather than borrowed from k8s-openapi,
/// whose types don't derive JsonSchema under our feature set).
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct PolicyCondition {
    #[serde(rename = "type")]
    pub type_: String,
    /// "True" | "False" | "Unknown"
    pub status: String,
    pub reason: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    pub last_transition_time: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observed_generation: Option<i64>,
}

/// How a Gateway's data plane is run. Built-in defaults, then the
/// GatewayClass's parameters, then the Gateway's: a set field wins field by
/// field; `networks`, `resources` and `proxyProtocol` replace whole.
#[derive(CustomResource, Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[kube(
    group = "portail.epheo.eu",
    version = "v1alpha1",
    kind = "GatewayParameters",
    // The derive would say "gatewayparameterses".
    plural = "gatewayparameters",
    namespaced,
    shortname = "gwp",
    printcolumn = r#"{"name":"Provisioning","type":"string","jsonPath":".spec.provisioning"}"#,
    printcolumn = r#"{"name":"Replicas","type":"integer","jsonPath":".spec.replicas"}"#,
    printcolumn = r#"{"name":"Service","type":"string","jsonPath":".spec.service.type"}"#
)]
#[serde(rename_all = "camelCase")]
pub struct GatewayParametersSpec {
    /// Managed: the controller creates the Gateway's ServiceAccount,
    /// Deployment, Service and PodDisruptionBudget. Unmanaged: it serves
    /// the configuration and writes status; the pods are the owner's.
    /// Default Managed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provisioning: Option<Provisioning>,

    /// Data-plane pods (Managed). Unset: one, or what an autoscaler sets;
    /// set, the controller holds it. Static `networks[].ips` require 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = 1))]
    pub replicas: Option<i32>,

    /// Data-plane image (Managed). Default: the controller's
    /// `--dataplane-image`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub image: Option<String>,

    /// Data-plane container resources (Managed), a core/v1
    /// ResourceRequirements; its worker threads follow the cpu limit.
    /// Default requests 100m/64Mi, limits 2/256Mi.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(schema_with = "resource_requirements_schema")]
    pub resources: Option<ResourceRequirements>,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<ServiceParameters>,

    /// Multus attachments of the data-plane pods (Managed), as
    /// NetworkSelectionElements.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub networks: Option<Vec<NetworkSelection>>,

    /// How the data-plane pods reach the controller (Managed). Direct: its
    /// Service. APIServerProxy: through the apiserver's service proxy, for
    /// pods that reach only the apiserver (OVN-Kubernetes Primary UDN); the
    /// Gateway's ServiceAccount needs the Role of
    /// deploy/components/apiserver-proxy. Default Direct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller_transport: Option<ControllerTransport>,

    /// Routes to Services of type ExternalName, Managed or not. Refused: the
    /// backendRef is ResolvedRefs=False InvalidKind and its share answers
    /// 500, so a route's author cannot make the Gateway dial any name it
    /// likes (Gateway API: implementations SHOULD NOT support them,
    /// CVE-2021-25740). Allowed: the data plane dials the name. Default
    /// Refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_name_backends: Option<ExternalNameBackends>,

    /// Service backends whose addresses fall inside a network the Gateway
    /// attaches (its Network addresses and the networks it dials out on),
    /// Managed or not. Refused: such an address is never dialed, and a ref
    /// left with none answers 500, so whoever writes a Service's Endpoints
    /// cannot point the Gateway at the platform's networks. Allowed: they
    /// are dialed, for a platform serving hosts on a network it attaches.
    /// Gateway backends are never refused. Default Refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_endpoints_on_attached_networks: Option<AttachedNetworkEndpoints>,

    /// Whether a Gateway's `spec.infrastructure` labels and annotations go
    /// on its data-plane pods too (Managed), and on the Deployment and
    /// ServiceAccount behind them, as they do on its Service. Set only in
    /// the GatewayClass's parameters: on a Gateway's own, the Gateway is
    /// Accepted=False InvalidParameters. Such metadata may change a pod's
    /// image, inject a sidecar, attach a network, or make the pod an
    /// endpoint of another Service. Any Gateway may name the class: allow it
    /// where whoever edits one may create pods in its namespace. Default
    /// Refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub infrastructure_metadata_on_pods: Option<InfrastructureMetadataOnPods>,

    /// PROXY protocol v2 on the data plane's TCP listeners, Managed or not.
    /// Replaces whole: a Gateway's own list is never added to its class's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy_protocol: Option<ProxyProtocolParameters>,

    /// One JSON line per HTTP response on the data plane's stdout
    /// (Managed). A sink slower than the request rate sheds lines, counted
    /// in portail_access_log_dropped_total, rather than slowing requests.
    /// Default Disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_log: Option<AccessLog>,

    /// HTTP/2 on the TLS-terminate listeners (Managed): ALPN offers h2, and
    /// each stream is bridged through the HTTP/1.1 engine, at more CPU per
    /// request than HTTP/1.1. Default Disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub http2: Option<Http2>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ProxyProtocolParameters {
    /// Sources whose connections must open with a v2 header: the client
    /// it names stands for the connection (X-Forwarded-For, access logs,
    /// rate limits). One that sends no header, or a malformed one, is
    /// closed; LOCAL keeps the connection's own address. Other sources are
    /// never read for one. Empty: none. Matched per accepted connection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = 16))]
    pub trusted_sources: Option<Vec<TrustedSource>>,
}

/// Exactly one of `cidr` or `gateway`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
#[schemars(extend("x-kubernetes-validations" = [{
    "rule": "has(self.cidr) != has(self.gateway)",
    "message": "exactly one of cidr or gateway"
}]))]
pub struct TrustedSource {
    /// An IPv4 or IPv6 CIDR, network address only: 10.250.0.0/16, not
    /// 10.250.0.7/16. Never a network other workloads share: any of them
    /// could name any client.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub cidr: Option<String>,
    /// A Gateway of this controller: the address each of its live data
    /// planes reports on a Network both Gateways name, inside its CIDRs on
    /// both sides, bound there or not. Nothing while none reports
    /// or this Gateway has no Network address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gateway: Option<TrustedGateway>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct TrustedGateway {
    #[schemars(length(min = 1))]
    pub namespace: String,
    #[schemars(length(min = 1))]
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ExternalNameBackends {
    Refused,
    Allowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum AccessLog {
    Disabled,
    Stdout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Http2 {
    Disabled,
    Enabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum AttachedNetworkEndpoints {
    Refused,
    Allowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum InfrastructureMetadataOnPods {
    Refused,
    Allowed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ControllerTransport {
    Direct,
    #[serde(rename = "APIServerProxy")]
    ApiServerProxy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum Provisioning {
    Managed,
    Unmanaged,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ServiceParameters {
    /// The Service fronting the data plane; None creates none. Unset:
    /// None when the Gateway has a Network address or `networks`, else
    /// LoadBalancer.
    #[serde(rename = "type", default, skip_serializing_if = "Option::is_none")]
    pub type_: Option<ServiceType>,

    /// The Service externalIPs Gateways may ask for (Managed), set only in
    /// the GatewayClass's parameters: on a Gateway's own, the Gateway is
    /// Accepted=False InvalidParameters. Unset: none. Only addresses routed
    /// to the nodes for Gateways belong here, never a node's or the control
    /// plane's: a Service's externalIPs take that address's traffic on every
    /// node.
    #[serde(
        rename = "externalIPs",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub external_ips: Option<ExternalIpsParameters>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ExternalIpsParameters {
    /// IPv4 or IPv6 CIDRs, network address only. An IPAddress of a
    /// Gateway's spec.addresses inside one goes on its Service's
    /// externalIPs, unless an older Gateway asks for it too: one address,
    /// one Gateway. Any other IPAddress is AddressNotUsable.
    #[serde(
        rename = "allowedCIDRs",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    #[schemars(length(max = 64))]
    pub allowed_cidrs: Option<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum ServiceType {
    LoadBalancer,
    ClusterIP,
    NodePort,
    None,
}

/// The Multus NetworkSelectionElement fields a data plane needs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSelection {
    /// The NetworkAttachmentDefinition.
    pub name: String,
    /// Its namespace; default the pod's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub namespace: Option<String>,
    /// Static addresses in CIDR form, e.g. 172.16.87.21/24.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ips: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gateway: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub mac: Option<String>,
    /// The interface name in the pod.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(length(min = 1))]
    pub interface: Option<String>,
    /// Whether listeners bind on this network. false: the data planes
    /// only dial out on it, reaching Gateway backends and being trusted
    /// there by the Gateways that name this one. No listener binds on its
    /// interface, and a Gateway with such a network binds its unaddressed
    /// listeners on every local IP off it. Default true.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub listeners: Option<bool>,
}

impl NetworkSelection {
    /// Attached for dialing out only: no listener binds on it.
    pub fn egress_only(&self) -> bool {
        self.listeners == Some(false)
    }
}

/// core/v1 ResourceRequirements as the apiserver's own CRDs describe it:
/// k8s-openapi types carry no JsonSchema. `claims` is left out, so it is
/// pruned: DRA claims do not apply to a data plane.
fn resource_requirements_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
    let quantities = schemars::json_schema!({
        "type": "object",
        "additionalProperties": {
            "anyOf": [{"type": "integer"}, {"type": "string"}],
            "pattern": r"^(\+|-)?(([0-9]+(\.[0-9]*)?)|(\.[0-9]+))(([KMGTPE]i)|[numkMGTPE]|([eE](\+|-)?(([0-9]+(\.[0-9]*)?)|(\.[0-9]+))))?$",
            "x-kubernetes-int-or-string": true,
        },
    });
    schemars::json_schema!({
        "type": "object",
        "nullable": true,
        "properties": {
            "limits": quantities.clone(),
            "requests": quantities,
        },
    })
}

/// A CRD's manifest as YAML.
fn crd_yaml_of<K: kube::CustomResourceExt>() -> anyhow::Result<String> {
    let mut crd = K::crd();
    // kube-derive writes `categories: []`; the apiserver drops it, so a
    // GitOps tool would find the CRD out of sync forever.
    let names = &mut crd.spec.names;
    names.categories = names.categories.take().filter(|c| !c.is_empty());
    for version in &mut crd.spec.versions {
        if let Some(schema) = version
            .schema
            .as_mut()
            .and_then(|s| s.open_api_v3_schema.as_mut())
        {
            restore_int_or_string(schema);
        }
    }
    Ok(serde_yaml::to_string(&crd)?)
}

/// kube-core 5 strips `type` from every primitive `anyOf` branch, so an
/// int-or-string's `[{type: integer}, {type: string}]` comes out `[{}, {}]`,
/// which lets the apiserver take any value there.
fn restore_int_or_string(schema: &mut JSONSchemaProps) {
    if schema.x_kubernetes_int_or_string == Some(true) {
        if let Some(branches) = schema.any_of.as_mut() {
            if branches.len() == 2 && branches.iter().all(|b| *b == JSONSchemaProps::default()) {
                branches[0].type_ = Some("integer".into());
                branches[1].type_ = Some("string".into());
            }
        }
    }
    let nested = schema
        .properties
        .iter_mut()
        .flat_map(|p| p.values_mut())
        .chain(schema.any_of.iter_mut().flatten())
        .chain(schema.all_of.iter_mut().flatten())
        .chain(schema.one_of.iter_mut().flatten())
        .chain(match schema.additional_properties.as_mut() {
            Some(JSONSchemaPropsOrBool::Schema(s)) => Some(&mut **s),
            _ => None,
        })
        .chain(match schema.items.as_mut() {
            Some(JSONSchemaPropsOrArray::Schema(s)) => vec![&mut **s],
            Some(JSONSchemaPropsOrArray::Schemas(s)) => s.iter_mut().collect(),
            None => vec![],
        });
    for s in nested {
        restore_int_or_string(s);
    }
}

/// All portail CRD manifests as one YAML document stream, for
/// `portail --print-crd`. Each is checked in on its own under deploy/crds/.
pub fn crd_yaml() -> anyhow::Result<String> {
    Ok(format!(
        "{}---\n{}",
        crd_yaml_of::<GatewayParameters>()?,
        crd_yaml_of::<RateLimitPolicy>()?
    ))
}

impl RateLimitPolicy {
    /// GEP-713 direct attachment: the policy must live in the Gateway's
    /// namespace and name it explicitly.
    pub fn targets_gateway(&self, gw_ns: &str, gw_name: &str) -> bool {
        let t = &self.spec.target_ref;
        self.metadata.namespace.as_deref() == Some(gw_ns)
            && t.name == gw_name
            && t.kind == "Gateway"
            && (t.group.is_empty() || t.group == "gateway.networking.k8s.io")
    }

    pub fn effective_burst(&self) -> u32 {
        self.spec.burst.unwrap_or(self.spec.requests_per_second)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy(ns: &str, yaml_spec: &str) -> RateLimitPolicy {
        let spec: RateLimitPolicySpec = serde_yaml::from_str(yaml_spec).unwrap();
        let mut p = RateLimitPolicy::new("p", spec);
        p.metadata.namespace = Some(ns.to_string());
        p
    }

    #[test]
    fn targeting_is_same_namespace_and_exact_name() {
        let p = policy(
            "edge",
            "targetRef: {group: gateway.networking.k8s.io, kind: Gateway, name: public}\nrequestsPerSecond: 2",
        );
        assert!(p.targets_gateway("edge", "public"));
        assert!(!p.targets_gateway("other", "public"));
        assert!(!p.targets_gateway("edge", "private"));
    }

    #[test]
    fn burst_defaults_to_rate() {
        let p = policy(
            "edge",
            "targetRef: {group: '', kind: Gateway, name: public}\nrequestsPerSecond: 7",
        );
        assert_eq!(p.effective_burst(), 7);
    }

    fn assert_checked_in<K: kube::CustomResourceExt>(checked_in: &str, file: &str) {
        assert_eq!(
            checked_in,
            crd_yaml_of::<K>().unwrap(),
            "{file} drifted from the Rust types; regenerate it from `portail --print-crd`, \
             one document per file"
        );
    }

    #[test]
    fn checked_in_crds_match_generated() {
        assert_checked_in::<RateLimitPolicy>(
            include_str!("../../deploy/crds/ratelimitpolicy.yaml"),
            "deploy/crds/ratelimitpolicy.yaml",
        );
        assert_checked_in::<GatewayParameters>(
            include_str!("../../deploy/crds/gatewayparameters.yaml"),
            "deploy/crds/gatewayparameters.yaml",
        );
    }

    /// The apiserver drops an empty list from a stored CRD, so a manifest
    /// holding one never matches what a GitOps tool reads back.
    #[test]
    fn crds_hold_no_empty_list() {
        fn empty_list_at(v: &serde_yaml::Value, path: &str) -> Option<String> {
            match v {
                serde_yaml::Value::Sequence(s) if s.is_empty() => Some(path.to_string()),
                serde_yaml::Value::Sequence(s) => s
                    .iter()
                    .enumerate()
                    .find_map(|(i, v)| empty_list_at(v, &format!("{path}[{i}]"))),
                serde_yaml::Value::Mapping(m) => m.iter().find_map(|(k, v)| {
                    empty_list_at(v, &format!("{path}.{}", k.as_str().unwrap_or("?")))
                }),
                _ => None,
            }
        }
        for doc in serde_yaml::Deserializer::from_str(&crd_yaml().unwrap()) {
            let crd = serde_yaml::Value::deserialize(doc).unwrap();
            assert_eq!(empty_list_at(&crd, ""), None);
        }
    }

    #[test]
    fn print_crd_streams_both() {
        let stream = crd_yaml().unwrap();
        let kinds: Vec<String> = serde_yaml::Deserializer::from_str(&stream)
            .map(|doc| {
                let crd = serde_yaml::Value::deserialize(doc).unwrap();
                crd["spec"]["names"]["kind"].as_str().unwrap().to_string()
            })
            .collect();
        assert_eq!(kinds, ["GatewayParameters", "RateLimitPolicy"]);
    }

    /// An empty string never stands for "unset": the apiserver refuses it
    /// where a field takes a value.
    #[test]
    fn empty_strings_are_refused_by_the_schema() {
        use kube::CustomResourceExt;
        let crd = serde_json::to_value(GatewayParameters::crd()).unwrap();
        let spec = &crd["spec"]["versions"][0]["schema"]["openAPIV3Schema"]["properties"]["spec"]
            ["properties"];
        let network = &spec["networks"]["items"]["properties"];
        for (field, schema) in [
            ("image", &spec["image"]),
            ("mac", &network["mac"]),
            ("interface", &network["interface"]),
        ] {
            assert_eq!(schema["minLength"], 1, "{field}: {schema}");
        }
    }

    /// The example of a GatewayParameters, resources and all.
    #[test]
    fn gateway_parameters_parse() {
        let spec: GatewayParametersSpec = serde_yaml::from_str(
            "provisioning: Managed
replicas: 1
image: ghcr.io/epheo/portail:0.2.0
resources: {limits: {cpu: \"2\", memory: 256Mi}, requests: {cpu: 100m}}
service: {type: None}
networks:
- {name: br-ex-network, namespace: default, ips: [172.16.87.21/24], gateway: [172.16.87.1]}
controllerTransport: APIServerProxy
",
        )
        .unwrap();
        assert_eq!(spec.provisioning, Some(Provisioning::Managed));
        assert_eq!(
            spec.controller_transport,
            Some(ControllerTransport::ApiServerProxy)
        );
        assert_eq!(spec.service.unwrap().type_, Some(ServiceType::None));
        let limits = spec.resources.unwrap().limits.unwrap();
        assert_eq!(limits["memory"].0, "256Mi");
        assert_eq!(
            spec.networks.unwrap()[0].ips.as_deref().unwrap(),
            ["172.16.87.21/24"]
        );
    }
}
