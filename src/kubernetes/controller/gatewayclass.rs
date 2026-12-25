//! What follows from which Gateways are ours: GatewayClass status
//! (Accepted, observedGeneration, supportedFeatures) on every class naming
//! this controller, and the removal of the status we wrote: on routes and
//! policies for Gateways no longer ours, on ListenerSets for Gateways gone.
//! The leader writes, and only what differs from the store. No finalizer:
//! `gateway-exists-finalizer` is optional in the spec.

use std::sync::Arc;
use std::time::Duration;

use futures::{FutureExt, Stream, StreamExt};
use kube::runtime::reflector::ObjectRef;
use tokio_util::sync::CancellationToken;

use gateway_api::gatewayclasses::GatewayClass;

use super::params;
use super::reconcile::{class_owner, ClassOwner};
use super::{ControllerCtx, ERROR_REQUEUE_SECS, RESYNC_SECS};
use crate::kubernetes::listener_sets::gateway_of;
use crate::kubernetes::status::{self, GatewayCondition, Write};
use crate::kubernetes::status_list::{Observed, Parent, StatusList};
use crate::logging::info;

/// Feeds the class pass: each item of a stream passed through [`Self::on`]
/// wakes it.
#[derive(Clone)]
pub(crate) struct ClassEvents(futures::channel::mpsc::UnboundedSender<()>);

/// The class pass's events and the stream `run` reads them from.
pub(crate) fn class_events() -> (ClassEvents, futures::channel::mpsc::UnboundedReceiver<()>) {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    (ClassEvents(sender), receiver)
}

impl ClassEvents {
    /// Wake the class pass on each change of `value`, until `shutdown`.
    pub(crate) async fn on_change<T>(
        self,
        mut value: tokio::sync::watch::Receiver<T>,
        shutdown: CancellationToken,
    ) {
        loop {
            tokio::select! {
                _ = shutdown.cancelled() => return,
                changed = value.changed() => if changed.is_err() { return },
            }
            let _ = self.0.unbounded_send(());
        }
    }

    /// `stream`, each item of which wakes the class pass.
    pub(crate) fn on<S>(&self, stream: S) -> impl Stream<Item = S::Item> + Send + 'static
    where
        S: Stream + Send + 'static,
    {
        let sender = self.0.clone();
        stream.inspect(move |_| {
            let _ = sender.unbounded_send(());
        })
    }
}

/// Asks the class pass to run: a Gateway left this controller, and the
/// pass removes its entries (retrying a failed removal as its own).
#[derive(Default)]
pub(crate) struct Departures(tokio::sync::Notify);

impl Departures {
    pub(crate) fn wake(&self) {
        // A permit is kept while a pass runs: the next one sees the change.
        self.0.notify_one();
    }

    /// Whether the class pass was woken since last asked.
    #[cfg(test)]
    pub(crate) fn woken(&self) -> bool {
        self.0.notified().now_or_never().is_some()
    }
}

/// Write class status and drop departed Gateways' entries on each item of
/// `changes` (a class or GatewayParameters event), on each departure, once
/// caches synced, on each leadership gained and every [`RESYNC_SECS`],
/// until `shutdown`.
pub(crate) async fn run(
    ctx: Arc<ControllerCtx>,
    changes: impl Stream<Item = ()> + Send,
    shutdown: CancellationToken,
) {
    let mut changes = std::pin::pin!(changes);
    let mut gained = std::pin::pin!(ctx.leader.gained());
    let listings = ctx.synced.clone();
    let mut synced = std::pin::pin!(async move { listings.synced().await });
    let mut was_synced = false;
    // The Gateways' safety net.
    let every = Duration::from_secs(RESYNC_SECS);
    let mut resync = tokio::time::interval_at(tokio::time::Instant::now() + every, every);
    resync.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut retry: Option<tokio::time::Instant> = None;
    loop {
        tokio::select! {
            _ = shutdown.cancelled() => return,
            change = changes.next() => if change.is_none() { return },
            Some(()) = gained.next() => {}
            () = ctx.departures.0.notified() => {}
            () = &mut synced, if !was_synced => was_synced = true,
            _ = resync.tick() => {}
            _ = tokio::time::sleep_until(retry.unwrap_or_else(tokio::time::Instant::now)),
                if retry.is_some() => {}
        }
        // A burst is one pass: the initial list sends a change per class,
        // and a lease taken with the caches synced wakes twice at once.
        loop {
            match changes.next().now_or_never() {
                Some(Some(())) => {}
                Some(None) => return,
                None => break,
            }
        }
        while let Some(Some(())) = gained.next().now_or_never() {}
        if !was_synced && synced.as_mut().now_or_never().is_some() {
            was_synced = true;
        }
        retry = (!pass(&ctx).await)
            .then(|| tokio::time::Instant::now() + Duration::from_secs(ERROR_REQUEUE_SECS));
    }
}

