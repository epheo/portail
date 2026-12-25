//! Reflector/watch plumbing: store+stream construction (plain and
//! optional-CRD), the initial-list bookkeeping the caches-synced signal
//! reads, and the secondary-resource → Gateway mappers.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures::StreamExt;
use k8s_openapi::api::core::v1::Secret;
use kube::api::Api;
use kube::runtime::reflector::{ObjectRef, Store};
use kube::runtime::watcher;
use kube::runtime::{reflector, WatchStreamExt};
use kube::Client;

use gateway_api::gateways::Gateway;
use gateway_api::listenersets::ListenerSet;

use crate::kubernetes::crds::RateLimitPolicy;
use crate::kubernetes::listener_sets::gateway_of;
use crate::kubernetes::parent_ref::ParentRefAccess;
use crate::kubernetes::status::is_our_status;
use crate::kubernetes::status_list::{Parent, StatusList};
use crate::logging::{info, warn};

/// Every watched kind's initial list: done, or what holds it. Nothing is
/// published before every kind listed: a translation would miss the
/// objects of one not listed yet.
#[derive(Clone, Default)]
pub(super) struct Listings(Arc<ListingsInner>);

#[derive(Default)]
struct ListingsInner {
    kinds: Mutex<BTreeMap<String, Listing>>,
    changed: tokio::sync::Notify,
    /// Wakes every [`Listings::synced`] waiter on each change; `changed`
    /// keeps its one waiter's permit.
    any_change: tokio::sync::Notify,
}

struct Listing {
    /// A refused list (404, 403) counts as listed, empty: the kind is a CRD
    /// a cluster may lack or not grant, and every Gateway would wait on it.
    optional: bool,
    listed: bool,
    /// The last error while not listed.
    cause: Option<String>,
}

