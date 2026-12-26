//! The atomic status lists several controllers share: a route's
//! `status.parents` and a policy's `status.ancestors`. Each entry names its
//! controller and what it reports on; ours are the ones this module writes
//! and removes.

use kube::api::{Api, ApiResource, DynamicObject, Patch, PatchParams};
use kube::{Client, Resource, ResourceExt};
use serde::Serialize;
use serde_json::{json, Value};

use super::naming::FIELD_MANAGER;
use super::status::{now, stamp_conditions, without_transition_times, Write};
use crate::logging::{debug, warn};

/// What an entry reports on, by its ref.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Parent<'a> {
    pub kind: &'a str,
    pub namespace: &'a str,
    pub name: &'a str,
}

impl<'a> Parent<'a> {
    /// A ref's defaults: a Gateway, in the namespace of its object.
    fn of(kind: Option<&'a str>, namespace: Option<&'a str>, name: &'a str, own: &'a str) -> Self {
        Parent {
            kind: kind.unwrap_or("Gateway"),
            namespace: namespace.unwrap_or(own),
            name,
        }
    }
}

impl std::fmt::Display for Parent<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}/{}", self.kind, self.namespace, self.name)
    }
}

/// The names of a list and of each entry's ref.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ListField {
    list: &'static str,
    reference: &'static str,
}

const PARENTS: ListField = ListField {
    list: "parents",
    reference: "parentRef",
};
const ANCESTORS: ListField = ListField {
    list: "ancestors",
    reference: "ancestorRef",
};

/// A kind whose status is such a list.
pub(crate) trait StatusList: Resource<DynamicType = ()> + Sized {
    const FIELD: ListField;
    type Entry: Serialize;

    fn entries(&self) -> &[Self::Entry];
    /// The entry's controller, and its ref's kind, namespace and name.
    fn names(entry: &Self::Entry) -> (&str, Option<&str>, Option<&str>, &str);

    /// What `controller`'s entries report on.
    fn reported<'a>(&'a self, controller: &'a str) -> impl Iterator<Item = Parent<'a>> + 'a
    where
        Self::Entry: 'a,
    {
        let own_ns = self.meta().namespace.as_deref().unwrap_or("default");
        self.entries().iter().filter_map(move |entry| {
            let (by, kind, namespace, name) = Self::names(entry);
            (by == controller).then(|| Parent::of(kind, namespace, name, own_ns))
        })
    }

    /// The list as the store holds it, to write from.
    fn observed(&self) -> Observed {
        Observed {
            resource: ApiResource::erase::<Self>(&()),
            field: Self::FIELD,
            namespace: self.namespace().unwrap_or_else(|| "default".to_string()),
            name: self.name_any(),
            resource_version: self.resource_version(),
            entries: self
                .entries()
                .iter()
                .filter_map(|e| serde_json::to_value(e).ok())
                .collect(),
        }
    }
}

macro_rules! impl_status_list {
    ($field:expr, $list:ident, $reference:ident: $($ty:ty => $entry:ty),* $(,)?) => {$(
        impl StatusList for $ty {
            const FIELD: ListField = $field;
            type Entry = $entry;

            fn entries(&self) -> &[Self::Entry] {
                self.status.as_ref().map_or(&[], |s| &s.$list)
            }

            fn names(entry: &Self::Entry) -> (&str, Option<&str>, Option<&str>, &str) {
                let r = &entry.$reference;
                (&entry.controller_name, r.kind.as_deref(), r.namespace.as_deref(), &r.name)
            }
        }
    )*};
}

use gateway_api::backendtlspolicies as backend_tls;
use gateway_api::experimental::{
    grpcroutes::v1 as grpc, httproutes::v1 as http, tcproutes::v1 as tcp, tlsroutes::v1 as tls,
    udproutes::v1 as udp,
};

