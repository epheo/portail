//! The status this controller owns: desired payloads built without
//! timestamps, compared with the observed status, written only when they
//! differ. Timestamps are added at write time.

use std::fmt::Debug;

use k8s_openapi::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry;
use k8s_openapi::jiff::Timestamp;
use kube::api::{Api, Patch, PatchParams};
use kube::Client;
use kube::ResourceExt;
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

use gateway_api::gatewayclasses::GatewayClass;
use gateway_api::gateways::{Gateway, GatewayListeners};
use gateway_api::listenersets::ListenerSet;

use crate::kubernetes::features::SUPPORTED_FEATURES;
use crate::kubernetes::naming::FIELD_MANAGER;
use crate::logging::{debug, warn};

/// The route kinds a listener's protocol takes: what attaches to it and
/// what its supportedKinds may list.
pub fn route_kinds_for_protocol(protocol: &str) -> &'static [&'static str] {
    match protocol {
        "HTTP" | "HTTPS" => &["HTTPRoute", "GRPCRoute"],
        "TLS" => &["TLSRoute"],
        "TCP" => &["TCPRoute"],
        "UDP" => &["UDPRoute"],
        _ => &[],
    }
}

pub fn supported_kinds_for_protocol(protocol: &str) -> Vec<serde_json::Value> {
    supported_kinds_of(route_kinds_for_protocol(protocol))
}

/// A listener's supportedKinds when it takes `kinds`.
pub fn supported_kinds_of(kinds: &[&str]) -> Vec<serde_json::Value> {
    kinds
        .iter()
        .map(|kind| serde_json::json!({"group": "gateway.networking.k8s.io", "kind": kind}))
        .collect()
}

/// Per-listener validation status computed during reconciliation.
#[derive(Clone, Debug)]
pub struct ListenerStatus {
    pub accepted: bool,
    pub accepted_reason: String,
    pub accepted_message: String,
    pub programmed: bool,
    pub programmed_reason: String,
    pub programmed_message: String,
    pub resolved_refs: bool,
    pub resolved_refs_reason: String,
    pub resolved_refs_message: String,
    pub conflicted: bool,
    pub conflicted_reason: String,
    pub conflicted_message: String,
    /// The supportedKinds list for this listener (computed from allowedRoutes.kinds)
    pub supported_kinds: Vec<serde_json::Value>,
}

impl Default for ListenerStatus {
    fn default() -> Self {
        Self {
            accepted: false,
            accepted_reason: "Pending".into(),
            accepted_message: "Listener validation pending".into(),
            programmed: false,
            programmed_reason: "Pending".into(),
            programmed_message: "Listener programming pending".into(),
            resolved_refs: false,
            resolved_refs_reason: "Pending".into(),
            resolved_refs_message: "Reference resolution pending".into(),
            conflicted: false,
            conflicted_reason: "NoConflicts".into(),
            conflicted_message: "No conflicts detected".into(),
            supported_kinds: vec![],
        }
    }
}

/// What one status write did.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Write {
    /// The observed status already carried ours; nothing was sent.
    Current,
    Patched,
    Failed,
}

/// A condition's longest message, in characters. The apiserver refuses the
/// whole status over it, and messages quote the values they are about.
const MAX_CONDITION_MESSAGE: usize = 32_768;

/// One condition without `lastTransitionTime`, so a desired status compares
/// with an observed one; [`stamp_conditions`] adds the time at write.
pub(crate) fn condition(
    cond_type: &str,
    ok: bool,
    reason: &str,
    message: &str,
    generation: Option<i64>,
) -> Value {
    let message: String = message.chars().take(MAX_CONDITION_MESSAGE).collect();
    let mut c = json!({
        "type": cond_type,
        "status": if ok { "True" } else { "False" },
        "reason": reason,
        "message": message,
    });
    if let Some(g) = generation {
        c["observedGeneration"] = json!(g);
    }
    c
}

fn str_at<'a>(v: &'a Value, key: &str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or("")
}