impl Listings {
    fn kinds(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Listing>> {
        self.0.kinds.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Follow `kind`'s initial list.
    pub(super) fn track(&self, kind: &str, optional: bool) -> ListTracker {
        self.kinds().insert(
            kind.to_string(),
            Listing {
                optional,
                listed: false,
                cause: None,
            },
        );
        ListTracker {
            listings: self.clone(),
            kind: kind.to_string(),
        }
    }

    /// Every tracked kind listed.
    pub(super) fn is_synced(&self) -> bool {
        self.kinds().values().all(|l| l.listed)
    }

    /// The kinds not listed yet, each with what holds it.
    pub(super) fn unlisted(&self) -> Vec<(String, String)> {
        self.kinds()
            .iter()
            .filter(|(_, l)| !l.listed)
            .map(|(kind, l)| {
                let cause = l.cause.as_deref().unwrap_or("not listed yet");
                (kind.clone(), cause.to_string())
            })
            .collect()
    }

    /// Wakes after a change to any kind.
    pub(super) async fn changed(&self) {
        self.0.changed.notified().await
    }

    /// Resolves once every tracked kind listed. Any number of waiters.
    pub(super) async fn synced(&self) {
        loop {
            let changed = self.0.any_change.notified();
            let mut changed = std::pin::pin!(changed);
            // Registered before the check: a change in between still wakes.
            changed.as_mut().enable();
            if self.is_synced() {
                return;
            }
            changed.await;
        }
    }

    fn update(&self, kind: &str, change: impl FnOnce(&mut Listing)) {
        if let Some(listing) = self.kinds().get_mut(kind) {
            change(listing);
        }
        // One waiter, the synced task: a permit kept for it is a wake it
        // would otherwise miss between its check and its wait.
        self.0.changed.notify_one();
        self.0.any_change.notify_waiters();
    }
}

/// One kind's entry in [`Listings`].
#[derive(Clone)]
pub(super) struct ListTracker {
    listings: Listings,
    kind: String,
}

impl ListTracker {
    /// Record what a watch event says about the initial list.
    pub(super) fn observe<K>(&self, event: &Result<watcher::Event<K>, watcher::Error>) {
        match event {
            Ok(watcher::Event::InitDone) => self.listings.update(&self.kind, |l| l.listed = true),
            Err(e) => self.failed(&e.to_string(), status_code(e)),
            Ok(_) => {}
        }
    }

    /// The kind holds no object: its CRD is not installed.
    fn listed_empty(&self, why: &str) {
        warn!("{} counted as listed and empty: {}", self.kind, why);
        self.listings.update(&self.kind, |l| l.listed = true);
    }

    /// Something holds the initial list: `code` is the HTTP status, if any.
    fn failed(&self, cause: &str, code: Option<u16>) {
        let mut refused = false;
        self.listings.update(&self.kind, |l| {
            if l.listed {
                return;
            }
            if l.optional && matches!(code, Some(403 | 404)) {
                l.listed = true;
                refused = true;
            } else {
                l.cause = Some(cause.to_string());
            }
        });
        if refused {
            warn!(
                "{} list refused ({}): counted as listed and empty; its watch retries",
                self.kind, cause
            );
        }
    }
}

/// The HTTP status of a watch error the apiserver answered.
fn status_code(e: &watcher::Error) -> Option<u16> {
    match e {
        watcher::Error::InitialListFailed(kube::Error::Api(r))
        | watcher::Error::WatchStartFailed(kube::Error::Api(r))
        | watcher::Error::WatchFailed(kube::Error::Api(r)) => Some(r.code),
        watcher::Error::WatchError(r) => Some(r.code),
        _ => None,
    }
}

/// The controller's API client: metadata requests also accept plain JSON,
/// as client-go's do. An error cannot take the PartialObjectMetadata form,
/// so without that fallback the apiserver writes it indented (WriteRawJSON).
/// kube-rs reads a watch line by line: an indented 403 becomes one serde
/// error per line and loses its status code.
pub(super) async fn client() -> anyhow::Result<Client> {
    let mut config = kube::Config::infer().await?;
    // kube 4 dropped kube 2's read timeout, so a request could hang with
    // no deadline, and turned on client-side retries, which would race the
    // controller's own requeue on a write.
    config.read_timeout = Some(std::time::Duration::from_secs(295));
    config.default_retry = false;
    Ok(kube::client::ClientBuilder::try_from(config)?
        .with_layer(&tower::util::MapRequestLayer::new(accept_plain_json))
        .build())
}

fn accept_plain_json(
    mut req: http::Request<kube::client::Body>,
) -> http::Request<kube::client::Body> {
    let accept = http::header::ACCEPT;
    let fallback = req
        .headers()
        .get(&accept)
        .and_then(|v| v.to_str().ok())
        .filter(|v| v.contains(";as=PartialObjectMetadata"))
        .and_then(|v| http::HeaderValue::from_str(&format!("{v},application/json")).ok());
    if let Some(value) = fallback {
        req.headers_mut().insert(accept, value);
    }
    req
}

/// Create a reflector for a resource type, returning the store and a stream.
/// The stream is consumed by `Controller::watches_stream()` which both drives
/// the reflector (keeping the store up to date) and triggers reconciliation
/// of mapped Gateway(s) when resources change.
///
/// Streams the initial list via the WatchList API instead of a single blocking
/// LIST: cluster-wide lists of every Service, route and Secret are the
/// controller's cold start, and concurrent blocking LISTs under churn stall
/// on a loaded apiserver (measured 1s isolated, 20s+ or never under load).
/// Streaming lists are far lighter on the apiserver under that load. Requires
/// server WatchList support (k8s >= 1.27; default-on >= 1.30).
pub(super) fn create_reflector<K>(
    api: Api<K>,
    listings: &Listings,
) -> (Store<K>, BoxedReflectorStream<K>)
where
    K: kube::Resource
        + Clone
        + std::fmt::Debug
        + serde::de::DeserializeOwned
        + Send
        + Sync
        + 'static,
    K::DynamicType: Default + Eq + std::hash::Hash + Clone,
{
    create_reflector_with_config(api, watcher::Config::default().streaming_lists(), listings)
}

/// Like `create_reflector`, for a CRD that may not be installed or
/// readable, which counts as listed and empty (see [`Listing::optional`]).
/// API discovery decides whether to watch: when it does not serve the CRD,
/// the store stays empty and the stream waits until
/// [`PendingWatches::recheck_every`] finds it served, so a CRD installed
/// after startup is watched without a restart. A discovery that fails says
/// neither: it is retried, never taken as an answer.
pub(super) fn create_optional_reflector<K>(
    api: Api<K>,
    client: &Client,
    pending: &Arc<PendingWatches>,
    listings: &Listings,
) -> (Store<K>, BoxedReflectorStream<K>)
where
    K: kube::Resource
        + Clone
        + std::fmt::Debug
        + serde::de::DeserializeOwned
        + Send
        + Sync
        + 'static,
    K::DynamicType: Default + Eq + std::hash::Hash + Clone,
{
    let dt = K::DynamicType::default();
    let watch = PendingWatch {
        api_version: K::api_version(&dt).into_owned(),
        plural: K::plural(&dt).into_owned(),
        kind: K::kind(&dt).into_owned(),
    };
    let tracker = listings.track(&watch.kind, true);
    let writer = reflector::store::Writer::default();
    let reader = writer.as_reader();
    let (start, started) = tokio::sync::oneshot::channel();
    tokio::spawn(discover(
        client.clone(),
        watch,
        start,
        pending.clone(),
        tracker.clone(),
    ));
    let stream = futures::stream::once(async move {
        match started.await {
            Ok(()) => reflector_stream(
                writer,
                api,
                watcher::Config::default().streaming_lists(),
                tracker,
            ),
            Err(_) => Box::pin(futures::stream::pending()),
        }
    })
    .flatten();
    (reader, Box::pin(stream))
}

/// Ask API discovery whether `watch`'s CRD is served, with the backoff kube
/// watchers use until it answers: start the watch, or park it on `pending`.
async fn discover(
    client: Client,
    watch: PendingWatch,
    mut start: tokio::sync::oneshot::Sender<()>,
    pending: Arc<PendingWatches>,
    tracker: ListTracker,
) {
    let mut backoff = watcher::DefaultBackoff::default();
    loop {
        match crd_served(&client, &watch.api_version, &watch.plural).await {
            Ok(true) => {
                let _ = start.send(());
                return;
            }
            Ok(false) => {
                tracker.listed_empty("its CRD is not installed; its watch starts once it is");
                pending.add(watch, start);
                return;
            }
            Err(e) => {
                let delay = backoff
                    .next()
                    .unwrap_or(Duration::from_secs(RETRY_CAP_SECS));
                let cause = format!("API discovery of {} failed: {}", watch.api_version, e);
                warn!("{}; retrying in {:.1}s", cause, delay.as_secs_f32());
                tracker.failed(&cause, None);
                tokio::select! {
                    // The stream is gone: the controller stopped.
                    _ = start.closed() => return,
                    _ = tokio::time::sleep(delay) => {}
                }
            }
        }
    }
}

/// The retry delay should kube's backoff end, which it does not: its own
/// cap.
const RETRY_CAP_SECS: u64 = 30;

/// Whether API discovery serves `plural` in `api_version`; `Err` when
/// discovery itself failed, which says neither.
async fn crd_served(client: &Client, api_version: &str, plural: &str) -> Result<bool, kube::Error> {
    // An unserved group's resource list answers a plain-text 404, which
    // kube-client logs as a warning before returning it: one per missing
    // kind on every recheck. The group list says the same without a 404.
    if let Some((group, version)) = api_version.split_once('/') {
        let groups = client.list_api_groups().await?;
        let served = groups
            .groups
            .iter()
            .any(|g| g.name == group && g.versions.iter().any(|v| v.version == version));
        if !served {
            return Ok(false);
        }
    }
    match client.list_api_group_resources(api_version).await {
        Ok(list) => Ok(list.resources.iter().any(|r| r.name == plural)),
        Err(kube::Error::Api(e)) if e.code == 404 => Ok(false),
        Err(e) => Err(e),
    }
}

struct PendingWatch {
    api_version: String,
    plural: String,
    kind: String,
}

/// Optional-CRD watches waiting for their CRD. Discovery is readable by
/// every authenticated client, so the recheck needs no RBAC.
#[derive(Default)]
pub(super) struct PendingWatches {
    watches: std::sync::Mutex<Vec<(PendingWatch, tokio::sync::oneshot::Sender<()>)>>,
}

impl PendingWatches {
    fn add(&self, watch: PendingWatch, start: tokio::sync::oneshot::Sender<()>) {
        let mut watches = self.watches.lock().unwrap_or_else(|p| p.into_inner());
        watches.push((watch, start));
    }

    /// Recheck every `interval` until shutdown. Its own timer, not
    /// reconcile's: a cluster with no Gateway of ours never reconciles. It
    /// runs while none waits too: a failed discovery parks one later.
    pub async fn recheck_every(
        self: Arc<Self>,
        client: Client,
        interval: Duration,
        shutdown: tokio_util::sync::CancellationToken,
    ) {
        loop {
            tokio::select! {
                _ = shutdown.cancelled() => return,
                _ = tokio::time::sleep(interval) => self.recheck(&client).await,
            }
        }
    }

    /// Start the watches whose CRD discovery now serves.
    async fn recheck(&self, client: &Client) {
        let waiting: Vec<(String, String)> = self
            .watches
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .iter()
            .map(|(w, _)| (w.api_version.clone(), w.plural.clone()))
            .collect();
        for (api_version, plural) in waiting {
            if !matches!(crd_served(client, &api_version, &plural).await, Ok(true)) {
                continue;
            }
            let mut watches = self.watches.lock().unwrap_or_else(|p| p.into_inner());
            if let Some(i) = watches
                .iter()
                .position(|(w, _)| w.api_version == api_version && w.plural == plural)
            {
                let (watch, start) = watches.swap_remove(i);
                info!("CRD installed, starting its watcher: {}", watch.kind);
                let _ = start.send(());
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Mapper functions: map secondary resource events to Gateway ObjectRef(s)
// ---------------------------------------------------------------------------

/// The Gateways among `candidates` that are in the store.
fn served<'a>(
    candidates: impl Iterator<Item = (&'a str, &'a str)>,
    store: &Store<Gateway>,
) -> Vec<ObjectRef<Gateway>> {
    let mut refs: Vec<ObjectRef<Gateway>> = Vec::new();
    for (ns, name) in candidates {
        let obj_ref = ObjectRef::<Gateway>::new(name).within(ns);
        if store.get(&obj_ref).is_some() && !refs.contains(&obj_ref) {
            refs.push(obj_ref);
        }
    }
    refs
}

/// Map a route to the Gateway(s) it targets via parentRefs, and to those
/// its status says we reported on: a parentRef moved away from a Gateway
/// must reconcile that Gateway too, to stop serving the route and remove
/// our entry.
pub(super) fn map_route_to_gateways<R>(
    route: &R,
    parent_refs: &Option<Vec<impl ParentRefAccess>>,
    store: &Store<Gateway>,
    sets: &Store<ListenerSet>,
    controller: &str,
) -> Vec<ObjectRef<Gateway>>
where
    R: StatusList,
{
    let route_ns = route.meta().namespace.as_deref().unwrap_or_default();
    let ours = |pr: &&dyn ParentRefAccess| {
        pr.ref_group()
            .is_none_or(|g| g == "gateway.networking.k8s.io")
    };
    let refs: Vec<&dyn ParentRefAccess> = parent_refs
        .iter()
        .flatten()
        .map(|pr| pr as &dyn ParentRefAccess)
        .filter(ours)
        .collect();
    fn named<'a>(
        refs: &'a [&'a dyn ParentRefAccess],
        route_ns: &'a str,
        kind: &'a str,
    ) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        refs.iter()
            .filter(move |pr| pr.ref_kind().unwrap_or("Gateway") == kind)
            .map(move |pr| (pr.ref_namespace().unwrap_or(route_ns), pr.ref_name()))
    }
    // A ref to a ListenerSet, in the spec or in our status, is its
    // Gateway's: the set says which.
    let reported: Vec<Parent> = route.reported(controller).collect();
    let reported = |kind: &'static str| {
        let of_kind = reported.iter().filter(move |p| p.kind == kind);
        of_kind.map(|p| (p.namespace, p.name))
    };
    let named_sets: Vec<Arc<ListenerSet>> = named(&refs, route_ns, "ListenerSet")
        .chain(reported("ListenerSet"))
        .filter_map(|(ns, name)| sets.get(&ObjectRef::new(name).within(ns)))
        .collect();
    served(
        named(&refs, route_ns, "Gateway")
            .chain(reported("Gateway"))
            .chain(named_sets.iter().filter_map(|set| gateway_of(set))),
        store,
    )
}

/// Map a RateLimitPolicy to the Gateway its targetRef names (GEP-713 direct
/// attachment is same-namespace, so the Gateway namespace is the policy's),
/// and to the Gateways its status says we reported on, for the same reason
/// as routes.
pub(super) fn map_policy_to_gateways(
    policy: &RateLimitPolicy,
    store: &Store<Gateway>,
    controller: &str,
) -> Vec<ObjectRef<Gateway>> {
    let ns = policy.metadata.namespace.as_deref().unwrap_or_default();
    let t = &policy.spec.target_ref;
    let targeted = (t.kind == "Gateway"
        && (t.group.is_empty() || t.group == "gateway.networking.k8s.io"))
        .then_some((ns, t.name.as_str()));
    served(
        targeted
            .into_iter()
            .chain(policy.reported(controller).map(|p| (p.namespace, p.name))),
        store,
    )
}

/// Map a Secret to the Gateways whose certificateRefs name it, their own or
/// those of a ListenerSet naming them.
pub(super) fn map_secret_to_gateways(
    secret: &Secret,
    store: &Store<Gateway>,
    sets: &Store<ListenerSet>,
) -> Vec<ObjectRef<Gateway>> {
    let name = secret.metadata.name.as_deref().unwrap_or_default();
    let ns = secret.metadata.namespace.as_deref().unwrap_or("default");
    let gateways = store.state();
    let sets = sets.state();
    // The two generated types are one shape.
    macro_rules! names_secret {
        ($obj:expr) => {{
            let own_ns = $obj.metadata.namespace.as_deref().unwrap_or("default");
            let tls = $obj.spec.listeners.iter().filter_map(|l| l.tls.as_ref());
            tls.filter_map(|tls| tls.certificate_refs.as_ref())
                .flatten()
                .any(|r| r.name == name && r.namespace.as_deref().unwrap_or(own_ns) == ns)
        }};
    }
    let own = gateways.iter().filter(|g| names_secret!(g)).map(|g| {
        let ns = g.metadata.namespace.as_deref().unwrap_or("default");
        (ns, g.metadata.name.as_deref().unwrap_or_default())
    });
    let of_sets = sets
        .iter()
        .filter(|s| names_secret!(s))
        .filter_map(|s| gateway_of(s));
    served(own.chain(of_sets), store)
}

/// Map a ListenerSet to the Gateway it names and to `readers`, the one that
/// served it last included; and whether what we wrote for it may be left
/// behind, for the class pass to remove: it is gone, or left a Gateway, or
/// names none.
pub(super) fn map_set_to_gateways(
    set: &ListenerSet,
    exists: bool,
    readers: Vec<ObjectRef<Gateway>>,
    store: &Store<Gateway>,
) -> (Vec<ObjectRef<Gateway>>, bool) {
    let mut woken = served(gateway_of(set).into_iter(), store);
    let mut left = !exists || woken.is_empty();
    for gateway in readers {
        if !woken.contains(&gateway) {
            woken.push(gateway);
            left = true;
        }
    }
    (woken, left)
}

/// Map any resource to ALL managed gateways (used for infrequently-changing
/// resources like Service, Namespace, ReferenceGrant where targeted mapping
/// adds complexity for negligible CPU gain).
pub(super) fn all_gateway_refs(store: &Store<Gateway>) -> Vec<ObjectRef<Gateway>> {
    store
        .state()
        .into_iter()
        .map(|gw| ObjectRef::from_obj(&*gw))
        .collect()
}

/// A boxed reflector stream: plain and optional-CRD watches share the type,
/// so the `Controller` wiring treats them alike.
pub(super) type BoxedReflectorStream<K> =
    std::pin::Pin<Box<dyn futures::Stream<Item = Result<K, watcher::Error>> + Send + 'static>>;

/// Like `create_reflector`, with a caller-supplied watcher config: a field
/// selector etc. (e.g. the TLS Secret watch's `type=kubernetes.io/tls`).
pub(super) fn create_reflector_with_config<K>(
    api: Api<K>,
    config: watcher::Config,
    listings: &Listings,
) -> (Store<K>, BoxedReflectorStream<K>)
where
    K: kube::Resource
        + Clone
        + std::fmt::Debug
        + serde::de::DeserializeOwned
        + Send
        + Sync
        + 'static,
    K::DynamicType: Default + Eq + std::hash::Hash + Clone,
{
    let dt = K::DynamicType::default();
    let tracker = listings.track(&K::kind(&dt), false);
    let writer = reflector::store::Writer::default();
    let reader = writer.as_reader();
    (reader, reflector_stream(writer, api, config, tracker))
}

fn reflector_stream<K>(
    writer: reflector::store::Writer<K>,
    api: Api<K>,
    config: watcher::Config,
    tracker: ListTracker,
) -> BoxedReflectorStream<K>
where
    K: kube::Resource
        + Clone
        + std::fmt::Debug
        + serde::de::DeserializeOwned
        + Send
        + Sync
        + 'static,
    K::DynamicType: Default + Eq + std::hash::Hash + Clone,
{
    Box::pin(
        reflector::reflector(
            writer,
            watcher::watcher(api, config)
                .modify(drop_unread_metadata)
                .inspect(move |event| tracker.observe(event)),
        )
        .default_backoff()
        .touched_objects(), // touched_objects includes deletes; applied_objects drops them
    )
}

const LAST_APPLIED_ANNOTATION: &str = "kubectl.kubernetes.io/last-applied-configuration";

/// Drop metadata no reconcile reads before the reflector caches the object.
/// The controller caches every Service and TLS Secret in the cluster, and
/// managedFields often outweighs the spec. On a Secret, the last-applied
/// annotation repeats the certificate and key. That we wrote its status is
/// kept, without the fields: a ListenerSet's status names no controller.
pub(super) fn drop_unread_metadata<K: kube::Resource>(obj: &mut K) {
    let meta = obj.meta_mut();
    if let Some(mut entries) = meta.managed_fields.take() {
        entries.retain_mut(|entry| {
            entry.fields_v1 = None;
            is_our_status(entry)
        });
        meta.managed_fields = (!entries.is_empty()).then_some(entries);
    }
    if let Some(annotations) = meta.annotations.as_mut() {
        annotations.remove(LAST_APPLIED_ANNOTATION);
    }
}

#[cfg(test)]
mod tests {
    use super::super::testkit::{self, apply, MockApi, CONTROLLER};
    use super::*;
    use gateway_api::experimental::tcproutes::v1::TcpRoute;

