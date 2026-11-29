//! A ListenerSet's status: what its Gateway's pass made of it. Its
//! listeners' entries are the merged Gateway's, as the Gateway's own are
//! computed, under the names the set gave them.

use serde_json::{json, Value};

use gateway_api::listenersets::ListenerSet;
use kube::ResourceExt;

use crate::kubernetes::listener_sets::owner;
use crate::kubernetes::status::condition;

/// `set`'s status, without timestamps. `merged_listeners` are the merged
/// Gateway's listener entries; the set's are taken from them.
pub(super) fn desired(
    set: &ListenerSet,
    admitted: bool,
    gateway_accepted: bool,
    gateway_programmed: bool,
    merged_listeners: &[Value],
) -> Value {
    let generation = set.metadata.generation;
    let status = |accepted: (bool, &str, &str), programmed: (bool, &str, &str), listeners| {
        json!({
            "conditions": [
                condition("Accepted", accepted.0, accepted.1, accepted.2, generation),
                condition("Programmed", programmed.0, programmed.1, programmed.2, generation),
            ],
            "listeners": listeners,
        })
    };
    if !admitted {
        let why = "The Gateway's allowedListeners does not admit this ListenerSet";
        return status(
            (false, "NotAllowed", why),
            (false, "NotAllowed", why),
            Vec::<Value>::new(),
        );
    }
    let (ns, name) = (set.namespace().unwrap_or_default(), set.name_any());
    let listeners: Vec<Value> = merged_listeners
        .iter()
        .filter_map(|entry| {
            let owned = owner(entry["name"].as_str()?)?;
            (owned.namespace == ns && owned.set == name).then_some((owned.listener, entry))
        })
        .map(|(listener, entry)| {
            let mut entry = entry.clone();
            entry["name"] = json!(listener);
            // The set's generation, not the Gateway's: the set's spec is
            // what these conditions saw.
            for c in entry["conditions"].as_array_mut().into_iter().flatten() {
                c["observedGeneration"] = json!(generation);
            }
            entry
        })
        .collect();
    if !gateway_accepted {
        let why = "The parent Gateway is not accepted";
        return status(
            (false, "ParentNotAccepted", why),
            (false, "ParentNotProgrammed", why),
            listeners,
        );
    }
    let is = |entry: &Value, cond: &str| {
        entry["conditions"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|c| c["type"] == cond && c["status"] == "True")
    };
    // Valid: accepted, its references resolved (ListenerSetReferenceGrant).
    let accepted: Vec<&Value> = listeners
        .iter()
        .filter(|l| is(l, "Accepted") && is(l, "ResolvedRefs"))
        .collect();
    if accepted.is_empty() {
        let why = "No listener of this ListenerSet is valid";
        return status(
            (false, "ListenersNotValid", why),
            (false, "ListenersNotValid", why),
            listeners,
        );
    }
    let programmed = if !gateway_programmed {
        (
            false,
            "ParentNotProgrammed",
            "The parent Gateway is not programmed",
        )
    } else if accepted.iter().all(|l| is(l, "Programmed")) {
        (true, "Programmed", "ListenerSet programmed")
    } else {
        (false, "Pending", "Listeners not yet programmed")
    };
    status(
        (true, "Accepted", "ListenerSet accepted"),
        programmed,
        listeners,
    )
}

/// Whether `desired` says the set is attached: Accepted=True (Gateway
/// status.attachedListenerSets counts them).
pub(super) fn attached(desired: &Value) -> bool {
    desired["conditions"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|c| c["type"] == "Accepted" && c["status"] == "True")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set() -> ListenerSet {
        serde_json::from_value(json!({
            "metadata": {"name": "web", "namespace": "team", "generation": 3},
            "spec": {"parentRef": {"name": "gw", "namespace": "infra"}, "listeners": []},
        }))
        .unwrap()
    }

    fn entry(name: &str, accepted: bool, programmed: bool) -> Value {
        let flag = |b: bool| if b { "True" } else { "False" };
        json!({
            "name": name, "attachedRoutes": 0, "supportedKinds": [],
            "conditions": [
                {"type": "Accepted", "status": flag(accepted), "reason": "x", "observedGeneration": 1},
                {"type": "Programmed", "status": flag(programmed), "reason": "x", "observedGeneration": 1},
                {"type": "ResolvedRefs", "status": "True", "reason": "x", "observedGeneration": 1},
            ],
        })
    }

    fn cond<'a>(status: &'a Value, kind: &str) -> (&'a Value, &'a Value) {
        let c = status["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["type"] == kind)
            .unwrap();
        (&c["status"], &c["reason"])
    }

    /// The set's listeners, under their own names and its generation; the
    /// Gateway's and other sets' are not its.
    #[test]
    fn a_set_takes_its_own_listener_entries() {
        let merged = [
            entry("http", true, true),
            entry("ls/team/web/a", true, true),
            entry("ls/team/web/b", false, false),
            entry("ls/team/other/a", true, true),
        ];
        let status = desired(&set(), true, true, true, &merged);
        let names: Vec<_> = status["listeners"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].clone())
            .collect();
        assert_eq!(names, ["a", "b"]);
        assert_eq!(
            status["listeners"][0]["conditions"][0]["observedGeneration"],
            3
        );
        assert_eq!(
            cond(&status, "Accepted"),
            (&json!("True"), &json!("Accepted"))
        );
        assert_eq!(
            cond(&status, "Programmed"),
            (&json!("True"), &json!("Programmed"))
        );
        assert!(attached(&status));
    }

    /// Not admitted, no listener valid, a parent not accepted: each says
    /// so, and only an accepted set counts as attached.
    #[test]
    fn a_set_says_why_it_is_not_attached() {
        let not_admitted = desired(&set(), false, true, true, &[]);
        assert_eq!(
            cond(&not_admitted, "Accepted"),
            (&json!("False"), &json!("NotAllowed"))
        );
        assert_eq!(
            cond(&not_admitted, "Programmed"),
            (&json!("False"), &json!("NotAllowed"))
        );
        assert!(!attached(&not_admitted));

        let invalid = desired(
            &set(),
            true,
            true,
            true,
            &[entry("ls/team/web/a", false, false)],
        );
        assert_eq!(
            cond(&invalid, "Accepted"),
            (&json!("False"), &json!("ListenersNotValid"))
        );

        let orphan = desired(
            &set(),
            true,
            false,
            false,
            &[entry("ls/team/web/a", true, false)],
        );
        assert_eq!(
            cond(&orphan, "Accepted"),
            (&json!("False"), &json!("ParentNotAccepted"))
        );
    }
}