/// One pass over every class of ours and every departed entry. Returns
/// false when a write failed and the pass is due again.
async fn pass(ctx: &ControllerCtx) -> bool {
    // A standby writes nothing; unsynced stores would read a missing
    // GatewayParameters as an invalid one and every Gateway as departed.
    if !ctx.leader.is_leader() || !ctx.synced.is_synced() {
        return true;
    }
    let mut ok = true;
    for class in ctx.cache.gateway_classes.state() {
        if class.spec.controller_name != ctx.controller_name
            || class.metadata.deletion_timestamp.is_some()
        {
            continue;
        }
        let accepted = accepted(ctx, &class);
        let desired = status::desired_class_status(&class, &accepted, *ctx.isolated.borrow());
        ok &= status::write_class_status(&ctx.client, &class, desired).await != Write::Failed;
    }
    // A route event maps to served Gateways only: no other pass retries a
    // removal refused on a stale read.
    ok &= remove_departed(ctx).await;
    ok
}

/// Accepted, or InvalidParameters when the class's parameters cannot be
/// used: the same verdict its Gateways get.
fn accepted(ctx: &ControllerCtx, class: &GatewayClass) -> GatewayCondition {
    match params::check_class(ctx, class) {
        Ok(()) => GatewayCondition::ok("Accepted", "GatewayClass accepted by portail controller"),
        Err(why) => GatewayCondition {
            ok: false,
            reason: "InvalidParameters".into(),
            message: why,
        },
    }
}

/// Whether what `parent` names is served by no Gateway of ours any more: a
/// Gateway gone from the store or whose class names another controller, a
/// ListenerSet gone or naming such a one. No pass of such a Gateway removes
/// our entries: deletion runs none, and a pass of another controller's
/// Gateway writes nothing. A missing class keeps them, as it keeps the
/// Gateway served.
fn is_gone(ctx: &ControllerCtx, classes: &[Arc<GatewayClass>], parent: Parent<'_>) -> bool {
    let gateway_gone = |(ns, name): (&str, &str)| {
        let gateway = ctx.cache.gateways.get(&ObjectRef::new(name).within(ns));
        gateway.is_none_or(|gw| {
            class_owner(classes, &gw.spec.gateway_class_name, &ctx.controller_name)
                == ClassOwner::Other
        })
    };
    match parent.kind {
        "Gateway" => gateway_gone((parent.namespace, parent.name)),
        "ListenerSet" => {
            let set = ctx.cache.listener_sets.get(parent.namespace, parent.name);
            set.is_none_or(|set| gateway_of(&set).is_none_or(gateway_gone))
        }
        _ => false,
    }
}

/// Remove what this controller wrote for departed Gateways and ListenerSets:
/// its route parents and policy ancestors, and the status of sets left
/// without a Gateway. Returns false when a write failed.
async fn remove_departed(ctx: &ControllerCtx) -> bool {
    let classes = ctx.cache.gateway_classes.state();
    let gone = |parent: Parent<'_>| is_gone(ctx, &classes, parent);
    let cache = &ctx.cache;
    let mut departed = Vec::new();
    collect(ctx, cache.http_routes.state(), gone, &mut departed);
    collect(ctx, cache.grpc_routes.state(), gone, &mut departed);
    collect(ctx, cache.tcp_routes.state(), gone, &mut departed);
    collect(ctx, cache.tls_routes.state(), gone, &mut departed);
    collect(ctx, cache.udp_routes.state(), gone, &mut departed);
    collect(ctx, cache.rate_limit_policies.state(), gone, &mut departed);
    let backend_tls = cache.backend_tls_policies.all_unrecorded();
    collect(ctx, backend_tls, gone, &mut departed);

    let mut ok = true;
    for (observed, parents) in departed {
        let write = observed
            .remove(&ctx.client, &ctx.controller_name, gone)
            .await;
        if write == Write::Patched {
            let (kind, ns, name) = observed.identity();
            info!(
                "{} {}/{}: removed our status for departed {}",
                kind, ns, name, parents
            );
        }
        ok &= write != Write::Failed;
    }
    for set in cache.listener_sets.all_unrecorded() {
        // Only when there is no Gateway: one of another class may be another
        // install's of this controller, whose status looks like ours.
        let orphan = gateway_of(&set).is_none_or(|(ns, name)| {
            cache
                .gateways
                .get(&ObjectRef::new(name).within(ns))
                .is_none()
        });
        if orphan && status::holds_our_status(&set) {
            let write = status::release_listener_set_status(&ctx.client, &set).await;
            ok &= write != Write::Failed;
        }
    }
    ok
}