    fn served_gateways(names: &[&str]) -> Store<Gateway> {
        let mut writer = reflector::store::Writer::default();
        for name in names {
            apply(&mut writer, testkit::gateway(name, 1));
        }
        writer.as_reader()
    }

    fn names(refs: &[ObjectRef<Gateway>]) -> Vec<&str> {
        refs.iter().map(|r| r.name.as_str()).collect()
    }

    /// A route event reaches the Gateways its status says we reported on,
    /// not only the ones its parentRefs name now: moving a parentRef away
    /// must reconcile the Gateway it left.
    #[test]
    fn route_maps_to_named_and_reported_gateways() {
        let store = served_gateways(&["a", "b", "c"]);
        let mut route = testkit::http_route("r", &["b"], 1);
        route.status = Some(
            serde_json::from_value(serde_json::json!({ "parents": [
                testkit::status_entry(CONTROLLER, "a", "parentRef"),
                testkit::status_entry("example.com/other", "c", "parentRef"),
                testkit::status_entry(CONTROLLER, "not-served-here", "parentRef"),
            ]}))
            .unwrap(),
        );
        let sets = kube::runtime::reflector::store::Writer::default().as_reader();
        let refs =
            map_route_to_gateways(&route, &route.spec.parent_refs, &store, &sets, CONTROLLER);
        assert_eq!(names(&refs), vec!["b", "a"]);
    }