pub(super) fn now() -> String {
    Timestamp::now().strftime("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Give each condition in `entry["conditions"]` its lastTransitionTime: the
/// observed one while type, status and reason are unchanged, else `now`.
pub(super) fn stamp_conditions(entry: &mut Value, observed: &[Value], now: &str) {
    let Some(conditions) = entry.get_mut("conditions").and_then(Value::as_array_mut) else {
        return;
    };
    for c in conditions {
        let time = transition_time_json(
            observed,
            str_at(c, "type"),
            str_at(c, "status"),
            str_at(c, "reason"),
            now,
        );
        c["lastTransitionTime"] = json!(time);
    }
}

fn transition_time_json(
    existing: &[serde_json::Value],
    type_: &str,
    new_status: &str,
    new_reason: &str,
    now: &str,
) -> String {
    for c in existing {
        if c.get("type").and_then(|v| v.as_str()) == Some(type_)
            && c.get("status").and_then(|v| v.as_str()) == Some(new_status)
            && c.get("reason").and_then(|v| v.as_str()) == Some(new_reason)
        {
            if let Some(t) = c.get("lastTransitionTime").and_then(|v| v.as_str()) {
                return t.to_string();
            }
        }
    }
    now.to_string()
}

/// `value` without any lastTransitionTime.
pub(super) fn without_transition_times(value: &Value) -> Value {
    fn strip(v: &mut Value) {
        match v {
            Value::Object(map) => {
                map.remove("lastTransitionTime");
                map.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut v = value.clone();
    strip(&mut v);
    v
}

/// One Gateway status condition, as computed by the reconciler.
/// Bundles the previously-loose `(bool, reason, message)` triple.
#[derive(Clone, Debug, Default)]
pub(crate) struct GatewayCondition {
    pub ok: bool,
    pub reason: String,
    pub message: String,
}

impl GatewayCondition {
    pub fn ok(reason: &str, message: &str) -> Self {
        Self {
            ok: true,
            reason: reason.into(),
            message: message.into(),
        }
    }

    pub fn failed(reason: &str, message: impl Into<String>) -> Self {
        Self {
            ok: false,
            reason: reason.into(),
            message: message.into(),
        }
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::failed("Invalid", message)
    }
}

/// One `status.listeners` entry, without timestamps.
pub(crate) fn listener_entry(
    listener: &GatewayListeners,
    ls: &ListenerStatus,
    attached_routes: i32,
    generation: Option<i64>,
) -> Value {
    json!({
        "name": listener.name,
        "attachedRoutes": attached_routes,
        "supportedKinds": if ls.supported_kinds.is_empty()
            && ls.accepted
            && ls.resolved_refs
            && super::reconciler::listener_is_served(listener)
        {
            supported_kinds_for_protocol(&listener.protocol)
        } else {
            ls.supported_kinds.clone()
        },
        "conditions": [
            condition("Accepted", ls.accepted, &ls.accepted_reason, &ls.accepted_message, generation),
            condition("Programmed", ls.programmed, &ls.programmed_reason, &ls.programmed_message, generation),
            condition("ResolvedRefs", ls.resolved_refs, &ls.resolved_refs_reason, &ls.resolved_refs_message, generation),
            condition("Conflicted", ls.conflicted, &ls.conflicted_reason, &ls.conflicted_message, generation),
        ],
    })
}

/// One `status.addresses` entry.
pub(crate) fn address(address_type: &str, value: &str) -> Value {
    json!({ "type": address_type, "value": value })
}

/// The Gateway status this controller owns, without timestamps:
/// `[Accepted, Programmed]`, every listener entry, and the addresses.
/// `addresses: None` leaves the field out: no placeholder is ever written.
pub(crate) fn desired_gateway_status(
    conditions: Vec<Value>,
    listeners: Vec<Value>,
    addresses: Option<Vec<Value>>,
) -> Value {
    let mut status = json!({ "conditions": conditions, "listeners": listeners });
    if let Some(addresses) = addresses {
        status["addresses"] = json!(addresses);
    }
    status
}

/// The Gateway status as the store holds it, `{}` when it has none.
pub(crate) fn observed_gateway_status(gateway: &Gateway) -> Value {
    gateway
        .status
        .as_ref()
        .and_then(|s| serde_json::to_value(s).ok())
        .unwrap_or_else(|| json!({}))
}

/// The condition of `cond_type` in an observed `conditions` list, without
/// its lastTransitionTime: written again, it keeps that time.
pub(crate) fn observed_condition(conditions: &Value, cond_type: &str) -> Option<Value> {
    conditions
        .as_array()?
        .iter()
        .find(|c| str_at(c, "type") == cond_type)
        .map(without_transition_times)
}

/// An observed list (`listeners`, `addresses`) without lastTransitionTimes,
/// `None` when absent or empty.
pub(crate) fn observed_list(status: &Value, field: &str) -> Option<Vec<Value>> {
    status
        .get(field)
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .map(|items| items.iter().map(without_transition_times).collect())
}

/// Whether the observed Gateway status already carries `desired`, timestamps
/// aside. Listeners match by name and conditions by type: both lists are
/// maps, so their order is not ours.
fn gateway_status_current(observed: &Value, desired: &Value) -> bool {
    let by_key = |list: Option<&Value>, key: &str| -> Vec<Value> {
        let mut items: Vec<Value> = list
            .and_then(Value::as_array)
            .map(|a| a.iter().map(without_transition_times).collect())
            .unwrap_or_default();
        items.sort_by(|a, b| str_at(a, key).cmp(str_at(b, key)));
        items
    };
    if by_key(observed.get("listeners"), "name") != by_key(desired.get("listeners"), "name") {
        return false;
    }
    if !conditions_current(observed, desired) {
        return false;
    }
    if desired.get("attachedListenerSets") != observed.get("attachedListenerSets")
        && desired.get("attachedListenerSets").is_some()
    {
        return false;
    }
    let empty = json!([]);
    match desired.get("addresses") {
        Some(addresses) => observed.get("addresses").unwrap_or(&empty) == addresses,
        None => true,
    }
}

/// Condition types in portail's own domain: only portail writes them.
const OWN_CONDITIONS: &str = "portail.epheo.eu/";

/// Whether every desired condition is among the observed ones, timestamps
/// aside, and no observed condition of portail's own domain is one the
/// desired ones drop: the apply then removes it, so a condition a version
/// stops writing never stays behind with its last status. Another writer's
/// condition types do not make ours stale.
fn conditions_current(observed: &Value, desired: &Value) -> bool {
    let observed: Vec<Value> = observed
        .get("conditions")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(without_transition_times).collect())
        .unwrap_or_default();
    let Some(desired) = desired.get("conditions").and_then(Value::as_array) else {
        return true;
    };
    let dropped = observed.iter().any(|c| {
        let kind = str_at(c, "type");
        kind.starts_with(OWN_CONDITIONS) && !desired.iter().any(|d| str_at(d, "type") == kind)
    });
    !dropped && desired.iter().all(|c| observed.contains(c))
}

/// Server-side apply `status` onto `obj` as this pass read it: a pass for
/// an object deleted (or changed) since never writes onto the one there
/// now, a recreated one of the same name included.
///
/// Both the uid and the resourceVersion read are preconditions. The
/// resourceVersion is the one a CRD's status subresource enforces: its
/// update strategy takes every field but status from the stored object, uid
/// included, before validation compares uids.
/// Returns the object written, `None` when the write failed.
async fn apply_status<K>(api: Api<K>, obj: &K, status: Option<Value>) -> Option<K>
where
    K: kube::Resource + Clone + DeserializeOwned + Debug,
    <K as kube::Resource>::DynamicType: Default,
{
    let dt = Default::default();
    let name = obj.name_any();
    let what = match obj.namespace() {
        Some(ns) => format!("{} {}/{}", K::kind(&dt), ns, name),
        None => format!("{} {}", K::kind(&dt), name),
    };
    let meta = obj.meta();
    let mut metadata = json!({ "name": name });
    if let Some(ns) = &meta.namespace {
        metadata["namespace"] = json!(ns);
    }
    if let Some(uid) = &meta.uid {
        metadata["uid"] = json!(uid);
    }
    if let Some(rv) = &meta.resource_version {
        metadata["resourceVersion"] = json!(rv);
    }
    let mut body = json!({
        "apiVersion": K::api_version(&dt),
        "kind": K::kind(&dt),
        "metadata": metadata,
    });
    if let Some(status) = status {
        body["status"] = status;
    }
    match api
        .patch_status(
            &name,
            &PatchParams::apply(FIELD_MANAGER).force(),
            &Patch::Apply(body),
        )
        .await
    {
        Ok(written) => {
            debug!("Updated {} status", what);
            Some(written)
        }
        Err(kube::Error::Api(e)) if e.code == 409 => {
            debug!("{} changed since read; its update re-runs this pass", what);
            None
        }
        Err(e) => {
            warn!("Failed to update {} status: {}", what, e);
            None
        }
    }
}

/// Stamp each condition of `desired` (top level and per listener) from the
/// observed one of the same type.
fn stamp_status(desired: &mut Value, observed: &Value, now: &str) {
    let observed_conditions = observed["conditions"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    stamp_conditions(desired, &observed_conditions, now);
    if let Some(listeners) = desired.get_mut("listeners").and_then(Value::as_array_mut) {
        for listener in listeners {
            let prior = observed["listeners"]
                .as_array()
                .and_then(|o| o.iter().find(|p| p["name"] == listener["name"]))
                .and_then(|p| p["conditions"].as_array())
                .map(Vec::as_slice)
                .unwrap_or(&[]);
            stamp_conditions(listener, prior, now);
        }
    }
}

/// Bring the Gateway status to `desired`, which must come from
/// [`desired_gateway_status`] for this Gateway.
pub(crate) async fn write_gateway_status(
    client: &Client,
    gateway: &Gateway,
    desired: Value,
) -> Write {
    write_listening_status(client, gateway, observed_gateway_status(gateway), desired).await
}

/// Bring a ListenerSet's status to `desired`, from the set's Gateway's
/// pass.
pub(crate) async fn write_listener_set_status(
    client: &Client,
    set: &ListenerSet,
    desired: Value,
) -> Write {
    let observed = set
        .status
        .as_ref()
        .and_then(|s| serde_json::to_value(s).ok())
        .unwrap_or_else(|| json!({}));
    write_listening_status(client, set, observed, desired).await
}

/// Bring a status of `conditions` and `listeners` to `desired`.
/// Server-side apply: the field manager owns exactly what `desired` lists.
async fn write_listening_status<K>(
    client: &Client,
    obj: &K,
    observed: Value,
    mut desired: Value,
) -> Write
where
    K: kube::Resource<DynamicType = (), Scope = k8s_openapi::NamespaceResourceScope>
        + Clone
        + DeserializeOwned
        + Debug,
{
    if gateway_status_current(&observed, &desired) {
        return Write::Current;
    }
    stamp_status(&mut desired, &observed, &now());
    let ns = obj.namespace().unwrap_or_else(|| "default".to_string());
    apply_status(Api::namespaced(client.clone(), &ns), obj, Some(desired))
        .await
        .map_or(Write::Failed, |_| Write::Patched)
}

/// Whether `set` holds a status written by portail, this install or another
/// of the cluster: a ListenerSet's status names no controller, and every
/// install has one field manager.
pub(crate) fn holds_our_status(set: &ListenerSet) -> bool {
    set.managed_fields().iter().any(is_our_status)
}

/// Whether a managedFields entry is portail's apply of a status.
pub(crate) fn is_our_status(entry: &ManagedFieldsEntry) -> bool {
    entry.manager.as_deref() == Some(FIELD_MANAGER)
        && entry.operation.as_deref() == Some("Apply")
        && entry.subresource.as_deref() == Some("status")
}

/// Take back what this controller wrote on `set`: an apply that lists no
/// status drops every field it owned, and the CRD's defaults return,
/// "Waiting for controller".
pub(crate) async fn release_listener_set_status(client: &Client, set: &ListenerSet) -> Write {
    let ns = set.namespace().unwrap_or_else(|| "default".to_string());
    apply_status(Api::namespaced(client.clone(), &ns), set, None)
        .await
        .map_or(Write::Failed, |_| Write::Patched)
}

/// The GatewayClass status this controller owns, without timestamps:
/// Accepted and the supported features, sorted by name as the field
/// requires.
/// Says one namespace's data planes never delay another Gateway's
/// configuration: a share of held polls is each Gateway's own (pods past it
/// draw on a reserve anyone may empty, and shares and reserve must fit the
/// controller's 1024 connections), and sync tokens are verified
/// against the cluster's issuer keys before any review, reviews budgeted by
/// the ServiceAccount they prove. A console may then let tenants' data
/// planes poll through the apiserver, where they share one address.
pub(crate) const GATEWAYS_ISOLATED: &str = "portail.epheo.eu/GatewaysIsolated";

/// False, naming each spec address no data plane holds, while another is
/// held: Gateway API's AddressNotAssigned on Programmed is for none held,
/// and one missing rented IP must not take the other listeners down.
pub(crate) const ADDRESSES_ASSIGNED: &str = "portail.epheo.eu/AddressesAssigned";

/// `isolated`: sync tokens are verified locally (each Gateway always has its
/// share of held polls).
pub(crate) fn desired_class_status(
    class: &GatewayClass,
    accepted: &GatewayCondition,
    isolated: bool,
) -> Value {
    let mut features: Vec<&str> = SUPPORTED_FEATURES.to_vec();
    features.sort_unstable();
    features.dedup();
    let (reason, message) = if isolated {
        (
            "Isolated",
            "One namespace's data planes never delay another Gateway's configuration, up to its --sync-gateway-polls pods and 1024 held polls in all",
        )
    } else {
        (
            "TokensNotVerified",
            "The controller cannot read the cluster's ServiceAccount issuer keys: forged tokens sent through one address can delay other Gateways' first poll",
        )
    };
    json!({
        "conditions": [
            condition(
                "Accepted",
                accepted.ok,
                &accepted.reason,
                &accepted.message,
                class.metadata.generation,
            ),
            condition(GATEWAYS_ISOLATED, isolated, reason, message, class.metadata.generation),
        ],
        "supportedFeatures": features
            .iter()
            .map(|name| json!({ "name": name }))
            .collect::<Vec<_>>(),
    })
}

fn feature_names(status: &Value) -> Vec<&str> {
    let mut names: Vec<&str> = status
        .get("supportedFeatures")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|f| str_at(f, "name")).collect())
        .unwrap_or_default();
    names.sort_unstable();
    names
}

/// Bring the GatewayClass status to `desired`, from
/// [`desired_class_status`] for this class: conditions server-side
/// applied, the feature list replaced whole when its set differs.
///
/// An apply keeps list entries other managers own: a list frozen by an
/// older writer (`portail`, the operator's `manager`) would keep a feature
/// dropped since, and every pass would send an apply that changes nothing.
/// A JSON merge patch replaces the list, on the resourceVersion read.
pub(crate) async fn write_class_status(
    client: &Client,
    class: &GatewayClass,
    mut desired: Value,
) -> Write {
    let observed = class
        .status
        .as_ref()
        .and_then(|s| serde_json::to_value(s).ok())
        .unwrap_or_else(|| json!({}));
    let conditions_due = !conditions_current(&observed, &desired);
    let features_due = feature_names(&observed) != feature_names(&desired);
    if !conditions_due && !features_due {
        return Write::Current;
    }
    let api = Api::<GatewayClass>::all(client.clone());
    let mut resource_version = class.metadata.resource_version.clone();
    if conditions_due {
        let mut conditions = json!({ "conditions": desired["conditions"].take() });
        stamp_status(&mut conditions, &observed, &now());
        match apply_status(api.clone(), class, Some(conditions)).await {
            Some(written) => resource_version = written.metadata.resource_version,
            None => return Write::Failed,
        }
    }
    if features_due {
        let mut patch = json!({
            "status": { "supportedFeatures": desired["supportedFeatures"].take() },
        });
        if let Some(rv) = resource_version {
            patch["metadata"] = json!({ "resourceVersion": rv });
        }
        let name = class.name_any();
        match api
            .patch_status(
                &name,
                &PatchParams::apply(FIELD_MANAGER),
                &Patch::Merge(patch),
            )
            .await
        {
            Ok(_) => debug!("Updated GatewayClass {} supportedFeatures", name),
            Err(kube::Error::Api(e)) if e.code == 409 => {
                debug!(
                    "GatewayClass {} changed since read; its next pass writes",
                    name
                );
                return Write::Failed;
            }
            Err(e) => {
                warn!(
                    "Failed to update GatewayClass {} supportedFeatures: {}",
                    name, e
                );
                return Write::Failed;
            }
        }
    }
    Write::Patched
}

/// Per-parent status entry for a route.
pub struct RouteParentStatus {
    pub controller_name: String,
    /// "Gateway", or "ListenerSet" for a ref to one of the Gateway's sets;
    /// `gateway_name` and `gateway_namespace` are then the set's.
    pub parent_kind: &'static str,
    pub gateway_name: String,
    pub gateway_namespace: String,
    pub section_name: Option<String>,
    pub port: Option<i32>,
    pub accepted: bool,
    pub accepted_reason: &'static str,
    pub message: String,
    pub partially_invalid: Option<(&'static str, String)>,
    pub refs_resolved: bool,
    pub refs_reason: &'static str,
    pub refs_message: String,
    pub programmed: bool,
    pub generation: Option<i64>,
}

/// One route `status.parents` entry, without timestamps. The parentRef
/// mirrors the spec's ref: two refs may differ only by port.
pub(crate) fn route_parent_entry(p: &RouteParentStatus) -> Value {
    let mut parent_ref = json!({
        "group": "gateway.networking.k8s.io",
        "kind": p.parent_kind,
        "name": p.gateway_name,
        "namespace": p.gateway_namespace,
    });
    if let Some(section) = &p.section_name {
        parent_ref["sectionName"] = json!(section);
    }
    if let Some(port) = p.port {
        parent_ref["port"] = json!(port);
    }
    let (programmed_reason, programmed_message) = if p.programmed {
        ("Programmed", "Route programmed into data plane")
    } else {
        ("Invalid", "Route not yet programmed")
    };
    let mut conditions = vec![
        condition(
            "Accepted",
            p.accepted,
            p.accepted_reason,
            &p.message,
            p.generation,
        ),
        condition(
            "ResolvedRefs",
            p.refs_resolved,
            p.refs_reason,
            &p.refs_message,
            p.generation,
        ),
        condition(
            "Programmed",
            p.programmed,
            programmed_reason,
            programmed_message,
            p.generation,
        ),
    ];
    // Present only while true: Gateway API gives it no False reason.
    if let Some((reason, message)) = &p.partially_invalid {
        conditions.push(condition(
            "PartiallyInvalid",
            true,
            reason,
            message,
            p.generation,
        ));
    }
    json!({
        "controllerName": p.controller_name,
        "parentRef": parent_ref,
        "conditions": conditions,
    })
}

/// One RateLimitPolicy `status.ancestors` entry (GEP-713), without
/// timestamps: the Gateway is the ancestor this controller evaluated.
pub(crate) fn policy_ancestor_entry(
    controller_name: &str,
    gw_name: &str,
    gw_ns: &str,
    accepted: bool,
    reason: &str,
    message: &str,
    generation: Option<i64>,
) -> Value {
    json!({
        "ancestorRef": {
            "group": "gateway.networking.k8s.io",
            "kind": "Gateway",
            "namespace": gw_ns,
            "name": gw_name,
        },
        "controllerName": controller_name,
        "conditions": [condition("Accepted", accepted, reason, message, generation)],
    })
}

/// One Gateway's ancestor entry on a BackendTLSPolicy: its Accepted and
/// ResolvedRefs conditions.
pub(crate) fn backend_tls_ancestor_entry(
    controller_name: &str,
    gateway: &crate::sync::GatewayKey,
    policy: &crate::kubernetes::backend_tls::PolicyStatus,
) -> Value {
    let (a, r) = (&policy.accepted, &policy.resolved_refs);
    json!({
        "ancestorRef": {
            "group": "gateway.networking.k8s.io",
            "kind": "Gateway",
            "namespace": gateway.namespace,
            "name": gateway.name,
        },
        "controllerName": controller_name,
        "conditions": [
            condition("Accepted", a.ok, a.reason, &a.message, policy.generation),
            condition("ResolvedRefs", r.ok, r.reason, &r.message, policy.generation),
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A condition's lastTransitionTime as the apiserver takes a Time:
    /// whole seconds and Z, in UTC: a local-time formatter would pass the
    /// shape check on a host in UTC only.
    #[test]
    fn transition_times_are_written_in_seconds() {
        let written = now();
        assert_eq!(
            written.replace(|c: char| c.is_ascii_digit(), "d"),
            "dddd-dd-ddTdd:dd:ddZ"
        );
        let read: Timestamp = written.parse().unwrap();
        let off = Timestamp::now().as_second() - read.as_second();
        assert!((0..=5).contains(&off), "{written} is {off}s from now");
    }

    #[test]
    fn a_message_is_cut_to_what_a_condition_takes() {
        let quoted = "\u{a0}".repeat(MAX_CONDITION_MESSAGE);
        let c = condition("Accepted", false, "Invalid", &format!("Bad {quoted}"), None);
        let message = c["message"].as_str().unwrap();
        assert!(message.starts_with("Bad "));
        assert_eq!(message.chars().count(), MAX_CONDITION_MESSAGE);
    }

    fn kinds_of(protocol: &str) -> Vec<String> {
        supported_kinds_for_protocol(protocol)
            .iter()
            .filter_map(|k| k.get("kind").and_then(|v| v.as_str()).map(String::from))
            .collect()
    }

    #[test]
    fn supported_kinds_map_protocols_to_route_kinds() {
        assert_eq!(kinds_of("HTTP"), ["HTTPRoute", "GRPCRoute"]);
        assert_eq!(kinds_of("HTTPS"), ["HTTPRoute", "GRPCRoute"]);
        assert_eq!(kinds_of("TLS"), ["TLSRoute"]);
        assert_eq!(kinds_of("TCP"), ["TCPRoute"]);
        assert_eq!(kinds_of("UDP"), ["UDPRoute"]);
        assert!(supported_kinds_for_protocol("SCTP").is_empty());
    }

    #[test]
    fn stamp_preserves_time_and_condition_sets_generation() {
        let existing = vec![json!({
            "type": "Accepted",
            "status": "True",
            "reason": "Accepted",
            "lastTransitionTime": "2020-01-01T00:00:00Z",
        })];

        let mut unchanged =
            json!({"conditions": [condition("Accepted", true, "Accepted", "ok", Some(7))]});
        stamp_conditions(&mut unchanged, &existing, "2026-07-18T00:00:00Z");
        let c = &unchanged["conditions"][0];
        assert_eq!(c["lastTransitionTime"], "2020-01-01T00:00:00Z");
        assert_eq!(c["status"], "True");
        assert_eq!(c["observedGeneration"], 7);

        // Same reason but flipped status is a real transition.
        let mut flipped =
            json!({"conditions": [condition("Accepted", false, "Accepted", "broken", Some(7))]});
        stamp_conditions(&mut flipped, &existing, "2026-07-18T00:00:00Z");
        let c = &flipped["conditions"][0];
        assert_eq!(c["lastTransitionTime"], "2026-07-18T00:00:00Z");
        assert_eq!(c["status"], "False");

        // No generation, no observedGeneration key: the typed observed form
        // omits it too.
        assert!(condition("Accepted", true, "Accepted", "ok", None)
            .get("observedGeneration")
            .is_none());
    }

    fn gateway() -> Gateway {
        use gateway_api::gateways::GatewaySpec;
        Gateway {
            metadata: kube::core::ObjectMeta {
                name: Some("gw".into()),
                namespace: Some("default".into()),
                generation: Some(5),
                uid: Some("gw-uid".into()),
                ..Default::default()
            },
            spec: GatewaySpec {
                gateway_class_name: "portail".into(),
                listeners: ["http", "admin"]
                    .iter()
                    .map(|n| GatewayListeners {
                        name: n.to_string(),
                        port: 80,
                        protocol: "HTTP".into(),
                        hostname: None,
                        tls: None,
                        allowed_routes: None,
                    })
                    .collect(),
                ..Default::default()
            },
            status: None,
        }
    }

    fn desired_for(gw: &Gateway, addresses: Option<Vec<Value>>) -> Value {
        let generation = gw.metadata.generation;
        let ls = ListenerStatus {
            accepted: true,
            resolved_refs: true,
            programmed: true,
            ..Default::default()
        };
        desired_gateway_status(
            vec![
                condition("Accepted", true, "Accepted", "ok", generation),
                condition("Programmed", true, "Programmed", "ok", generation),
            ],
            gw.spec
                .listeners
                .iter()
                .map(|l| listener_entry(l, &ls, 0, generation))
                .collect(),
            addresses,
        )
    }

    /// Stamp `desired` as a write would and read it back through the typed
    /// Gateway status, listeners in reverse to show order does not matter.
    fn stored_gateway_status(desired: &Value) -> Value {
        let mut written = desired.clone();
        stamp_status(&mut written, &json!({}), &now());
        written["listeners"].as_array_mut().unwrap().reverse();
        let typed: gateway_api::gateways::GatewayStatus = serde_json::from_value(written).unwrap();
        serde_json::to_value(typed).unwrap()
    }

    #[test]
    fn written_gateway_status_reads_back_current() {
        let gw = gateway();
        let addresses = Some(vec![address("IPAddress", "10.0.0.1")]);
        for addresses in [addresses, None] {
            let desired = desired_for(&gw, addresses.clone());
            assert!(!gateway_status_current(&json!({}), &desired));
            let stored = stored_gateway_status(&desired);
            assert!(gateway_status_current(&stored, &desired), "{addresses:?}");
        }
    }

    /// Generation, a wiped status, moved addresses and a foreign condition
    /// type each decide on their own whether a write is due.
    #[test]
    fn gateway_status_diff_sees_generation_and_wipes() {
        let mut gw = gateway();
        let addresses = Some(vec![address("IPAddress", "10.0.0.1")]);
        let stored = stored_gateway_status(&desired_for(&gw, addresses.clone()));

        gw.metadata.generation = Some(6);
        assert!(!gateway_status_current(
            &stored,
            &desired_for(&gw, addresses.clone())
        ));

        gw.metadata.generation = Some(5);
        let desired = desired_for(&gw, addresses);
        let mut wiped = stored.clone();
        wiped.as_object_mut().unwrap().remove("listeners");
        assert!(!gateway_status_current(&wiped, &desired));

        let moved = desired_for(&gw, Some(vec![address("IPAddress", "10.0.0.2")]));
        assert!(!gateway_status_current(&stored, &moved));
        // No addresses to say: the observed ones are not ours to judge.
        assert!(gateway_status_current(&stored, &desired_for(&gw, None)));

        // Another writer's condition type does not make ours stale.
        let mut with_foreign = stored.clone();
        with_foreign["conditions"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "type": "Ready",
                "status": "True",
                "reason": "Ready",
                "message": "",
                "lastTransitionTime": "2020-01-01T00:00:00Z",
            }));
        assert!(gateway_status_current(&with_foreign, &desired));
    }

    /// An observed condition taken back carries no time, so it compares
    /// equal to what the store holds and is stamped with the time it had.
    #[test]
    fn a_kept_condition_keeps_its_time() {
        let stored = stored_gateway_status(&desired_for(&gateway(), None));
        let kept = observed_condition(&stored["conditions"], "Programmed").unwrap();
        assert!(kept.get("lastTransitionTime").is_none());
        assert_eq!(kept["observedGeneration"], 5);
        let mut rewritten = json!({ "conditions": [kept] });
        stamp_status(&mut rewritten, &stored, "2099-01-01T00:00:00Z");
        assert_eq!(
            rewritten["conditions"][0]["lastTransitionTime"],
            stored["conditions"][1]["lastTransitionTime"]
        );
        assert!(observed_condition(&stored["conditions"], "Ready").is_none());
        assert!(observed_list(&json!({ "addresses": [] }), "addresses").is_none());
    }

    fn class(generation: i64) -> GatewayClass {
        let mut class: GatewayClass = serde_json::from_value(json!({
            "metadata": {"name": "portail", "uid": "class-uid"},
            "spec": {"controllerName": "epheo.eu/portail"},
        }))
        .unwrap();
        class.metadata.generation = Some(generation);
        class
    }

    /// A condition of portail's own domain that this version no longer
    /// writes makes the status due, so the apply drops it: a downgrade never
    /// leaves a stale GatewaysIsolated behind. Another writer's type does
    /// not.
    #[test]
    fn a_condition_portail_no_longer_writes_is_due() {
        let desired =
            json!({"conditions": [condition("Accepted", true, "Accepted", "ok", Some(1))]});
        let with = |kind: &str| {
            let mut observed = desired.clone();
            observed["conditions"]
                .as_array_mut()
                .unwrap()
                .push(condition(kind, true, "Isolated", "ok", Some(1)));
            observed
        };
        assert!(conditions_current(&desired, &desired));
        assert!(
            !conditions_current(&with("portail.epheo.eu/GatewaysIsolated"), &desired),
            "an own condition left behind"
        );
        assert!(
            conditions_current(&with("example.com/Audited"), &desired),
            "another writer's condition"
        );
    }

    /// Whether a class write is due: [`write_class_status`]'s test.
    fn class_status_current(observed: &Value, desired: &Value) -> bool {
        conditions_current(observed, desired) && feature_names(observed) == feature_names(desired)
    }

    /// `desired` as the store holds it once written.
    fn stored_class_status(desired: &Value) -> Value {
        let mut written = desired.clone();
        stamp_status(&mut written, &json!({}), &now());
        let typed: gateway_api::gatewayclasses::GatewayClassStatus =
            serde_json::from_value(written).unwrap();
        serde_json::to_value(typed).unwrap()
    }

    /// Accepted with the class generation, every supported feature once,
    /// sorted by name; the echo of the write is current.
    #[test]
    fn class_status_is_accepted_with_sorted_features() {
        let accepted = GatewayCondition::ok("Accepted", "ok");
        let desired = desired_class_status(&class(3), &accepted, false);
        assert_eq!(desired["conditions"][0]["observedGeneration"], 3);
        assert_eq!(desired["conditions"][0]["status"], "True");
        let names = feature_names(&desired);
        let mut expected: Vec<&str> = SUPPORTED_FEATURES.to_vec();
        expected.sort_unstable();
        assert_eq!(names, expected);
        let listed: Vec<&str> = desired["supportedFeatures"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect();
        assert_eq!(listed, expected, "written sorted");

        let stored = stored_class_status(&desired);
        assert!(class_status_current(&stored, &desired));
        assert!(!class_status_current(&json!({}), &desired));
        let bumped = desired_class_status(&class(4), &accepted, false);
        assert!(!class_status_current(&stored, &bumped));
        let invalid = desired_class_status(
            &class(3),
            &GatewayCondition {
                ok: false,
                reason: "InvalidParameters".into(),
                message: "missing".into(),
            },
            false,
        );
        assert!(!class_status_current(&stored, &invalid));

        let mut frozen = stored.clone();
        frozen["supportedFeatures"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": "GatewayStaticAddresses"}));
        assert!(
            !class_status_current(&frozen, &desired),
            "a stale feature list"
        );
    }
}