impl_status_list!(PARENTS, parents, parent_ref:
    http::HttpRoute => http::HttpRouteStatusParents,
    grpc::GrpcRoute => grpc::GrpcRouteStatusParents,
    tcp::TcpRoute => tcp::TcpRouteStatusParents,
    tls::TlsRoute => tls::TlsRouteStatusParents,
    udp::UdpRoute => udp::UdpRouteStatusParents,
);
impl_status_list!(ANCESTORS, ancestors, ancestor_ref:
    backend_tls::BackendTlsPolicy => backend_tls::BackendTlsPolicyStatusAncestors,
);

impl StatusList for super::crds::RateLimitPolicy {
    const FIELD: ListField = ANCESTORS;
    type Entry = super::crds::PolicyAncestorStatus;

    fn entries(&self) -> &[Self::Entry] {
        self.status.as_ref().map_or(&[], |s| &s.ancestors)
    }

    fn names(entry: &Self::Entry) -> (&str, Option<&str>, Option<&str>, &str) {
        let r = &entry.ancestor_ref;
        (
            &entry.controller_name,
            Some(&r.kind),
            Some(&r.namespace),
            &r.name,
        )
    }
}

/// The (controller, Gateway) pair whose entries a pass owns. Gateway API
/// keys route parents and policy ancestors by controllerName plus the
/// Gateway ref.
pub(crate) struct Owner<'a> {
    pub controller: &'a str,
    pub gw_name: &'a str,
    pub gw_ns: &'a str,
    /// The ListenerSets naming the Gateway, by (namespace, name): a route's
    /// entry for one of them is this Gateway's pass's too.
    pub sets: &'a [(String, String)],
}

impl Owner<'_> {
    pub fn owns(&self, controller: &str, parent: Parent<'_>) -> bool {
        controller == self.controller
            && match parent.kind {
                "Gateway" => (parent.namespace, parent.name) == (self.gw_ns, self.gw_name),
                "ListenerSet" => self
                    .sets
                    .iter()
                    .any(|(ns, set)| (parent.namespace, parent.name) == (ns, set)),
                _ => false,
            }
    }
}

/// An object's list as the reflector last saw it.
pub(crate) struct Observed {
    resource: ApiResource,
    field: ListField,
    pub namespace: String,
    pub name: String,
    pub resource_version: Option<String>,
    entries: Vec<Value>,
}

impl Observed {
    pub fn kind(&self) -> &str {
        &self.resource.kind
    }

    /// Kind, namespace and name.
    pub fn identity(&self) -> (&str, &str, &str) {
        (self.kind(), &self.namespace, &self.name)
    }

    fn owned_by(&self, owner: &Owner<'_>, entry: &Value) -> bool {
        self.picks(entry, |controller, parent| owner.owns(controller, parent))
    }