    fn listener_set(name: &str, gateway: &str, secret: &str) -> ListenerSet {
        serde_json::from_value(serde_json::json!({
            "metadata": {"name": name, "namespace": "default"},
            "spec": {
                "parentRef": {"name": gateway},
                "listeners": [{
                    "name": "https", "port": 443, "protocol": "HTTPS",
                    "tls": {"certificateRefs": [{"name": secret}]},
                }],
            },
        }))
        .unwrap()
    }

    /// A Secret only a ListenerSet names wakes the set's Gateway. It woke
    /// none: a renewed certificate waited for the resync.
    #[test]
    fn a_secret_maps_to_the_gateways_of_the_sets_naming_it() {
        let store = served_gateways(&["a", "b"]);
        let mut sets = reflector::store::Writer::default();
        apply(&mut sets, listener_set("web", "b", "cert"));
        apply(&mut sets, listener_set("lost", "gone", "cert"));
        let secret = |name: &str| {
            let mut secret = Secret::default();
            secret.metadata.name = Some(name.into());
            secret.metadata.namespace = Some("default".into());
            secret
        };
        let sets = sets.as_reader();
        let woken = map_secret_to_gateways(&secret("cert"), &store, &sets);
        assert_eq!(names(&woken), ["b"]);
        assert!(map_secret_to_gateways(&secret("other"), &store, &sets).is_empty());
        let mut elsewhere = secret("cert");
        elsewhere.metadata.namespace = Some("elsewhere".into());
        assert!(map_secret_to_gateways(&elsewhere, &store, &sets).is_empty());
    }