/// The objects holding our entries for what is `gone`, each with its names.
fn collect<K: StatusList>(
    ctx: &ControllerCtx,
    objects: Vec<Arc<K>>,
    gone: impl Fn(Parent<'_>) -> bool,
    out: &mut Vec<(Observed, String)>,
) {
    for object in objects {
        let mut parents: Vec<String> = object
            .reported(&ctx.controller_name)
            .filter(|parent| gone(*parent))
            .map(|parent| parent.to_string())
            .collect();
        parents.sort();
        parents.dedup();
        if !parents.is_empty() {
            out.push((object.observed(), parents.join(", ")));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::testkit::{self, apply, Pipeline, Recorded, CONTROLLER};
    use super::*;
    use crate::kubernetes::crds::GatewayParameters;
    use crate::kubernetes::naming::FIELD_MANAGER;
    use gateway_api::experimental::httproutes::v1::HttpRoute;
    use kube::runtime::watcher;
    use serde_json::{json, Value};

    const CLASSES: &str = "/apis/gateway.networking.k8s.io/v1/gatewayclasses";
    const ROUTE_R: &str = "/apis/gateway.networking.k8s.io/v1/namespaces/default/httproutes/r";

    /// A Pipeline whose class `portail` has a uid, and whose apiserver
    /// answers class writes at resourceVersion 8.
    fn pipeline() -> Pipeline {
        let mut p = Pipeline::new();
        apply(&mut p.cluster.gateway_classes, class("portail", CONTROLLER));
        p.api.reply_to(
            CLASSES,
            200,
            json!({
                "apiVersion": "gateway.networking.k8s.io/v1",
                "kind": "GatewayClass",
                "metadata": {"name": "portail", "resourceVersion": "8"},
                "spec": {"controllerName": CONTROLLER},
            }),
        );
        p
    }

    fn class(name: &str, controller: &str) -> GatewayClass {
        let mut class = testkit::gateway_class(name, controller);
        class.metadata.uid = Some(format!("{name}-uid"));
        class.metadata.resource_version = Some("7".into());
        class
    }

    fn class_writes(p: &Pipeline) -> Vec<Recorded> {
        p.api
            .requests()
            .into_iter()
            .filter(|r| r.path.starts_with(CLASSES))
            .collect()
    }

    /// The server-side apply of a class's conditions; the merge patch of
    /// its features list carries no apiVersion and no force.
    fn is_apply(write: &Recorded) -> bool {
        write.path.contains("force=true")
    }

    fn feature_list(status: &Value) -> Vec<&str> {
        status["supportedFeatures"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["name"].as_str().unwrap())
            .collect()
    }

    /// The class loop over `p`, until the token is cancelled, past its
    /// first pass (the caches are synced): the class written.
    async fn start(p: &Pipeline) -> (CancellationToken, tokio::task::JoinHandle<()>) {
        let shutdown = CancellationToken::new();
        let task = tokio::spawn(run(
            p.ctx.clone(),
            futures::stream::pending(),
            shutdown.clone(),
        ));
        for _ in 0..1000 {
            if class_writes(p).len() == 2 {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert_eq!(class_writes(p).len(), 2, "the first pass");
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        (shutdown, task)
    }

    /// Our class only: Accepted at its generation applied by our field
    /// manager on the uid and resourceVersion read, to the status alone (no
    /// finalizer); the features, sorted, replace the list on the
    /// resourceVersion the apply left. The echo is not written again.
    #[tokio::test]
    async fn a_class_of_ours_is_accepted_once() {
        let mut p = pipeline();
        apply(
            &mut p.cluster.gateway_classes,
            class("other", "example.com/other"),
        );
        assert!(pass(&p.ctx).await);

        let writes = class_writes(&p);
        assert_eq!(writes.len(), 2, "{writes:?}");
        let (applied, features) = (&writes[0], &writes[1]);
        assert!(is_apply(applied), "{}", applied.path);
        assert!(applied
            .path
            .starts_with(&format!("{CLASSES}/portail/status?")));
        assert!(applied.path.contains("fieldManager=portail-controller"));
        assert_eq!(applied.body["metadata"]["uid"], "portail-uid");
        assert_eq!(applied.body["metadata"]["resourceVersion"], "7");
        assert!(applied.body["metadata"].get("finalizers").is_none());
        assert!(applied.body["status"].get("supportedFeatures").is_none());
        let accepted = &applied.body["status"]["conditions"][0];
        assert_eq!(accepted["type"], "Accepted");
        assert_eq!(accepted["status"], "True");
        assert_eq!(accepted["observedGeneration"], 1);

        assert!(!is_apply(features), "{}", features.path);
        assert!(features
            .path
            .starts_with(&format!("{CLASSES}/portail/status?")));
        assert!(features.body.get("apiVersion").is_none());
        assert_eq!(features.body["metadata"]["resourceVersion"], "8");
        let listed = feature_list(&features.body["status"]);
        let mut sorted = listed.clone();
        sorted.sort_unstable();
        assert_eq!(listed, sorted);
        assert!(listed.contains(&"HTTPRoute"));

        let mut stored = class("portail", CONTROLLER);
        let mut status = applied.body["status"].clone();
        status["supportedFeatures"] = features.body["status"]["supportedFeatures"].clone();
        stored.status = Some(serde_json::from_value(status).unwrap());
        apply(&mut p.cluster.gateway_classes, stored.clone());
        p.api.clear();
        assert!(pass(&p.ctx).await);
        assert!(class_writes(&p).is_empty(), "echo of our own write");

        stored.metadata.generation = Some(2);
        apply(&mut p.cluster.gateway_classes, stored);
        assert!(pass(&p.ctx).await);
        let bumped = p.api.status_patch("gatewayclasses", "portail").unwrap();
        assert_eq!(bumped["status"]["conditions"][0]["observedGeneration"], 2);
    }

    /// A class says whether one namespace may delay another Gateway's
    /// configuration: isolated only while sync tokens are verified locally.
    #[test]
    fn a_class_says_whether_gateways_are_isolated() {
        for isolated in [true, false] {
            let desired = status::desired_class_status(
                &class("portail", CONTROLLER),
                &GatewayCondition::ok("Accepted", "GatewayClass accepted by portail controller"),
                isolated,
            );
            let condition = desired["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["type"] == status::GATEWAYS_ISOLATED)
                .expect("the condition");
            assert_eq!(condition["status"], if isolated { "True" } else { "False" });
        }
    }

    /// A list an older writer froze keeps a feature dropped since; an
    /// apply would leave that entry, its owner's, and be sent again on
    /// every pass. The list is replaced whole, the conditions left alone.
    #[tokio::test]
    async fn a_frozen_feature_list_is_replaced_whole() {
        let mut p = pipeline();
        let desired = status::desired_class_status(
            &class("portail", CONTROLLER),
            &GatewayCondition::ok("Accepted", "GatewayClass accepted by portail controller"),
            false,
        );
        let mut frozen = desired.clone();
        for condition in frozen["conditions"].as_array_mut().unwrap() {
            condition["lastTransitionTime"] = json!("2026-03-01T00:00:00Z");
        }
        frozen["supportedFeatures"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": "GatewayStaticAddresses"}));
        let mut stored = class("portail", CONTROLLER);
        stored.status = Some(serde_json::from_value(frozen).unwrap());
        apply(&mut p.cluster.gateway_classes, stored);

        assert!(pass(&p.ctx).await);
        let writes = class_writes(&p);
        assert_eq!(writes.len(), 1, "{writes:?}");
        assert!(!is_apply(&writes[0]));
        assert_eq!(writes[0].body["metadata"]["resourceVersion"], "7");
        assert_eq!(
            writes[0].body["status"]["supportedFeatures"],
            desired["supportedFeatures"]
        );
        assert!(writes[0].body["status"].get("conditions").is_none());
    }

    fn parameters(name: &str) -> GatewayParameters {
        let mut params = GatewayParameters::new(name, Default::default());
        params.metadata.namespace = Some("portail-system".into());
        params
    }

    fn with_ref(group: &str, kind: &str, namespace: Option<&str>) -> GatewayClass {
        naming(group, kind, namespace, "public")
    }

    fn naming(group: &str, kind: &str, namespace: Option<&str>, name: &str) -> GatewayClass {
        let mut class = class("portail", CONTROLLER);
        class.spec.parameters_ref = Some(gateway_api::gatewayclasses::GatewayClassParametersRef {
            group: group.into(),
            kind: kind.into(),
            name: name.into(),
            namespace: namespace.map(Into::into),
        });
        class
    }

    /// Parameters named but not usable, by reference or by content:
    /// InvalidParameters, with why, as their Gateways get it.
    #[tokio::test]
    async fn class_parameters_that_cannot_be_used_are_invalid() {
        let mut p = Pipeline::new();
        apply(&mut p.cluster.parameters, parameters("public"));
        let mut static_ips = parameters("static-ips");
        static_ips.spec =
            serde_yaml::from_str("replicas: 2\nnetworks: [{name: br-ex, ips: [172.16.87.21/24]}]")
                .unwrap();
        apply(&mut p.cluster.parameters, static_ips);
        let mut no_replicas = parameters("no-replicas");
        no_replicas.spec = serde_yaml::from_str("replicas: 0").unwrap();
        apply(&mut p.cluster.parameters, no_replicas);
        let group = "portail.epheo.eu";
        let kind = "GatewayParameters";
        let ns = Some("portail-system");

        assert!(accepted(&p.ctx, &class("portail", CONTROLLER)).ok);
        assert!(accepted(&p.ctx, &with_ref(group, kind, ns)).ok);
        for (class, why) in [
            (with_ref("example.com", "Config", ns), "not a Config"),
            (with_ref(group, kind, None), "needs a namespace"),
            (with_ref(group, kind, Some("elsewhere")), "not found"),
            (naming(group, kind, ns, "static-ips"), "need replicas 1"),
            (naming(group, kind, ns, "no-replicas"), "at least 1"),
        ] {
            let condition = accepted(&p.ctx, &class);
            assert!(!condition.ok, "{why}");
            assert_eq!(condition.reason, "InvalidParameters");
            assert!(condition.message.contains(why), "{}", condition.message);
        }
    }

    /// The first PATCH to `plural/name` once one is sent.
    async fn eventually(p: &Pipeline, plural: &str, name: &str) -> Value {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                if let Some(patch) = p.api.status_patches(plural, name).into_iter().next() {
                    return patch;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("no write to {plural}/{name}"))
    }

    /// Nothing is written while a kind has not listed; its listing wakes
    /// the pass.
    #[tokio::test]
    async fn the_caches_syncing_wakes_the_class_pass() {
        let p = pipeline();
        let routes = p.ctx.synced.track("HTTPRoute", false);
        let (events, changes) = class_events();
        let shutdown = CancellationToken::new();
        let task = tokio::spawn(run(p.ctx.clone(), changes, shutdown.clone()));
        let mut classes = events.on(futures::stream::iter([()]));
        assert!(classes.next().await.is_some());
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
        assert!(
            class_writes(&p).is_empty(),
            "written before the caches synced"
        );

        routes.observe::<HttpRoute>(&Ok(watcher::Event::InitDone));
        let written = eventually(&p, "gatewayclasses", "portail").await;
        assert_eq!(written["status"]["conditions"][0]["status"], "True");
        shutdown.cancel();
        task.await.unwrap();
    }

    /// A class seen before its GatewayParameters is judged again when they
    /// come. Only class events woke the pass: the class stayed
    /// InvalidParameters until the resync.
    #[tokio::test]
    async fn a_parameters_event_judges_the_class_again() {
        let mut p = pipeline();
        apply(
            &mut p.cluster.gateway_classes,
            with_ref(
                "portail.epheo.eu",
                "GatewayParameters",
                Some("portail-system"),
            ),
        );
        let (events, changes) = class_events();
        let shutdown = CancellationToken::new();
        let task = tokio::spawn(run(p.ctx.clone(), changes, shutdown.clone()));
        let mut classes = events.on(futures::stream::iter([()]));
        classes.next().await;
        let first = eventually(&p, "gatewayclasses", "portail").await;
        assert_eq!(
            first["status"]["conditions"][0]["reason"],
            "InvalidParameters"
        );

        let mut stored = with_ref(
            "portail.epheo.eu",
            "GatewayParameters",
            Some("portail-system"),
        );
        stored.status = Some(serde_json::from_value(first["status"].clone()).unwrap());
        apply(&mut p.cluster.gateway_classes, stored);
        apply(&mut p.cluster.parameters, parameters("public"));
        p.api.clear();
        let mut params = events.on(futures::stream::iter([parameters("public")]));
        params.next().await;
        let judged = eventually(&p, "gatewayclasses", "portail").await;
        assert_eq!(judged["status"]["conditions"][0]["reason"], "Accepted");
        shutdown.cancel();
        task.await.unwrap();
    }

    /// A route whose status holds our entries for `gateways`, a foreign
    /// controller's for the first, and that targets `target`.
    fn route_reporting(target: &str, gateways: &[&str]) -> HttpRoute {
        let mut entries: Vec<Value> = gateways
            .iter()
            .map(|gw| testkit::status_entry(CONTROLLER, gw, "parentRef"))
            .collect();
        entries.push(testkit::status_entry(
            "example.com/other",
            gateways[0],
            "parentRef",
        ));
        let mut route = testkit::http_route("r", &[target], 1);
        route.status = Some(serde_json::from_value(json!({ "parents": entries })).unwrap());
        route
    }

    fn parent_names(patch: &Value) -> Vec<(String, String)> {
        patch["status"]["parents"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| {
                (
                    e["controllerName"].as_str().unwrap().to_string(),
                    e["parentRef"]["name"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }

    /// Our class turning to another controller makes its Gateways
    /// someone else's: our entries for them go.
    #[tokio::test]
    async fn a_class_turned_foreign_drops_our_entries() {
        let mut p = pipeline();
        apply(&mut p.cluster.gateways, testkit::gateway("gw", 1));
        apply(&mut p.cluster.http_routes, route_reporting("gw", &["gw"]));
        apply(
            &mut p.cluster.gateway_classes,
            class("portail", "example.com/other"),
        );

        assert!(pass(&p.ctx).await);
        let route = p.api.status_patch("httproutes", "r").unwrap();
        assert_eq!(
            parent_names(&route),
            [("example.com/other".to_string(), "gw".to_string())]
        );
        assert!(class_writes(&p).is_empty(), "not our class any more");
    }

    /// Deleting a Gateway removes our route parent and policy ancestor
    /// entries naming it; another controller's entries and ours for a live
    /// Gateway stay. They stayed forever: deletion runs no pass.
    #[tokio::test]
    async fn a_deleted_gateway_loses_our_entries() {
        let mut p = pipeline();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(&mut p.cluster.gateways, testkit::gateway("gw2", 1));
        apply(
            &mut p.cluster.http_routes,
            route_reporting("gw2", &["gw", "gw2"]),
        );
        let mut policy = testkit::rate_limit_policy("p", "other-gw");
        policy.status = Some(
            serde_json::from_value(json!({ "ancestors": [
                testkit::status_entry(CONTROLLER, "gw", "ancestorRef"),
            ]}))
            .unwrap(),
        );
        apply(&mut p.cluster.policies, policy);
        let (shutdown, task) = start(&p).await;

        p.delete(&gw).await;
        let route = eventually(&p, "httproutes", "r").await;
        assert_eq!(
            parent_names(&route),
            [
                (CONTROLLER.to_string(), "gw2".to_string()),
                ("example.com/other".to_string(), "gw".to_string()),
            ]
        );
        assert_eq!(route["metadata"]["resourceVersion"], "1");
        let policy = eventually(&p, "ratelimitpolicies", "p").await;
        assert_eq!(policy["status"]["ancestors"], json!([]));
        shutdown.cancel();
        task.await.unwrap();
    }

    /// ListenerSet `name` of `gateway`, its status written by `manager`.
    fn listener_set(
        name: &str,
        gateway: &str,
        manager: &str,
    ) -> gateway_api::listenersets::ListenerSet {
        serde_json::from_value(json!({
            "metadata": {
                "name": name, "namespace": "default", "uid": format!("{name}-uid"),
                "resourceVersion": "4",
                "managedFields": [
                    {"manager": "kubectl", "operation": "Apply"},
                    {"manager": manager, "operation": "Apply", "subresource": "status"},
                ],
            },
            "spec": {
                "parentRef": {"name": gateway},
                "listeners": [{"name": "extra", "port": 8081, "protocol": "HTTP"}],
            },
        }))
        .unwrap()
    }

    /// A set of ours whose parentRef no longer names a Gateway: `gw` exists.
    fn naming_a_service(name: &str) -> gateway_api::listenersets::ListenerSet {
        let mut set = listener_set(name, "gw", FIELD_MANAGER);
        set.spec.parent_ref.kind = Some("Service".into());
        set
    }

    /// A route named `name` with our entry for ListenerSet `set`.
    fn route_on_set(name: &str, set: &str) -> HttpRoute {
        let mut entry = testkit::status_entry(CONTROLLER, set, "parentRef");
        entry["parentRef"]["kind"] = json!("ListenerSet");
        let mut route = testkit::http_route(name, &[], 1);
        route.status = Some(serde_json::from_value(json!({ "parents": [entry] })).unwrap());
        route
    }

    /// A route's entry for a ListenerSet lives as long as the set has a
    /// Gateway of ours. The set's name was read as a Gateway's: every class
    /// pass removed the entry of a live one.
    #[tokio::test]
    async fn a_route_keeps_its_entry_for_a_live_listener_set_only() {
        let mut p = pipeline();
        apply(&mut p.cluster.gateways, testkit::gateway("gw", 1));
        let sets = &mut p.cluster.listener_sets;
        apply(sets, listener_set("live", "gw", FIELD_MANAGER));
        apply(
            sets,
            listener_set("orphan", "deleted-gw", "example.com/other"),
        );
        apply(sets, naming_a_service("elsewhere"));
        for set in ["live", "orphan", "elsewhere", "deleted"] {
            apply(&mut p.cluster.http_routes, route_on_set(set, set));
        }

        assert!(pass(&p.ctx).await);
        assert_eq!(p.api.status_patch("httproutes", "live"), None);
        for set in ["orphan", "elsewhere", "deleted"] {
            let patch = p.api.status_patch("httproutes", set).expect(set);
            assert_eq!(patch["status"]["parents"], json!([]));
        }
    }

    /// A set left without a Gateway loses the status we wrote: it said
    /// Programmed for good. Another controller's status stays, and so does one
    /// under our manager on a Gateway of another class: another install of
    /// this controller, under its own name, serves it.
    #[tokio::test]
    async fn an_orphaned_listener_set_loses_our_status() {
        let mut p = pipeline();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let mut foreign = testkit::gateway("foreign", 1);
        foreign.spec.gateway_class_name = "other".into();
        apply(&mut p.cluster.gateways, foreign);
        apply(
            &mut p.cluster.gateway_classes,
            class("other", "example.com/other"),
        );
        let sets = &mut p.cluster.listener_sets;
        apply(sets, listener_set("web", "gw", FIELD_MANAGER));
        apply(sets, listener_set("installs", "foreign", FIELD_MANAGER));
        apply(sets, listener_set("theirs", "gw", "example.com/other"));
        apply(sets, naming_a_service("elsewhere"));
        let writes = |p: &Pipeline, set: &str| p.api.status_patches("listenersets", set);

        assert!(pass(&p.ctx).await);
        assert!(writes(&p, "web").is_empty());
        assert_eq!(writes(&p, "elsewhere").len(), 1);
        assert!(writes(&p, "installs").is_empty());

        p.cluster
            .gateways
            .apply_watcher_event(&watcher::Event::Delete(gw));
        p.api.clear();
        assert!(pass(&p.ctx).await);
        let released = writes(&p, "web");
        assert_eq!(released.len(), 1);
        assert_eq!(released[0].get("status"), None, "{}", released[0]);
        assert_eq!(released[0]["metadata"]["uid"], "web-uid");
        assert_eq!(released[0]["metadata"]["resourceVersion"], "4");
        assert!(writes(&p, "theirs").is_empty());
        assert!(writes(&p, "installs").is_empty());
    }

    /// A BackendTLSPolicy's entry for a deleted Gateway goes as a route's
    /// does: no pass removed it.
    #[tokio::test]
    async fn a_deleted_gateway_loses_our_backend_tls_entries() {
        let mut p = pipeline();
        let policy = json!({
            "metadata": {"name": "p", "namespace": "default", "resourceVersion": "1"},
            "spec": {"targetRefs": [], "validation": {"hostname": "x.test"}},
            "status": {"ancestors": [
                testkit::status_entry(CONTROLLER, "gw", "ancestorRef"),
                testkit::status_entry("example.com/other", "gw", "ancestorRef"),
            ]},
        });
        let policy = serde_json::from_value(policy).unwrap();
        apply(&mut p.cluster.backend_tls_policies, policy);

        assert!(pass(&p.ctx).await);
        let patch = p.api.status_patch("backendtlspolicies", "p").unwrap();
        let left = patch["status"]["ancestors"].as_array().unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0]["controllerName"], "example.com/other");
    }

    /// A removal refused on a stale read (409) is retried within the
    /// class pass's retry, not at the next resync ten minutes on.
    #[tokio::test]
    async fn a_refused_removal_is_retried_soon() {
        let mut p = pipeline();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(&mut p.cluster.http_routes, route_reporting("gw", &["gw"]));
        p.api.reply_to(
            ROUTE_R,
            409,
            json!({
                "kind": "Status", "apiVersion": "v1", "status": "Failure",
                "reason": "Conflict", "code": 409, "message": "object was modified",
            }),
        );
        tokio::time::pause();
        let (shutdown, task) = start(&p).await;
        // The store's delete and the controller's forget, without the
        // data plane's clear: the paused clock would run on while it waits.
        p.cluster
            .gateways
            .apply_watcher_event(&watcher::Event::Delete(gw));
        super::super::reconcile::forget_deleted_gateways(&p.ctx);
        let attempts = |p: &Pipeline| p.api.status_patches("httproutes", "r").len();
        for _ in 0..1000 {
            if attempts(&p) > 0 {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert_eq!(attempts(&p), 1, "refused");
        // The pass ends and sets its retry from the clock as it is now.
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }

        p.api.reply_to(
            ROUTE_R,
            200,
            json!({
                "apiVersion": "gateway.networking.k8s.io/v1", "kind": "HTTPRoute",
                "metadata": {"name": "r", "namespace": "default"}, "spec": {},
            }),
        );
        // Past the retry: timers round up to the millisecond.
        tokio::time::advance(Duration::from_secs(ERROR_REQUEUE_SECS + 1)).await;
        for _ in 0..1000 {
            if attempts(&p) > 1 {
                break;
            }
            tokio::task::yield_now().await;
        }
        assert_eq!(attempts(&p), 2, "retried");
        shutdown.cancel();
        task.await.unwrap();
    }

    /// A Gateway moving to another controller's class drops our entries
    /// once the pass that stops serving it wakes the class pass.
    #[tokio::test]
    async fn a_gateway_moved_to_a_foreign_class_drops_our_entries() {
        let mut p = pipeline();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        apply(
            &mut p.cluster.gateway_classes,
            class("other", "example.com/other"),
        );
        apply(&mut p.cluster.http_routes, route_reporting("gw", &["gw"]));
        let mut moved = gw;
        moved.spec.gateway_class_name = "other".into();
        apply(&mut p.cluster.gateways, moved.clone());
        let (shutdown, task) = start(&p).await;

        p.api.clear();
        p.pass(&moved).await.unwrap();
        assert!(p.served(&moved).is_none());
        let route = eventually(&p, "httproutes", "r").await;
        assert_eq!(
            parent_names(&route),
            [("example.com/other".to_string(), "gw".to_string())]
        );
        shutdown.cancel();
        task.await.unwrap();
    }

    /// A missing class takes nothing away, our entries included; unsynced
    /// stores remove nothing either.
    #[tokio::test]
    async fn a_missing_class_or_unsynced_stores_keep_our_entries() {
        let mut p = pipeline();
        apply(&mut p.cluster.gateways, testkit::gateway("gw", 1));
        apply(&mut p.cluster.http_routes, route_reporting("gw", &["gw"]));
        p.cluster
            .gateway_classes
            .apply_watcher_event(&watcher::Event::Delete(class("portail", CONTROLLER)));
        assert!(pass(&p.ctx).await);
        assert!(p.api.requests().is_empty(), "{:?}", p.api.requests());

        let _unlisted = p.ctx.synced.track("HTTPRoute", false);
        p.cluster
            .gateways
            .apply_watcher_event(&watcher::Event::Delete(testkit::gateway("gw", 1)));
        assert!(pass(&p.ctx).await);
        assert!(p.api.requests().is_empty(), "{:?}", p.api.requests());
    }
}