    fn picks(&self, entry: &Value, pick: impl Fn(&str, Parent<'_>) -> bool) -> bool {
        let r = &entry[self.field.reference];
        let (Some(controller), Some(name)) = (entry["controllerName"].as_str(), r["name"].as_str())
        else {
            return false;
        };
        let (kind, namespace) = (r["kind"].as_str(), r["namespace"].as_str());
        pick(
            controller,
            Parent::of(kind, namespace, name, &self.namespace),
        )
    }

    /// Bring `owner`'s entries to `desired`; an empty one removes them.
    ///
    /// The list is atomic, so a write carries every entry: read-modify-write
    /// over the reflector's copy, with its resourceVersion as precondition.
    /// A stale copy then fails with 409 instead of dropping a concurrent
    /// writer's entry, and that writer's update re-triggers the pass. Gateway
    /// API RouteStatus.parents: implementations "MUST perform a
    /// read-modify-write cycle on this field before modifying it".
    pub async fn write_owned(
        &self,
        client: &Client,
        owner: &Owner<'_>,
        desired: Vec<Value>,
    ) -> Write {
        match self.replaced(|e| self.owned_by(owner, e), desired, &now()) {
            Some(entries) => self.patch(client, entries).await,
            None => Write::Current,
        }
    }

    /// Remove `controller`'s entries for what `gone` picks, every other
    /// entry kept verbatim.
    pub async fn remove(
        &self,
        client: &Client,
        controller: &str,
        gone: impl Fn(Parent<'_>) -> bool,
    ) -> Write {
        let departed = |e: &Value| self.picks(e, |by, parent| by == controller && gone(parent));
        match self.replaced(departed, Vec::new(), "") {
            Some(entries) => self.patch(client, entries).await,
            None => Write::Current,
        }
    }

    /// The list with the entries `ours` picks replaced by `desired`, each
    /// stamped from ours of the same ref; `None` when they are equal,
    /// timestamps aside.
    fn replaced(
        &self,
        ours: impl Fn(&Value) -> bool,
        desired: Vec<Value>,
        now: &str,
    ) -> Option<Vec<Value>> {
        let (had, others): (Vec<&Value>, Vec<&Value>) = self.entries.iter().partition(|e| ours(e));
        if had
            .iter()
            .map(|e| without_transition_times(e))
            .eq(desired.iter().cloned())
        {
            return None;
        }
        let reference = self.field.reference;
        let stamped = desired.into_iter().map(|mut entry| {
            let prior = had
                .iter()
                .find(|e| e[reference] == entry[reference])
                .and_then(|e| e["conditions"].as_array())
                .map_or(&[][..], Vec::as_slice);
            stamp_conditions(&mut entry, prior, now);
            entry
        });
        Some(others.into_iter().cloned().chain(stamped).collect())
    }

    async fn patch(&self, client: &Client, entries: Vec<Value>) -> Write {
        let mut status = serde_json::Map::new();
        status.insert(self.field.list.to_string(), Value::Array(entries));
        let mut patch = json!({ "status": status });
        if let Some(rv) = &self.resource_version {
            patch["metadata"] = json!({ "resourceVersion": rv });
        }
        let api: Api<DynamicObject> =
            Api::namespaced_with(client.clone(), &self.namespace, &self.resource);
        let (kind, namespace, name) = self.identity();
        match api
            .patch_status(
                name,
                &PatchParams::apply(FIELD_MANAGER),
                &Patch::Merge(patch),
            )
            .await
        {
            Ok(_) => {
                debug!("Updated {} {}/{} status", kind, namespace, name);
                Write::Patched
            }
            Err(kube::Error::Api(e)) if e.code == 409 => {
                debug!(
                    "{} {}/{} changed since read; its update re-runs this pass",
                    kind, namespace, name
                );
                Write::Failed
            }
            Err(e) => {
                warn!(
                    "Failed to update {} {}/{} status: {}",
                    kind, namespace, name, e
                );
                Write::Failed
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kubernetes::crds::RateLimitPolicy;
    use crate::kubernetes::status::{policy_ancestor_entry, route_parent_entry, RouteParentStatus};

    fn parent_entry(
        controller: &str,
        gw: &str,
        section: Option<&str>,
        port: Option<i32>,
        cond_reason: &str,
    ) -> Value {
        let mut pref = json!({
            "group": "gateway.networking.k8s.io",
            "kind": "Gateway",
            "name": gw,
            "namespace": "default",
        });
        if let Some(s) = section {
            pref["sectionName"] = json!(s);
        }
        if let Some(p) = port {
            pref["port"] = json!(p);
        }
        json!({
            "controllerName": controller,
            "parentRef": pref,
            "conditions": [{
                "type": "Accepted",
                "status": "True",
                "reason": cond_reason,
                "message": "",
                "lastTransitionTime": "2020-01-01T00:00:00Z",
            }],
        })
    }

    fn owner() -> Owner<'static> {
        Owner {
            controller: "portail",
            gw_name: "gw",
            gw_ns: "default",
            sets: &[],
        }
    }

    /// A route as the store holds it, its status `entries`.
    fn route(entries: Vec<Value>) -> http::HttpRoute {
        serde_json::from_value(json!({
            "metadata": {"name": "r", "namespace": "default", "resourceVersion": "1"},
            "spec": {},
            "status": {"parents": entries},
        }))
        .unwrap()
    }

    /// What `owner` writes over `observed` for `desired`, if anything.
    fn written(observed: &Observed, desired: Vec<Value>, now: &str) -> Option<Vec<Value>> {
        let owner = owner();
        observed.replaced(|e| observed.owned_by(&owner, e), desired, now)
    }

    fn reasons(entries: &[Value]) -> Vec<&str> {
        entries
            .iter()
            .map(|e| e["conditions"][0]["reason"].as_str().unwrap())
            .collect()
    }

    /// Timestamps carry over only between entries for the same full ref:
    /// two refs may differ only by port.
    #[test]
    fn stamping_matches_the_full_parent_ref() {
        let timed = |mut entry: Value, time: &str| {
            entry["conditions"][0]["lastTransitionTime"] = json!(time);
            entry
        };
        let (http, p8080, p9090, foreign) = (
            "2020-01-01T00:00:00Z",
            "2021-01-01T00:00:00Z",
            "2022-01-01T00:00:00Z",
            "2023-01-01T00:00:00Z",
        );
        let same = "Accepted";
        let observed = route(vec![
            timed(
                parent_entry("portail", "gw", Some("http"), None, same),
                http,
            ),
            timed(parent_entry("portail", "gw", None, Some(8080), same), p8080),
            timed(parent_entry("portail", "gw", None, Some(9090), same), p9090),
            timed(parent_entry("other", "gw", None, None, same), foreign),
        ])
        .observed();
        let time_of = |section: Option<&str>, port: Option<i32>| {
            let desired =
                without_transition_times(&parent_entry("portail", "gw", section, port, same));
            let entries = written(&observed, vec![desired], "now").unwrap();
            entries.last().unwrap()["conditions"][0]["lastTransitionTime"].clone()
        };
        assert_eq!(time_of(None, Some(9090)), p9090);
        assert_eq!(time_of(Some("http"), None), http);
        // The bare ref only exists under another controller: not ours to reuse.
        assert_eq!(time_of(None, None), "now");
    }

    #[test]
    fn a_write_keeps_foreign_entries_and_replaces_ours() {
        let observed = route(vec![
            parent_entry("other-controller", "gw", None, None, "foreign-controller"),
            parent_entry("portail", "other-gw", None, None, "foreign-gateway"),
            parent_entry("portail", "gw", Some("stale-section"), None, "stale"),
        ])
        .observed();
        let fresh = vec![parent_entry("portail", "gw", Some("http"), None, "fresh")];
        assert_eq!(
            reasons(&written(&observed, fresh, "now").unwrap()),
            ["foreign-controller", "foreign-gateway", "fresh"]
        );
    }

    /// An entry is its controller's and its parent's, kind included: a
    /// ListenerSet may share its name with a Gateway.
    #[test]
    fn ownership_is_by_controller_kind_and_name() {
        let sets = [("default".to_string(), "web".to_string())];
        let owner = Owner {
            sets: &sets,
            ..owner()
        };
        let of = |kind, namespace, name| Parent {
            kind,
            namespace,
            name,
        };
        assert!(owner.owns("portail", of("Gateway", "default", "gw")));
        assert!(owner.owns("portail", of("ListenerSet", "default", "web")));
        for other in [
            of("Gateway", "default", "gw2"),
            of("Gateway", "default", "web"),
            of("Gateway", "elsewhere", "gw"),
            of("ListenerSet", "default", "gw"),
            of("Service", "default", "gw"),
        ] {
            assert!(!owner.owns("portail", other), "{other}");
        }
        assert!(!owner.owns("other", of("Gateway", "default", "gw")));
    }

    /// Every kind says what its entries report on; a ref's kind and
    /// namespace default to Gateway and the object's own.
    #[test]
    fn reported_names_the_parents_of_our_entries() {
        let entry = |reference: &str, controller: &str, r: Value| {
            let mut entry = json!({"controllerName": controller, "conditions": []});
            entry[reference] = r;
            entry
        };
        let route = route(vec![
            entry("parentRef", "portail", json!({"name": "gw"})),
            entry(
                "parentRef",
                "portail",
                json!({"kind": "ListenerSet", "name": "web", "namespace": "team"}),
            ),
            entry("parentRef", "other", json!({"name": "theirs"})),
        ]);
        let names: Vec<String> = route.reported("portail").map(|p| p.to_string()).collect();
        assert_eq!(names, ["Gateway default/gw", "ListenerSet team/web"]);

        // The same defaults on the JSON a write reads: the first is the owner's.
        let left = written(&route.observed(), vec![], "now").unwrap();
        let left: Vec<_> = left.iter().map(|e| &e["parentRef"]["name"]).collect();
        assert_eq!(left, ["web", "theirs"]);

        let policy: backend_tls::BackendTlsPolicy = serde_json::from_value(json!({
            "metadata": {"name": "p", "namespace": "apps"},
            "spec": {"targetRefs": [], "validation": {"hostname": "x.test"}},
            "status": {"ancestors": [entry("ancestorRef", "portail", json!({"name": "gw"}))]},
        }))
        .unwrap();
        let names: Vec<String> = policy.reported("portail").map(|p| p.to_string()).collect();
        assert_eq!(names, ["Gateway apps/gw"]);
        assert_eq!(policy.observed().kind(), "BackendTLSPolicy");
    }

    fn rps(generation: Option<i64>) -> RouteParentStatus {
        RouteParentStatus {
            controller_name: "portail".into(),
            parent_kind: "Gateway",
            gateway_name: "gw".into(),
            gateway_namespace: "default".into(),
            section_name: Some("http".into()),
            port: None,
            accepted: true,
            accepted_reason: "Accepted",
            message: "Accepted".into(),
            partially_invalid: None,
            refs_resolved: true,
            refs_reason: "ResolvedRefs",
            refs_message: "All references resolved".into(),
            programmed: true,
            generation,
        }
    }

    /// Written entries read back as current: no PATCH on the echo of our
    /// own write, and none on any later pass while nothing changes.
    #[test]
    fn written_route_parents_read_back_current() {
        let desired = vec![route_parent_entry(&rps(Some(3)))];
        let theirs = parent_entry("other", "gw", None, None, "theirs");
        let observed = route(vec![theirs]).observed();
        let stored = route(written(&observed, desired.clone(), &now()).expect("due")).observed();
        assert_eq!(written(&stored, desired, &now()), None);

        // A spec bump moves observedGeneration: the entry is due again.
        let bumped = vec![route_parent_entry(&rps(Some(4)))];
        assert!(written(&stored, bumped, &now()).is_some());
        // Nothing to say any more: our entry must go, the foreign one stays.
        let stripped = written(&stored, vec![], &now()).unwrap();
        assert_eq!(reasons(&stripped), ["theirs"]);
    }

    #[test]
    fn written_policy_ancestors_read_back_current() {
        let desired = vec![policy_ancestor_entry(
            "portail",
            "gw",
            "default",
            false,
            "Conflicted",
            "older policy wins",
            Some(2),
        )];
        let policy = |entries: Vec<Value>| -> RateLimitPolicy {
            serde_json::from_value(json!({
                "apiVersion": "portail.epheo.eu/v1alpha1", "kind": "RateLimitPolicy",
                "metadata": {"name": "p", "namespace": "default"},
                "spec": {
                    "targetRef": {"group": "", "kind": "Gateway", "name": "gw"},
                    "requestsPerSecond": 1,
                },
                "status": {"ancestors": entries},
            }))
            .unwrap()
        };
        let entries = written(&policy(vec![]).observed(), desired.clone(), &now()).unwrap();
        assert_eq!(written(&policy(entries).observed(), desired, &now()), None);
    }
}