    /// A route naming a ListenerSet, in its spec or in our status, wakes the
    /// set's Gateway, not a Gateway of the set's name.
    #[test]
    fn a_route_maps_to_the_gateways_of_its_listener_sets() {
        let store = served_gateways(&["a", "b", "named", "reported"]);
        let mut sets = reflector::store::Writer::default();
        apply(&mut sets, listener_set("named", "a", "cert"));
        apply(&mut sets, listener_set("reported", "b", "cert"));
        let mut entry = testkit::status_entry(CONTROLLER, "reported", "parentRef");
        entry["parentRef"]["kind"] = "ListenerSet".into();
        let mut route = testkit::http_route("r", &["named"], 1);
        route.spec.parent_refs.as_mut().unwrap()[0].kind = Some("ListenerSet".into());
        route.status =
            Some(serde_json::from_value(serde_json::json!({ "parents": [entry] })).unwrap());
        let refs = &route.spec.parent_refs;
        let woken = map_route_to_gateways(&route, refs, &store, &sets.as_reader(), CONTROLLER);
        assert_eq!(names(&woken), ["a", "b"]);
    }

    /// A set wakes the Gateway it names and the one that read it, and says
    /// when our writes for it may be left behind.
    #[test]
    fn a_set_maps_to_the_gateways_it_names_and_named() {
        let store = served_gateways(&["a", "b", "c"]);
        let read_by = |name: &str| vec![ObjectRef::<Gateway>::new(name).within("default")];
        let map = |gateway: &str, exists: bool, readers| {
            let set = listener_set("web", gateway, "cert");
            let (woken, left) = map_set_to_gateways(&set, exists, readers, &store);
            let woken: Vec<String> = woken.into_iter().map(|r| r.name).collect();
            (woken, left)
        };
        assert_eq!(map("a", true, vec![]), (vec!["a".into()], false), "new");
        assert_eq!(map("a", true, read_by("a")), (vec!["a".into()], false));
        assert_eq!(
            map("b", true, read_by("a")),
            (vec!["b".into(), "a".into()], true),
            "moved"
        );
        assert_eq!(
            map("a", false, read_by("a")),
            (vec!["a".into()], true),
            "deleted"
        );
        assert_eq!(map("none", true, vec![]), (vec![], true), "an orphan");
    }

    #[test]
    fn policy_maps_to_target_and_reported_gateways() {
        let store = served_gateways(&["a", "b"]);
        let mut policy = testkit::rate_limit_policy("p", "b");
        policy.status = Some(
            serde_json::from_value(serde_json::json!({ "ancestors": [
                testkit::status_entry(CONTROLLER, "a", "ancestorRef"),
            ]}))
            .unwrap(),
        );
        let refs = map_policy_to_gateways(&policy, &store, CONTROLLER);
        assert_eq!(names(&refs), vec!["b", "a"]);
    }

    const TCPROUTE_GROUP: &str = "/apis/gateway.networking.k8s.io/v1";

    /// What API discovery says of the Gateway API group.
    #[derive(Clone, Copy)]
    enum Bundle {
        /// No Gateway API CRDs at all.
        Absent,
        /// v1 served without TCPRoute: CRDs older than v1.6, or a Standard
        /// bundle that leaves it out. HTTPRoute is served there.
        WithoutTcpRoutes,
        WithTcpRoutes,
    }

    fn discovery_serves(api: &MockApi, bundle: Bundle) {
        let groups = match bundle {
            Bundle::Absent => serde_json::json!([]),
            _ => serde_json::json!([{
                "name": "gateway.networking.k8s.io",
                "versions": [{"groupVersion": "gateway.networking.k8s.io/v1", "version": "v1"}],
                "preferredVersion": {"groupVersion": "gateway.networking.k8s.io/v1", "version": "v1"},
            }]),
        };
        api.reply_to(
            "/apis",
            200,
            serde_json::json!({"kind": "APIGroupList", "apiVersion": "v1", "groups": groups}),
        );
        let resource = |name: &str, kind: &str| {
            serde_json::json!({
                "name": name, "singularName": "", "namespaced": true, "kind": kind,
                "verbs": ["get", "list", "watch"],
            })
        };
        let mut resources = vec![resource("httproutes", "HTTPRoute")];
        if let Bundle::WithTcpRoutes = bundle {
            resources.push(resource("tcproutes", "TCPRoute"));
        }
        api.reply_to(
            TCPROUTE_GROUP,
            200,
            serde_json::json!({
                "kind": "APIResourceList",
                "apiVersion": "v1",
                "groupVersion": "gateway.networking.k8s.io/v1",
                "resources": resources,
            }),
        );
    }

    /// Discovery rounds: each starts with the group list.
    fn discovery_reads(api: &MockApi) -> usize {
        api.requests()
            .iter()
            .filter(|r| r.path.split('?').next() == Some("/apis"))
            .count()
    }

    fn tcproutes_watched(api: &MockApi) -> bool {
        let watch_path = format!("{TCPROUTE_GROUP}/tcproutes");
        api.requests()
            .iter()
            .any(|r| r.path.starts_with(&watch_path))
    }

    const RECHECK: Duration = Duration::from_secs(super::super::RESYNC_SECS);

    /// Lets in-process requests and the tasks they wake run to completion
    /// without moving the paused clock.
    async fn settle() {
        for _ in 0..100 {
            tokio::task::yield_now().await;
        }
    }

    fn status(code: u16, reason: &str) -> serde_json::Value {
        serde_json::json!({
            "kind": "Status", "apiVersion": "v1", "status": "Failure",
            "reason": reason, "code": code, "message": reason,
        })
    }

    /// A TCPRoute reflector of `api`'s, its stream driven.
    fn tcproutes(
        api: &MockApi,
        pending: &Arc<PendingWatches>,
        listings: &Listings,
    ) -> (Store<TcpRoute>, tokio::task::JoinHandle<()>) {
        let client = api.client();
        let (store, stream) = create_optional_reflector(
            Api::<TcpRoute>::all(client.clone()),
            &client,
            pending,
            listings,
        );
        (store, tokio::spawn(stream.for_each(|_| async {})))
    }

    /// A CRD installed after startup is watched from the next recheck, on
    /// the recheck's own timer. Rechecks ran inside reconcile only: with
    /// no Gateway to reconcile, never.
    #[tokio::test(start_paused = true)]
    async fn optional_crd_installed_later_starts_its_watch() {
        let api = MockApi::default();
        discovery_serves(&api, Bundle::WithoutTcpRoutes);
        let pending = Arc::new(PendingWatches::default());
        let (_store, driver) = tcproutes(&api, &pending, &Listings::default());
        let shutdown = tokio_util::sync::CancellationToken::new();
        tokio::spawn(pending.recheck_every(api.client(), RECHECK, shutdown.clone()));
        settle().await;
        assert!(!tcproutes_watched(&api), "no watch before the CRD exists");

        discovery_serves(&api, Bundle::WithTcpRoutes);
        tokio::time::sleep(RECHECK).await;
        settle().await;
        assert!(
            tcproutes_watched(&api),
            "the watch starts once discovery serves the CRD"
        );
        api.clear();
        tokio::time::sleep(RECHECK).await;
        settle().await;
        assert_eq!(discovery_reads(&api), 0, "nothing waits: no more rechecks");
        shutdown.cancel();
        driver.abort();
    }

    /// A missing CRD counts as listed: the caches would otherwise never be
    /// synced on a cluster without it.
    #[tokio::test(start_paused = true)]
    async fn a_missing_crd_counts_as_listed() {
        let api = MockApi::default();
        discovery_serves(&api, Bundle::WithoutTcpRoutes);
        let listings = Listings::default();
        let (store, _driver) = tcproutes(&api, &Arc::default(), &listings);
        assert!(!listings.is_synced(), "not before discovery answered");
        settle().await;
        assert!(listings.is_synced(), "{:?}", listings.unlisted());
        assert!(store.is_empty());
    }

    /// A failed discovery says neither served nor not: it is retried with
    /// backoff, and the kind waits unlisted, named with the failure. It
    /// started a watch blindly, which 404ed forever on a cluster without
    /// the CRD and held the caches unsynced.
    #[tokio::test(start_paused = true)]
    async fn a_failed_discovery_retries_then_starts_the_watch() {
        let api = MockApi::default();
        api.reply_to("/apis", 504, status(504, "Timeout"));
        let listings = Listings::default();
        let (_store, driver) = tcproutes(&api, &Arc::default(), &listings);
        settle().await;
        assert!(!tcproutes_watched(&api), "no watch on a failed discovery");
        let unlisted = listings.unlisted();
        assert_eq!(unlisted.len(), 1);
        assert_eq!(unlisted[0].0, "TCPRoute");
        assert!(unlisted[0].1.contains("discovery"), "{unlisted:?}");

        discovery_serves(&api, Bundle::WithTcpRoutes);
        // Past the longest delay of kube's watcher backoff.
        tokio::time::sleep(Duration::from_secs(RETRY_CAP_SECS)).await;
        settle().await;
        assert!(discovery_reads(&api) >= 2, "retried");
        assert!(
            tcproutes_watched(&api),
            "the watch starts once discovery answers"
        );
        driver.abort();
    }

    /// An optional kind whose list is refused, gone (404) or not granted
    /// (403), counts as listed and empty; its watch keeps retrying.
    #[tokio::test(start_paused = true)]
    async fn an_optional_list_refused_counts_as_listed() {
        for (code, reason) in [(404, "NotFound"), (403, "Forbidden")] {
            let api = MockApi::default();
            // First: the longer prefix must win over discovery's.
            api.reply_to(
                &format!("{TCPROUTE_GROUP}/tcproutes"),
                code,
                status(code, reason),
            );
            discovery_serves(&api, Bundle::WithTcpRoutes);
            let listings = Listings::default();
            let (store, driver) = tcproutes(&api, &Arc::default(), &listings);
            settle().await;
            assert!(tcproutes_watched(&api), "{code}");
            assert!(listings.is_synced(), "{code}: {:?}", listings.unlisted());
            assert!(store.is_empty());
            driver.abort();
        }
    }

    /// Every waiter of `synced` wakes when the last kind lists, alongside
    /// the one waiter of `changed`.
    #[tokio::test]
    async fn every_synced_waiter_wakes() {
        use gateway_api::experimental::httproutes::v1::HttpRoute;
        let listings = Listings::default();
        let routes = listings.track("HTTPRoute", false);
        let waiters: Vec<_> = (0..2)
            .map(|_| {
                let listings = listings.clone();
                tokio::spawn(async move { listings.synced().await })
            })
            .collect();
        tokio::task::yield_now().await;
        assert!(waiters.iter().all(|w| !w.is_finished()));

        routes.observe::<HttpRoute>(&Ok(watcher::Event::InitDone));
        listings.changed().await;
        for waiter in waiters {
            tokio::time::timeout(Duration::from_secs(5), waiter)
                .await
                .expect("woken")
                .unwrap();
        }
        listings.synced().await;
    }

    /// A core kind that cannot list holds the caches unsynced, and is
    /// named with why.
    #[tokio::test(start_paused = true)]
    async fn a_core_list_refused_keeps_the_caches_unsynced() {
        use gateway_api::experimental::httproutes::v1::HttpRoute;
        let api = MockApi::default();
        api.reply_to(
            "/apis/gateway.networking.k8s.io/v1/httproutes",
            403,
            status(403, "Forbidden"),
        );
        let listings = Listings::default();
        let (_store, stream) = create_reflector(Api::<HttpRoute>::all(api.client()), &listings);
        let driver = tokio::spawn(stream.for_each(|_| async {}));
        settle().await;
        assert!(!listings.is_synced());
        let unlisted = listings.unlisted();
        assert_eq!(unlisted.len(), 1);
        assert_eq!(unlisted[0].0, "HTTPRoute");
        assert!(
            unlisted[0].1.contains("403") || unlisted[0].1.contains("Forbidden"),
            "{unlisted:?}"
        );
        driver.abort();
    }

    /// A group the cluster does not serve is known missing from the group
    /// list alone: asking for its resources drew a plain-text 404 that
    /// kube-client logs as a warning, one per missing kind per recheck.
    #[tokio::test(start_paused = true)]
    async fn a_missing_group_is_not_asked_for_its_resources() {
        let api = MockApi::default();
        discovery_serves(&api, Bundle::Absent);
        let listings = Listings::default();
        let (_store, driver) = tcproutes(&api, &Arc::default(), &listings);
        settle().await;
        assert!(listings.is_synced(), "{:?}", listings.unlisted());
        let asked = api
            .requests()
            .iter()
            .filter(|r| r.path.split('?').next() == Some(TCPROUTE_GROUP))
            .count();
        assert_eq!(asked, 0);
        driver.abort();
    }

    /// CRDs that serve v1 without TCPRoute hold back no other kind:
    /// HTTPRoute is watched, and TCPRoute counts as listed while it waits.
    #[tokio::test(start_paused = true)]
    async fn a_bundle_without_tcproutes_still_watches_httproutes() {
        use gateway_api::experimental::httproutes::v1::HttpRoute;
        let api = MockApi::default();
        let httproutes = "/apis/gateway.networking.k8s.io/v1/httproutes";
        // First: the longer prefix must win over discovery's.
        api.reply_to(httproutes, 403, status(403, "Forbidden"));
        discovery_serves(&api, Bundle::WithoutTcpRoutes);
        let listings = Listings::default();
        let (_routes, stream) = create_reflector(Api::<HttpRoute>::all(api.client()), &listings);
        let http = tokio::spawn(stream.for_each(|_| async {}));
        let (_tcp, tcp) = tcproutes(&api, &Arc::default(), &listings);
        settle().await;
        assert!(api
            .requests()
            .iter()
            .any(|r| r.path.starts_with(httproutes)));
        assert!(!tcproutes_watched(&api));
        let unlisted: Vec<_> = listings.unlisted().into_iter().map(|(k, _)| k).collect();
        assert_eq!(unlisted, ["HTTPRoute"], "TCPRoute counts as listed");
        http.abort();
        tcp.abort();
    }

    /// Discovery is read once per resync interval while a CRD is missing.
    #[tokio::test(start_paused = true)]
    async fn discovery_is_read_once_per_interval() {
        let api = MockApi::default();
        discovery_serves(&api, Bundle::WithoutTcpRoutes);
        let pending = Arc::new(PendingWatches::default());
        let _reflector = tcproutes(&api, &pending, &Listings::default());
        settle().await;
        assert_eq!(discovery_reads(&api), 1, "the startup check");
        let shutdown = tokio_util::sync::CancellationToken::new();
        let rechecks = tokio::spawn(pending.recheck_every(api.client(), RECHECK, shutdown.clone()));

        tokio::time::sleep(RECHECK - Duration::from_secs(1)).await;
        settle().await;
        assert_eq!(discovery_reads(&api), 1, "not before the interval");
        tokio::time::sleep(Duration::from_secs(1)).await;
        settle().await;
        assert_eq!(discovery_reads(&api), 2, "once at the interval");

        shutdown.cancel();
        settle().await;
        assert!(rechecks.is_finished());
    }

    #[test]
    fn cached_objects_drop_managed_fields_and_last_applied() {
        use k8s_openapi::apimachinery::pkg::apis::meta::v1::ManagedFieldsEntry;
        let mut secret = Secret::default();
        secret.metadata.managed_fields = Some(vec![ManagedFieldsEntry::default()]);
        secret.metadata.annotations = Some(
            [
                (
                    LAST_APPLIED_ANNOTATION.to_string(),
                    "{\"data\":{}}".to_string(),
                ),
                ("keep".to_string(), "me".to_string()),
            ]
            .into(),
        );
        drop_unread_metadata(&mut secret);
        assert!(secret.metadata.managed_fields.is_none());

        // The mark of a status we wrote stays, for a ListenerSet's release.
        let ours = |subresource: Option<&str>| ManagedFieldsEntry {
            manager: Some(crate::kubernetes::naming::FIELD_MANAGER.into()),
            operation: Some("Apply".into()),
            subresource: subresource.map(Into::into),
            fields_v1: Some(Default::default()),
            ..Default::default()
        };
        let mut set = listener_set("web", "gw", "cert");
        set.metadata.managed_fields = Some(vec![ours(None), ours(Some("status"))]);
        drop_unread_metadata(&mut set);
        assert!(crate::kubernetes::status::holds_our_status(&set));
        let kept = set.metadata.managed_fields.unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].fields_v1, None);
        let annotations = secret.metadata.annotations.unwrap();
        assert!(!annotations.contains_key(LAST_APPLIED_ANNOTATION));
        assert_eq!(annotations["keep"], "me");
    }

    /// Lists nothing, then refuses the watch as the apiserver does: the
    /// 403 is indented unless the request also accepts plain JSON.
    fn refusing_apiserver(
        req: http::Request<kube::client::Body>,
    ) -> std::future::Ready<Result<http::Response<kube::client::Body>, std::convert::Infallible>>
    {
        let watch = req.uri().query().unwrap_or("").contains("watch=true");
        let plain = req
            .headers()
            .get(http::header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.split(',').any(|c| c.trim() == "application/json"));
        let (code, body) = if watch {
            let status = serde_json::json!({
                "kind": "Status", "apiVersion": "v1", "metadata": {},
                "status": "Failure", "reason": "Forbidden", "code": 403,
                "message": "deployments.apps is forbidden: cannot watch",
                "details": {"group": "apps", "kind": "deployments"},
            });
            let body = if plain {
                serde_json::to_vec(&status)
            } else {
                serde_json::to_vec_pretty(&status)
            };
            (403, body.unwrap())
        } else {
            let list = serde_json::json!({
                "apiVersion": "meta.k8s.io/v1", "kind": "PartialObjectMetadataList",
                "metadata": {"resourceVersion": "1"}, "items": [],
            });
            (200, serde_json::to_vec(&list).unwrap())
        };
        std::future::ready(Ok(http::Response::builder()
            .status(code)
            .header(http::header::CONTENT_TYPE, "application/json")
            .body(kube::client::Body::from(body))
            .unwrap()))
    }

    async fn first_watch_error(client: Client) -> watcher::Error {
        use k8s_openapi::api::apps::v1::Deployment;
        let errors = kube::runtime::watcher(
            Api::<kube::core::PartialObjectMeta<Deployment>>::all(client),
            watcher::Config::default(),
        )
        .filter_map(|event| std::future::ready(event.err()));
        let mut errors = std::pin::pin!(errors);
        tokio::time::timeout(Duration::from_secs(5), errors.next())
            .await
            .expect("the watch fails")
            .expect("the stream yields an error")
    }

    #[tokio::test]
    async fn a_refused_metadata_watch_reports_its_status_code() {
        // kube 5 also decodes the indented form (kube#2062): both report it.
        let bare = Client::new(tower::service_fn(refusing_apiserver), "default");
        let e = first_watch_error(bare).await;
        assert_eq!(status_code(&e), Some(403), "{e}");

        let fixed = Client::new(
            tower::ServiceBuilder::new()
                .map_request(accept_plain_json)
                .service_fn(refusing_apiserver),
            "default",
        );
        let e = first_watch_error(fixed).await;
        assert_eq!(status_code(&e), Some(403), "{e}");
    }
}
