//! The reconcile pass of one Gateway: translate it, provision its data
//! plane, publish its snapshot to the hub, then write the status that
//! differs from what the store holds, Programmed from its data planes'
//! reports. [`publish`] and [`finish`] are the two halves; the sync
//! protocol puts the data planes' applies between them.

use kube::runtime::controller::Action;
use kube::runtime::reflector::ObjectRef;
use kube::ResourceExt;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use gateway_api::gatewayclasses::GatewayClass;
use gateway_api::gateways::Gateway;

use super::external_ips::{self, Assignment};
use super::gateway_backends::{self, trusted_addresses};
use super::provision::Provisioned;
use super::translate::{translate, Plan, Rejected, Statuses, Unplanned};
use super::{
    params, programmed, provision, skip_requeue_secs, success_requeue_secs, ControllerCtx,
    ReconcileError, ERROR_REQUEUE_SECS,
};
use crate::config::ProxyProtocolConfig;
use crate::kubernetes::crds::ExternalNameBackends;
use crate::kubernetes::parent_ref::Named;
use crate::kubernetes::reconciler::{PolicyAcceptance, RouteAcceptance};
use crate::kubernetes::status;
use crate::kubernetes::status_list::{Observed, Owner};
use crate::logging::{debug, info, warn};
use crate::sync::{GatewayKey, GatewayRef, Pending, PendingTrusted, Snapshot, TrustedFrom, HOLD};

/// Per-listener attachedRoutes. The spec counts ROUTES attached to a
/// listener, so a route whose several parentRefs land on the same listener
/// still counts once — status entries are per parentRef, hence the dedupe.
/// Attachment is allowedRoutes and parentRef alone: the count "MUST count
/// successfully attached Routes that may themselves have Accepted: false
/// conditions" (Listener.attachedRoutes).
fn count_attached_routes(
    listeners: &[gateway_api::gateways::GatewayListeners],
    route_status: &[RouteAcceptance],
) -> HashMap<String, i32> {
    let mut counts: HashMap<String, i32> = listeners.iter().map(|l| (l.name.clone(), 0)).collect();
    let mut counted: HashSet<(&str, &str, &str, &str)> = HashSet::new();
    for ra in route_status {
        for listener_name in &ra.listener_names {
            if counted.insert((ra.kind, &ra.namespace, &ra.name, listener_name)) {
                *counts.entry(listener_name.clone()).or_insert(0) += 1;
            }
        }
    }
    counts
}

/// What one pass's status writes did.
#[derive(Default)]
struct Writes {
    patched: usize,
    failed: bool,
}

impl Writes {
    fn record(&mut self, write: status::Write) {
        match write {
            status::Write::Current => {}
            status::Write::Patched => self.patched += 1,
            status::Write::Failed => self.failed = true,
        }
    }
}

/// Route status: one `status.parents` write per observed route whose entries
/// for this Gateway differ from what `route_status` says. All of a route's
/// entries go in one write: the list is atomic.
async fn write_route_statuses(
    ctx: &ControllerCtx,
    gateway: &GatewayKey,
    sets: &[(String, String)],
    route_status: &[RouteAcceptance],
    observed: &[Observed],
    programmed: bool,
    writes: &mut Writes,
) {
    let owner = Owner {
        controller: &ctx.controller_name,
        gw_name: &gateway.name,
        gw_ns: &gateway.namespace,
        sets,
    };
    let mut desired: HashMap<(&str, &str, &str), Vec<serde_json::Value>> = HashMap::new();
    for ra in route_status {
        desired
            .entry((ra.kind, &ra.namespace, &ra.name))
            .or_default()
            .push(status::route_parent_entry(&status::RouteParentStatus {
                controller_name: ctx.controller_name.clone(),
                parent_kind: match &ra.parent {
                    Named::Gateway => "Gateway",
                    Named::Set(..) => "ListenerSet",
                },
                gateway_name: match &ra.parent {
                    Named::Gateway => gateway.name.clone(),
                    Named::Set(_, set) => set.clone(),
                },
                gateway_namespace: match &ra.parent {
                    Named::Gateway => gateway.namespace.clone(),
                    Named::Set(ns, _) => ns.clone(),
                },
                section_name: ra.section_name.clone(),
                port: ra.port,
                accepted: ra.accepted,
                accepted_reason: ra.accepted_reason,
                message: ra.message.clone(),
                partially_invalid: ra.partially_invalid.clone(),
                refs_resolved: ra.refs_resolved,
                refs_reason: ra.refs_reason,
                refs_message: ra.refs_message.clone(),
                programmed: ra.accepted && programmed,
                generation: ra.generation,
            }));
    }

    for o in observed {
        let entries = desired.remove(&o.identity()).unwrap_or_default();
        writes.record(o.write_owned(&ctx.client, &owner, entries).await);
    }
}

/// Policy status: one `status.ancestors` write per observed policy whose
/// entry for this Gateway differs from what `policy_status` says.
async fn write_policy_statuses(
    ctx: &ControllerCtx,
    gateway: &GatewayKey,
    policy_status: &[PolicyAcceptance],
    observed: &[Observed],
    writes: &mut Writes,
) {
    let owner = Owner {
        controller: &ctx.controller_name,
        gw_name: &gateway.name,
        gw_ns: &gateway.namespace,
        sets: &[],
    };
    for o in observed {
        let entries: Vec<serde_json::Value> = policy_status
            .iter()
            .filter(|pa| pa.namespace == o.namespace && pa.name == o.name)
            .map(|pa| {
                status::policy_ancestor_entry(
                    &ctx.controller_name,
                    &gateway.name,
                    &gateway.namespace,
                    pa.accepted,
                    pa.reason,
                    &pa.message,
                    pa.generation,
                )
            })
            .collect();
        writes.record(o.write_owned(&ctx.client, &owner, entries).await);
    }
}

/// BackendTLSPolicy status: one `status.ancestors` write per observed
/// policy whose entry for this Gateway differs from its judgement.
async fn write_backend_tls_statuses(
    ctx: &ControllerCtx,
    gateway: &GatewayKey,
    judged: &[crate::kubernetes::backend_tls::PolicyStatus],
    observed: &[Observed],
    writes: &mut Writes,
) {
    let owner = Owner {
        controller: &ctx.controller_name,
        gw_name: &gateway.name,
        gw_ns: &gateway.namespace,
        sets: &[],
    };
    for o in observed {
        let entries: Vec<serde_json::Value> = judged
            .iter()
            .filter(|p| p.namespace == o.namespace && p.name == o.name)
            .map(|p| status::backend_tls_ancestor_entry(&ctx.controller_name, gateway, p))
            .collect();
        writes.record(o.write_owned(&ctx.client, &owner, entries).await);
    }
}

/// Whose a Gateway is, by its class.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum ClassOwner {
    Ours,
    /// The class names another controller: the Gateway is not ours to
    /// serve, write status for, or provision.
    Other,
    /// No such class: nothing changes until it returns, so a deleted class
    /// never takes its Gateways down.
    Missing,
}

/// A pass that failed keeps what `key` served, but never the endpoints of
/// a Gateway since gone, nor trust in an address a named Gateway holds no
/// more: republished without them, when it held any. Its own networks are
/// the served ones: nothing is translated.
fn drop_gone_gateways(ctx: &ControllerCtx, key: &GatewayKey) -> bool {
    let Some(served) = ctx.hub.current(key) else {
        return false;
    };
    let trusted = ctx.backends.trusted_by(key);
    let Some((snapshot, kept, dropped)) = gateway_backends::without_gone(
        &served,
        &trusted,
        |named| !ours(ctx, named),
        |named| trusted_addresses(&ctx.hub, &ctx.reports, named, &served.networks),
    ) else {
        return false;
    };
    let names: Vec<String> = dropped
        .iter()
        .map(|g| format!("{}/{}", g.namespace, g.name))
        .collect();
    warn!(
        "Gateway {}: this pass failed; what it serves of Gateway(s) {} gone or moved is \
         dropped, the rest stays as served",
        key,
        names.join(", ")
    );
    ctx.backends.record_trusted(key.clone(), kept);
    ctx.hub.publish(snapshot)
}

/// Whether `key` is a Gateway of a class this controller runs.
fn ours(ctx: &ControllerCtx, key: &GatewayKey) -> bool {
    let classes = ctx.cache.gateway_classes.state();
    ctx.cache
        .gateways
        .get(&ObjectRef::new(&key.name).within(&key.namespace))
        .is_some_and(|g| {
            matches!(
                class_owner(&classes, &g.spec.gateway_class_name, &ctx.controller_name),
                ClassOwner::Ours
            )
        })
}

pub(super) fn class_owner(
    classes: &[Arc<GatewayClass>],
    class_name: &str,
    controller_name: &str,
) -> ClassOwner {
    match classes
        .iter()
        .find(|gc| gc.metadata.name.as_deref() == Some(class_name))
    {
        Some(gc) if gc.spec.controller_name == controller_name => ClassOwner::Ours,
        Some(_) => ClassOwner::Other,
        None => ClassOwner::Missing,
    }
}

/// Stop serving the Gateways gone from the store and forget what was kept
/// for them. Deletion runs no reconcile; a relist may also have dropped
/// Gateways deleted while the watch was down.
pub(super) fn forget_deleted_gateways(ctx: &ControllerCtx) {
    let gateways = ctx.cache.gateways.state();
    let live: HashSet<GatewayKey> = gateways
        .iter()
        .filter_map(|g| Some(GatewayKey::new(g.namespace()?, g.metadata.name.clone()?)))
        .collect();
    ctx.hub.retain(|key| live.contains(key));
    ctx.reports.retain(|key| live.contains(key));
    ctx.backends.retain(|key| live.contains(key));
    ctx.route_verdicts
        .retain(|(ns, name)| live.contains(&GatewayKey::new(ns, name)));
    ctx.reads.retain(|key| live.contains(key));
    ctx.claims.retain(|key| live.contains(key));
    // Pruning by what is still named: no output of a pass.
    ctx.networks
        .retain_named(&gateways, &ctx.cache.gateway_parameters.all_unrecorded());
    // What their status writes left on other objects goes too.
    ctx.departures.wake();
}

/// Per Gateway, the backoff of passes whose reads may succeed again.
#[derive(Default)]
pub(super) struct ReadRetries(Mutex<HashMap<GatewayKey, kube::runtime::watcher::DefaultBackoff>>);

impl ReadRetries {
    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, HashMap<GatewayKey, kube::runtime::watcher::DefaultBackoff>>
    {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Until the next try: kube's watcher backoff, from 0.8 s doubled to
    /// 30 s, jittered, and started over after two quiet minutes.
    fn failed(&self, key: &GatewayKey) -> Duration {
        self.lock()
            .entry(key.clone())
            .or_default()
            .next()
            .unwrap_or(Duration::from_secs(ERROR_REQUEUE_SECS))
    }

    fn cleared(&self, key: &GatewayKey) {
        self.lock().remove(key);
    }

    /// Forget the Gateways not among `gateways`.
    pub(super) fn retain(&self, gateways: &[Arc<Gateway>]) {
        let live: HashSet<GatewayKey> = gateways
            .iter()
            .map(|g| GatewayKey::new(g.namespace().unwrap_or_default(), g.name_any()))
            .collect();
        self.lock().retain(|key, _| live.contains(key));
    }
}

/// What [`publish`] leaves for [`finish`].
pub(super) enum Step {
    /// Nothing more this pass: not the leader, or not our Gateway.
    Done(Action),
    Continue(Box<Pass>),
}

pub(super) struct Pass {
    key: GatewayKey,
    /// The translation, or why there is none.
    plan: Result<Plan, Box<Rejected>>,
    provisioned: Provisioned,
    /// Why the Gateway's parameters cannot be used: nothing was published
    /// or provisioned.
    invalid_parameters: Option<String>,
    /// The hub's version moved.
    published: bool,
    /// When the snapshot published stops marking anything pending: the
    /// pass that publishes it unmarked is due then.
    pending_until: Option<tokio::time::Instant>,
    /// Which IPAddress values the Gateway's Service carries, and why not
    /// the others.
    addresses: Assignment,
    /// The Gateway as served: its own listeners, then its admitted sets'.
    served: Gateway,
    /// The ListenerSets naming it, admitted or not: each gets its status.
    sets: Vec<crate::kubernetes::listener_sets::Attached>,
}

/// The first half of a pass: translate, provision, publish.
pub(super) async fn publish(gateway: &Gateway, ctx: &ControllerCtx) -> Step {
    let key = GatewayKey::new(
        gateway.namespace().unwrap_or_else(|| "default".to_string()),
        gateway.name_any(),
    );
    debug!("Reconciling Gateway {}", key);
    if !ctx.synced.is_synced() {
        return Step::Done(Action::await_change());
    }
    if !ctx.leader.is_leader() {
        return Step::Done(Action::await_change());
    }
    match class_owner(
        &ctx.cache.gateway_classes.state(),
        &gateway.spec.gateway_class_name,
        &ctx.controller_name,
    ) {
        ClassOwner::Ours => {}
        ClassOwner::Other => {
            if ctx.hub.remove(&key) {
                ctx.backends.refresh(&key, &ctx.hub, &ctx.reports);
                info!(
                    "Gateway {} class '{}' names another controller; no longer served",
                    key, gateway.spec.gateway_class_name
                );
                ctx.departures.wake();
            }
            // Its data planes are told 404 and stop reporting: what they
            // said last is another controller's business now.
            ctx.reports.retain(|k| k != &key);
            if let Err(e) = provision::release(ctx, gateway).await {
                warn!("Gateway {}: releasing its data plane failed: {:#}", key, e);
                return Step::Done(Action::requeue(Duration::from_secs(ERROR_REQUEUE_SECS)));
            }
            return Step::Done(Action::await_change());
        }
        ClassOwner::Missing => {
            debug!(
                "Gateway {} class '{}' not found; left as it is",
                key, gateway.spec.gateway_class_name
            );
            return Step::Done(Action::await_change());
        }
    }

    let params = params::resolve(ctx, gateway);
    // Invalid parameters publish nothing; the status they leave refuses.
    let external_name_backends = params
        .as_ref()
        .map_or(ExternalNameBackends::Refused, |p| p.external_name_backends);
    // Parameters that fail keep their last trust published, so the
    // Gateways it was for still wake this one: on their lapse or delete, a
    // failed pass drops it.
    let last_trusted: Vec<GatewayKey>;
    let trusted_gateways = match &params {
        Ok(p) => p.trusted_gateways.as_slice(),
        Err(_) => {
            last_trusted = ctx.backends.trusted_by(&key).into_keys().collect();
            last_trusted.as_slice()
        }
    };
    let egress: Vec<(String, String)> = params
        .as_ref()
        .map(|p| p.egress_networks(&key.namespace))
        .unwrap_or_default();
    // The Gateway as served: its own listeners, then its admitted
    // ListenerSets'. Its status stays its own: `gateway` writes it.
    let sets = crate::kubernetes::listener_sets::attached(
        gateway,
        &key.namespace,
        &ctx.cache.listener_sets,
        &ctx.cache.namespaces,
    );
    let served = crate::kubernetes::listener_sets::merged(
        gateway,
        sets.iter().filter(|a| a.admitted).map(|a| &*a.set),
    );
    let mut plan = match translate(
        ctx,
        &served,
        external_name_backends,
        trusted_gateways,
        &egress,
    )
    .await
    {
        Err(Unplanned::Retry(why)) => {
            crate::metrics::METRICS.reconcile_retries_total.inc();
            let delay = ctx.read_retries.failed(&key);
            warn!(
                "Gateway {}: {}; nothing written, tried again in {:.1}s",
                key,
                why,
                delay.as_secs_f32()
            );
            return Step::Done(Action::requeue(delay));
        }
        Err(Unplanned::Rejected(rejected)) => {
            ctx.read_retries.cleared(&key);
            Err(rejected)
        }
        Ok(plan) => {
            ctx.read_retries.cleared(&key);
            Ok(plan)
        }
    };
    // A dial-out network's CIDRs are read at translation: only then does an
    // IPAddress inside one show it would never bind.
    let params = match (params, &plan) {
        (Ok(p), Ok(plan)) => match params::dial_out_address(&served, &plan.networks) {
            Some(why) => Err(why),
            None => Ok(p),
        },
        (params, _) => params,
    };
    // Parameters that fail keep their last claims, as their objects stay.
    let mut addresses = Assignment::default();
    let params = params.map(|mut p| {
        let (assignment, asked) = external_ips::assign(ctx, gateway, &p);
        ctx.claims.record(&key, asked);
        p.external_ips = assignment.assigned.clone();
        addresses = assignment;
        p
    });
    let mut pending_until = None;
    let (provisioned, published) = match (&params, &mut plan) {
        (Ok(params), Ok(plan)) => {
            let provisioned = provision::reconcile(ctx, &served, params).await;
            provisioned.stamp(&mut plan.config);
            let mut trusted = params.proxy_sources.clone();
            let mut trusted_for = std::collections::BTreeMap::new();
            // Within a hold of taking the lead, a named Gateway this
            // controller has not heard from yet may still be serving: its
            // data planes keep what they had for it rather than lose it to
            // a store that is merely empty.
            let window = ctx
                .leader
                .leading_since()
                .map(|t| t + HOLD)
                .filter(|end| *end > tokio::time::Instant::now());
            let mut pending = Pending::default();
            let uid_of = |named: &GatewayKey| {
                ctx.cache
                    .gateways
                    .get(&ObjectRef::new(&named.name).within(&named.namespace))
                    .and_then(|g| g.metadata.uid.clone())
            };
            for named in params
                .trusted_gateways
                .iter()
                .filter(|named| **named != key)
            {
                if !ours(ctx, named) {
                    warn!(
                        "Gateway {}: trustedSources names Gateway {}/{}, not one of this \
                         controller's: nothing trusted for it",
                        key, named.namespace, named.name
                    );
                    continue;
                }
                let addresses = trusted_addresses(&ctx.hub, &ctx.reports, named, &plan.networks);
                trusted.extend(addresses.iter().cloned());
                if !addresses.is_empty() {
                    trusted_for.insert(named.clone(), addresses);
                } else if window.is_some()
                    && !plan.networks.is_empty()
                    && gateway_backends::unheard(&ctx.hub, &ctx.reports, named)
                {
                    if let Some(uid) = uid_of(named) {
                        pending.trusted.push(PendingTrusted {
                            gateway: named.to_string(),
                            uid,
                        });
                    }
                }
            }
            if window.is_some() {
                pending.backends = gateway_backends::unheard_backends(
                    &ctx.hub,
                    &ctx.reports,
                    &plan.config,
                    uid_of,
                );
            }
            let backends_from = gateway_backends::backends_from(&plan.config, uid_of);
            let trusted_from = trusted_for
                .iter()
                .map(|(named, sources)| TrustedFrom {
                    gateway: named.to_string(),
                    uid: uid_of(named).unwrap_or_default(),
                    sources: sources.clone(),
                })
                .collect();
            ctx.backends.record_trusted(key.clone(), trusted_for);
            plan.config.gateway.proxy_protocol =
                (!trusted.is_empty()).then_some(ProxyProtocolConfig {
                    trusted_sources: trusted,
                });
            pending_until = window.filter(|_| !pending.is_empty());
            let mut snapshot = Snapshot::from_config(
                GatewayRef {
                    namespace: key.namespace.clone(),
                    name: key.name.clone(),
                    uid: gateway.metadata.uid.clone().unwrap_or_default(),
                    generation: gateway.metadata.generation.unwrap_or_default(),
                },
                std::mem::take(&mut plan.config),
                std::mem::take(&mut plan.networks),
            );
            snapshot.trusted_from = trusted_from;
            snapshot.backends_from = backends_from;
            snapshot.pending = pending;
            snapshot.service_endpoints_on_attached_networks = params
                .service_endpoints_on_attached_networks
                == crate::kubernetes::crds::AttachedNetworkEndpoints::Allowed;
            // Instances of a Gateway this name named before report for
            // that one: their binds and addresses are not this one's.
            if ctx
                .hub
                .current(&key)
                .is_some_and(|served| served.gateway.uid != snapshot.gateway.uid)
            {
                ctx.reports.forget(&key);
            }
            let published = ctx.hub.publish(snapshot.seal());
            // Its listeners may have moved with its spec.
            ctx.backends.refresh(&key, &ctx.hub, &ctx.reports);
            (provisioned, published)
        }
        _ => (Provisioned::unmanaged(), drop_gone_gateways(ctx, &key)),
    };
    // A delete in the meantime already ran its forget: a slot published
    // now would serve a deleted Gateway until the next delete event, or,
    // when it was recreated (another uid), the old one's snapshot, and
    // finish would write the old one's status onto the new object.
    let stale = ctx
        .cache
        .gateways
        .get(&ObjectRef::new(&key.name).within(&key.namespace))
        .is_none_or(|now| now.metadata.uid != gateway.metadata.uid);
    if stale {
        ctx.hub.remove(&key);
        ctx.backends.refresh(&key, &ctx.hub, &ctx.reports);
        return Step::Done(Action::await_change());
    }
    Step::Continue(Box::new(Pass {
        key,
        plan,
        provisioned,
        invalid_parameters: params.err(),
        published,
        pending_until,
        addresses,
        served,
        sets,
    }))
}

/// The second half of a pass: status, Programmed from the reports of the
/// data planes serving the hub's snapshot.
pub(super) async fn finish(
    gateway: &Gateway,
    ctx: &ControllerCtx,
    pass: Pass,
) -> Result<Action, ReconcileError> {
    let Pass {
        key,
        plan,
        provisioned,
        invalid_parameters,
        published,
        pending_until,
        addresses,
        served,
        sets,
    } = pass;
    let (statuses, error): (Statuses, Option<String>) = match plan {
        Ok(plan) => (plan.statuses, None),
        Err(rejected) => (rejected.statuses, Some(rejected.error)),
    };
    let unpublished = match (invalid_parameters, &error) {
        (Some(message), _) => Some(programmed::Unpublished::InvalidParameters(message)),
        (None, Some(e)) => Some(programmed::Unpublished::Rejected(e.clone())),
        (None, None) => None,
    };

    // Status is compared with what the store holds, object by object, so a
    // spec bump, a recreated Gateway or a wiped status is written again, and
    // the echo of our own write is not.
    let listener_route_counts = count_attached_routes(&served.spec.listeners, &statuses.routes);
    let mut gateway_status = programmed::gateway_status(
        ctx,
        gateway,
        &key,
        &statuses,
        &listener_route_counts,
        provisioned.problem.as_deref(),
        unpublished.as_ref(),
        addresses.not_usable().as_deref(),
    );
    let is_programmed = gateway_status.programmed;
    // The sets' listener entries are the merged Gateway's, computed as the
    // Gateway's own are; each set takes its own.
    let set_statuses: Vec<(&gateway_api::listenersets::ListenerSet, serde_json::Value)> =
        if sets.is_empty() {
            Vec::new()
        } else {
            let merged = programmed::gateway_status(
                ctx,
                &served,
                &key,
                &statuses,
                &listener_route_counts,
                provisioned.problem.as_deref(),
                unpublished.as_ref(),
                addresses.not_usable().as_deref(),
            );
            let entries = merged.desired["listeners"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            sets.iter()
                .map(|a| {
                    let desired = super::listener_set_status::desired(
                        &a.set,
                        a.admitted,
                        statuses.accepted.ok,
                        is_programmed,
                        &entries,
                    );
                    (&*a.set, desired)
                })
                .collect()
        };
    let attached_sets = set_statuses
        .iter()
        .filter(|(_, desired)| super::listener_set_status::attached(desired))
        .count();
    if attached_sets > 0
        || gateway
            .status
            .as_ref()
            .is_some_and(|s| s.attached_listener_sets.is_some())
    {
        gateway_status.desired["attachedListenerSets"] = serde_json::json!(attached_sets);
    }
    let mut writes = Writes::default();
    writes.record(status::write_gateway_status(&ctx.client, gateway, gateway_status.desired).await);
    for (set, desired) in set_statuses {
        writes.record(status::write_listener_set_status(&ctx.client, set, desired).await);
    }
    // Route entries name the Gateway, not its uid: none from a pass of a
    // Gateway deleted or recreated since.
    let current = ctx
        .cache
        .gateways
        .get(&ObjectRef::new(&key.name).within(&key.namespace))
        .is_some_and(|now| now.metadata.uid == gateway.metadata.uid);
    if gateway_status.routes && current {
        write_route_statuses(
            ctx,
            &key,
            &statuses.listener_sets,
            &statuses.routes,
            &statuses.observed_routes,
            is_programmed,
            &mut writes,
        )
        .await;
        write_policy_statuses(
            ctx,
            &key,
            &statuses.policies,
            &statuses.observed_policies,
            &mut writes,
        )
        .await;
        write_backend_tls_statuses(
            ctx,
            &key,
            &statuses.backend_tls,
            &statuses.observed_backend_tls,
            &mut writes,
        )
        .await;
    }

    if let Some(e) = error {
        return Err(ReconcileError(e));
    }
    if writes.failed {
        // A status PATCH failed (apiserver blip, or a stale read). Without a
        // fast retry the wrong status would sit in the cluster until the slow
        // safety-net requeue.
        return Ok(Action::requeue(Duration::from_secs(10)));
    }

    // Requeue cadence is convergence-driven — see `success_requeue_secs`.
    let all_routes_accepted = statuses.routes.iter().all(|ra| ra.accepted);
    let requeue_secs = if published || writes.patched > 0 {
        crate::metrics::METRICS.reconcile_runs_total.inc();
        success_requeue_secs(is_programmed, all_routes_accepted)
    } else {
        crate::metrics::METRICS.reconcile_skips_total.inc();
        debug!("Gateway {} unchanged: nothing published or written", key);
        skip_requeue_secs(is_programmed, all_routes_accepted)
    };
    let requeue = [
        gateway_status.recheck,
        pending_until.map(|t| t.saturating_duration_since(tokio::time::Instant::now())),
    ]
    .into_iter()
    .flatten()
    .fold(Duration::from_secs(requeue_secs), Duration::min);
    Ok(Action::requeue(requeue))
}

pub(super) async fn reconcile(
    gateway: Arc<Gateway>,
    ctx: Arc<ControllerCtx>,
) -> Result<Action, ReconcileError> {
    match publish(&gateway, &ctx).await {
        Step::Done(action) => Ok(action),
        Step::Continue(pass) => finish(&gateway, &ctx, *pass).await,
    }
}

#[cfg(test)]
mod tests {
    use super::super::testkit::{self, apply, Pipeline};
    use super::*;
    use crate::kubernetes::addresses::NETWORK_ADDRESS_TYPE;
    use gateway_api::experimental::httproutes::v1::HttpRoute;
    use gateway_api::experimental::tcproutes::v1::TcpRoute;

    /// Every observedGeneration in a written status.
    fn observed_generations(v: &serde_json::Value) -> Vec<i64> {
        match v {
            serde_json::Value::Object(map) => map
                .iter()
                .flat_map(|(k, v)| match (k.as_str(), v.as_i64()) {
                    ("observedGeneration", Some(g)) => vec![g],
                    _ => observed_generations(v),
                })
                .collect(),
            serde_json::Value::Array(items) => {
                items.iter().flat_map(observed_generations).collect()
            }
            _ => vec![],
        }
    }

    /// The parameters' trusted sources ride the config the data plane
    /// applies; none set, none sent.
    #[tokio::test]
    async fn trusted_proxy_sources_reach_the_data_plane() {
        use crate::kubernetes::crds::{GatewayParameters, ProxyProtocolParameters, TrustedSource};
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        let served = p.served(&gw).unwrap();
        assert_eq!(served.config.gateway.proxy_protocol, None);

        let mut params = GatewayParameters::new(
            "unmanaged",
            crate::kubernetes::crds::GatewayParametersSpec {
                provisioning: Some(crate::kubernetes::crds::Provisioning::Unmanaged),
                proxy_protocol: Some(ProxyProtocolParameters {
                    trusted_sources: Some(vec![TrustedSource {
                        cidr: Some("10.250.0.0/16".into()),
                        gateway: None,
                    }]),
                }),
                ..Default::default()
            },
        );
        params.metadata.namespace = Some("default".into());
        apply(&mut p.cluster.parameters, params);
        p.pass(&gw).await.unwrap();
        let served = p.served(&gw).unwrap();
        assert_eq!(
            served.config.gateway.proxy_protocol,
            Some(ProxyProtocolConfig {
                trusted_sources: vec!["10.250.0.0/16".into()],
            })
        );
    }

    /// A Gateway recreated under its name: what the previous one's
    /// instances reported is forgotten as the new one publishes.
    #[tokio::test]
    async fn a_recreated_gateway_forgets_the_previous_ones_reports() {
        use super::super::reports::InstanceId;
        let mut p = Pipeline::new();
        let gw = testkit::gateway("target", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        let mut previous = p.ctx.reports.live(&testkit::key(&gw))[0].1.clone();
        assert_eq!(previous.gateway_uid, "target-uid");
        previous.interface_ips = vec!["10.128.0.99".into()];
        p.ctx
            .reports
            .record(&testkit::key(&gw), InstanceId("old-pod".into()), previous);

        let mut again = testkit::gateway("target", 1);
        again.metadata.uid = Some("target-uid-2".into());
        apply(&mut p.cluster.gateways, again.clone());
        p.pass(&again).await.unwrap();
        let live = p.ctx.reports.live(&testkit::key(&again));
        assert!(
            live.iter()
                .all(|(id, r)| id.0 != "old-pod" && r.gateway_uid == "target-uid-2"),
            "{live:?}"
        );
    }

    /// A spec change that leaves the config alone still moves
    /// observedGeneration. The old fingerprint hashed neither the generation
    /// nor the observed status, so this pass wrote nothing.
    #[tokio::test]
    async fn spec_bump_without_config_change_rewrites_observed_generation() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());

        p.pass(&gw).await.unwrap();
        let written = p
            .api
            .status_patch("gateways", "gw")
            .expect("first pass writes");
        let mut gw = testkit::with_gateway_status(gw, &written);

        // Infrastructure labels reach the pod, not the config.
        gw.metadata.generation = Some(2);
        gw.spec.infrastructure = Some(gateway_api::gateways::GatewayInfrastructure {
            labels: Some([("team".to_string(), "a".to_string())].into()),
            ..Default::default()
        });
        apply(&mut p.cluster.gateways, gw.clone());
        p.api.clear();
        p.pass(&gw).await.unwrap();

        let rewritten = p
            .api
            .status_patch("gateways", "gw")
            .expect("observedGeneration must follow the spec");
        let generations = observed_generations(&rewritten["status"]);
        assert!(
            !generations.is_empty() && generations.iter().all(|g| *g == 2),
            "{generations:?}"
        );
    }

    /// A wiped or recreated Gateway status is written again; the echo of
    /// our own write is not. The old fingerprint saw no difference in
    /// either case.
    #[tokio::test]
    async fn wiped_or_recreated_gateway_status_is_rewritten() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());

        p.pass(&gw).await.unwrap();
        let written = p.api.status_patch("gateways", "gw").unwrap();
        let stored = testkit::with_gateway_status(gw, &written);
        apply(&mut p.cluster.gateways, stored.clone());

        p.api.clear();
        p.pass(&stored).await.unwrap();
        assert!(
            p.api.status_patch("gateways", "gw").is_none(),
            "echo of our own write"
        );

        let mut wiped = stored;
        wiped.status = None;
        apply(&mut p.cluster.gateways, wiped.clone());
        p.api.clear();
        p.pass(&wiped).await.unwrap();
        assert!(
            p.api.status_patch("gateways", "gw").is_some(),
            "wiped status healed"
        );

        let mut recreated = testkit::gateway("gw", 1);
        recreated.metadata.uid = Some("gw-uid-2".into());
        apply(&mut p.cluster.gateways, recreated.clone());
        p.api.clear();
        p.pass(&recreated).await.unwrap();
        assert!(
            p.api.status_patch("gateways", "gw").is_some(),
            "recreated Gateway gets status"
        );
    }

    /// Route status is written when it changes and not on the echo of the
    /// write, which the old fingerprint counted as a change. Every write
    /// carries the resourceVersion it was computed from.
    #[tokio::test]
    async fn route_status_writes_only_what_changed() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let route = testkit::http_route("r", &["gw"], 1);
        apply(&mut p.cluster.http_routes, route.clone());

        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("httproutes", "r")
            .expect("route gets status");
        assert_eq!(patch["metadata"]["resourceVersion"], "1");
        let route = testkit::with_route_status(route, &patch);
        apply(&mut p.cluster.http_routes, route.clone());
        let gw = testkit::with_gateway_status(gw, &p.api.status_patch("gateways", "gw").unwrap());
        apply(&mut p.cluster.gateways, gw.clone());

        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patches: Vec<_> = p
            .api
            .requests()
            .into_iter()
            .filter(|r| r.method == "PATCH")
            .map(|r| r.path)
            .collect();
        assert!(patches.is_empty(), "nothing changed: {patches:?}");

        let mut bumped = route;
        bumped.metadata.generation = Some(2);
        apply(&mut p.cluster.http_routes, bumped);
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("httproutes", "r")
            .expect("a spec bump rewrites the route status");
        assert_eq!(patch["metadata"]["resourceVersion"], "2");
        assert!(observed_generations(&patch["status"])
            .iter()
            .all(|g| *g == 2));
    }

    /// A route whose parentRef moved to another Gateway loses our entry for
    /// this one; another controller's entry stays. The route used to drop
    /// out of this Gateway's snapshot, so Accepted=True stayed forever.
    #[tokio::test]
    async fn route_that_moved_away_loses_our_entry() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let mut route = testkit::http_route("r", &["other-gw"], 2);
        route.status = Some(
            serde_json::from_value(serde_json::json!({ "parents": [
                testkit::status_entry(testkit::CONTROLLER, "gw", "parentRef"),
                testkit::status_entry("example.com/other", "gw", "parentRef"),
            ]}))
            .unwrap(),
        );
        apply(&mut p.cluster.http_routes, route);

        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("httproutes", "r")
            .expect("our stale entry is removed");
        let parents = patch["status"]["parents"].as_array().unwrap();
        assert_eq!(parents.len(), 1, "{parents:?}");
        assert_eq!(parents[0]["controllerName"], "example.com/other");
    }

    /// Same for a RateLimitPolicy retargeted to another Gateway.
    #[tokio::test]
    async fn policy_that_moved_away_loses_our_ancestor() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let mut policy = testkit::rate_limit_policy("p", "other-gw");
        policy.status = Some(
            serde_json::from_value(serde_json::json!({ "ancestors": [
                testkit::status_entry(testkit::CONTROLLER, "gw", "ancestorRef"),
            ]}))
            .unwrap(),
        );
        apply(&mut p.cluster.policies, policy);

        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("ratelimitpolicies", "p")
            .expect("our stale ancestor is removed");
        assert_eq!(patch["status"]["ancestors"], serde_json::json!([]));
    }

    /// A GRPCRoute on an HTTP listener is accepted beside HTTPRoutes and
    /// served as a gRPC route, its backend resolved as an HTTP one's.
    #[tokio::test]
    async fn a_grpc_route_attaches_to_an_http_listener() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("echo", "grpc", 9000, serde_json::json!(9000)),
        );
        let route: gateway_api::experimental::grpcroutes::v1::GrpcRoute = serde_json::from_value(serde_json::json!({
            "apiVersion": "gateway.networking.k8s.io/v1",
            "kind": "GRPCRoute",
            "metadata": {"name": "g", "namespace": "default", "generation": 1, "resourceVersion": "1"},
            "spec": {
                "parentRefs": [{"name": "gw"}],
                "rules": [{
                    "matches": [{"method": {"service": "echo.Echo", "method": "Say"}}],
                    "backendRefs": [{"name": "echo", "port": 9000}],
                }],
            },
        }))
        .unwrap();
        apply(&mut p.cluster.grpc_routes, route);

        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("grpcroutes", "g")
            .expect("the route's status");
        let accepted = patch["status"]["parents"][0]["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["type"] == "Accepted")
            .unwrap()
            .clone();
        assert_eq!(accepted["status"], "True", "{accepted}");
        let served = p.served(&gw).unwrap();
        let routes = &served.config.grpc_routes;
        assert_eq!(routes.len(), 1);
        assert_eq!(routes[0].rules[0].backend_refs[0].name, "echo.default.svc");
        assert!(served.config.http_routes.is_empty());
    }

    /// A policy naming a Service the Gateway reaches by a TCPRoute alone
    /// changes no connection: the Gateway is not its ancestor.
    #[tokio::test]
    async fn a_policy_on_a_tcp_backend_has_no_ancestor() {
        let mut p = Pipeline::new();
        let mut gw = testkit::gateway("gw", 1);
        gw.spec.listeners[0].protocol = "TCP".into();
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("web", "tcp", 443, serde_json::json!(8443)),
        );
        let route: TcpRoute = serde_json::from_value(serde_json::json!({
            "apiVersion": "gateway.networking.k8s.io/v1",
            "kind": "TCPRoute",
            "metadata": {"name": "r", "namespace": "default", "generation": 1, "resourceVersion": "1"},
            "spec": {
                "parentRefs": [{"name": "gw"}],
                "rules": [{"backendRefs": [{"name": "web", "port": 443}]}],
            },
        }))
        .unwrap();
        apply(&mut p.cluster.tcp_routes, route);
        apply(
            &mut p.cluster.backend_tls_policies,
            serde_json::from_value(serde_json::json!({
                "metadata": {"name": "p", "namespace": "default", "generation": 1},
                "spec": {
                    "targetRefs": [{"group": "", "kind": "Service", "name": "web"}],
                    "validation": {"hostname": "web.test", "wellKnownCACertificates": "System"},
                },
            }))
            .unwrap(),
        );

        p.pass(&gw).await.unwrap();
        assert_eq!(p.api.status_patch("backendtlspolicies", "p"), None);
    }

    /// A CA read the next try may pass writes nothing and comes back; a
    /// refused one says why on the Gateway.
    #[tokio::test]
    async fn a_ca_read_that_may_pass_next_time_writes_nothing() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("web", "https", 443, serde_json::json!(8443)),
        );
        apply(
            &mut p.cluster.http_routes,
            testkit::with_backend(testkit::http_route("r", &["gw"], 1), "web", 443),
        );
        apply(
            &mut p.cluster.backend_tls_policies,
            serde_json::from_value(serde_json::json!({
                "metadata": {"name": "p", "namespace": "default", "generation": 1},
                "spec": {
                    "targetRefs": [{"group": "", "kind": "Service", "name": "web"}],
                    "validation": {"hostname": "web.test", "caCertificateRefs": [
                        {"group": "", "kind": "ConfigMap", "name": "ca"},
                    ]},
                },
            }))
            .unwrap(),
        );
        apply(
            &mut p.cluster.configmaps,
            serde_json::from_value(serde_json::json!({
                "apiVersion": "meta.k8s.io/v1",
                "kind": "PartialObjectMetadata",
                "metadata": {"name": "ca", "namespace": "default", "resourceVersion": "1"},
            }))
            .unwrap(),
        );
        let path = "/api/v1/namespaces/default/configmaps/ca";
        let status = |code: u16, reason: &str| {
            serde_json::json!({"kind": "Status", "apiVersion": "v1", "status": "Failure",
                               "reason": reason, "code": code, "message": reason})
        };

        p.api.reply_to(path, 503, status(503, "ServiceUnavailable"));
        let retries = || crate::metrics::METRICS.reconcile_retries_total.get();
        let before = retries();
        let action = p.pass(&gw).await.unwrap();
        assert!(retries() > before, "a retry is counted");
        assert_ne!(action, Action::await_change(), "it comes back");
        assert!(
            p.api.requests().iter().all(|r| r.method != "PATCH"),
            "nothing written: {:?}",
            p.api.requests()
        );

        p.api.clear();
        p.api.reply_to(path, 403, status(403, "Forbidden"));
        p.pass(&gw).await.unwrap_err();
        let programmed = gateway_programmed(&p, "gw");
        assert_eq!(programmed["status"], "False");
        assert!(
            programmed["message"]
                .as_str()
                .unwrap()
                .contains("CA bundles"),
            "{programmed}"
        );
    }

    /// A policy's CA ConfigMap, cached by metadata, is fetched by name and
    /// judged: a CA accepts the policy, a ConfigMap without one refuses it.
    #[tokio::test]
    async fn a_policys_ca_configmap_is_fetched_and_judged() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("web", "https", 443, serde_json::json!(8443)),
        );
        apply(
            &mut p.cluster.http_routes,
            testkit::with_backend(testkit::http_route("r", &["gw"], 1), "web", 443),
        );
        apply(
            &mut p.cluster.backend_tls_policies,
            serde_json::from_value(serde_json::json!({
                "metadata": {"name": "p", "namespace": "default", "generation": 1},
                "spec": {
                    "targetRefs": [{"group": "", "kind": "Service", "name": "web"}],
                    "validation": {"hostname": "web.test", "caCertificateRefs": [
                        {"group": "", "kind": "ConfigMap", "name": "ca"},
                    ]},
                },
            }))
            .unwrap(),
        );
        let meta = |version: &str| {
            serde_json::from_value(serde_json::json!({
                "apiVersion": "meta.k8s.io/v1",
                "kind": "PartialObjectMetadata",
                "metadata": {"name": "ca", "namespace": "default", "resourceVersion": version},
            }))
            .unwrap()
        };
        let configmap = |version: &str, data: serde_json::Value| {
            serde_json::json!({
                "apiVersion": "v1",
                "kind": "ConfigMap",
                "metadata": {"name": "ca", "namespace": "default", "resourceVersion": version},
                "data": data,
            })
        };
        let mut ca = rcgen::CertificateParams::new(vec!["ca.test".into()]).unwrap();
        ca.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);
        let pem = ca
            .self_signed(&rcgen::KeyPair::generate().unwrap())
            .unwrap()
            .pem();
        let path = "/api/v1/namespaces/default/configmaps/ca";
        let accepted = |p: &Pipeline| {
            let patch = p
                .api
                .status_patch("backendtlspolicies", "p")
                .expect("a status write");
            patch["status"]["ancestors"][0]["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["type"] == "Accepted")
                .map(|c| (c["status"].clone(), c["reason"].clone()))
                .unwrap()
        };

        apply(&mut p.cluster.configmaps, meta("1"));
        p.api.reply_to(
            path,
            200,
            configmap("1", serde_json::json!({"ca.crt": pem})),
        );
        p.pass(&gw).await.unwrap();
        assert_eq!(accepted(&p), ("True".into(), "Accepted".into()));
        assert!(p
            .api
            .requests()
            .iter()
            .any(|r| r.method == "GET" && r.path == path));

        p.api.clear();
        apply(&mut p.cluster.configmaps, meta("2"));
        p.api
            .reply_to(path, 200, configmap("2", serde_json::json!({"other": "x"})));
        p.pass(&gw).await.unwrap();
        assert_eq!(
            accepted(&p),
            ("False".into(), "NoValidCACertificate".into())
        );
    }

    /// A served route edited to ask for what the proxy does not do forwards
    /// no more, and says why. With the standard types its edit did not
    /// decode, and the last version went on being served. PartiallyInvalid
    /// is there while a rule fails beside a good one, and gone after.
    #[tokio::test]
    async fn a_route_edited_to_ask_the_unsupported_stops_being_served() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("web", "http", 80, serde_json::json!(8080)),
        );
        apply(
            &mut p.cluster.http_routes,
            testkit::with_backend(testkit::http_route("r", &["gw"], 1), "web", 80),
        );
        p.pass(&gw).await.unwrap();
        assert_eq!(p.served(&gw).unwrap().config.http_routes.len(), 1);

        let mut edited = testkit::with_backend(testkit::http_route("r", &["gw"], 2), "web", 80);
        edited.spec.rules.as_mut().unwrap()[0].filters = Some(vec![serde_json::from_value(
            serde_json::json!({"type": "ExternalAuth", "externalAuth": {
                "protocol": "HTTP", "backendRef": {"name": "auth", "port": 8080}}}),
        )
        .unwrap()]);
        apply(&mut p.cluster.http_routes, edited.clone());
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("httproutes", "r")
            .expect("the route's status");
        let condition = |patch: &serde_json::Value, kind: &str| {
            let conditions = patch["status"]["parents"][0]["conditions"].as_array();
            let found = conditions.unwrap().iter().find(|c| c["type"] == kind);
            found.map(|c| (c["status"].clone(), c["reason"].clone()))
        };
        let is = |status: &str, reason: &str| Some((status.into(), reason.into()));
        assert_eq!(
            condition(&patch, "Accepted"),
            is("False", "UnsupportedValue")
        );
        assert_eq!(condition(&patch, "PartiallyInvalid"), None);
        let rules = p.served(&gw).unwrap().config.http_routes[0].rules.clone();
        assert!(rules[0].backend_refs.is_empty() && rules[0].filters.is_empty());

        let good = testkit::with_backend(testkit::http_route("r", &["gw"], 3), "web", 80);
        let mut mixed = good.clone();
        let rules = mixed.spec.rules.as_mut().unwrap();
        rules.extend(edited.spec.rules.unwrap());
        apply(&mut p.cluster.http_routes, mixed);
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patch = p.api.status_patch("httproutes", "r").expect("the status");
        assert_eq!(condition(&patch, "Accepted"), is("True", "Accepted"));
        assert_eq!(
            condition(&patch, "PartiallyInvalid"),
            is("True", "UnsupportedValue")
        );

        let mut good = good;
        good.metadata.generation = Some(4);
        apply(&mut p.cluster.http_routes, good);
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patch = p.api.status_patch("httproutes", "r").expect("the status");
        assert_eq!(condition(&patch, "Accepted"), is("True", "Accepted"));
        assert_eq!(condition(&patch, "PartiallyInvalid"), None);
    }

    /// A ListenerSet the Gateway admits adds its listeners to what is
    /// served, under names of their own; one it does not admit adds none.
    /// The Gateway's status lists its own listeners only.
    #[tokio::test]
    async fn an_admitted_listener_set_is_served_with_the_gateway() {
        let mut p = Pipeline::new();
        let mut gw = testkit::gateway("gw", 1);
        gw.spec.listeners[0].port = 80;
        apply(&mut p.cluster.gateways, gw.clone());
        let set = |name: &str, port: i32| -> gateway_api::listenersets::ListenerSet {
            serde_json::from_value(serde_json::json!({
                "apiVersion": "gateway.networking.k8s.io/v1",
                "kind": "ListenerSet",
                "metadata": {"name": name, "namespace": "default", "generation": 1},
                "spec": {
                    "parentRef": {"name": "gw"},
                    "listeners": [{"name": "extra", "port": port, "protocol": "HTTP"}],
                },
            }))
            .unwrap()
        };
        apply(&mut p.cluster.listener_sets, set("web", 8081));

        p.pass(&gw).await.unwrap();
        let names = |p: &Pipeline| -> Vec<String> {
            p.served(&gw)
                .unwrap()
                .config
                .gateway
                .listeners
                .iter()
                .map(|l| l.name.clone())
                .collect()
        };
        assert_eq!(names(&p), ["http"], "not admitted: allowedListeners unset");

        let mut admitting = testkit::gateway("gw", 2);
        admitting.spec.listeners[0].port = 80;
        admitting.spec.allowed_listeners = Some(
            serde_json::from_value(serde_json::json!({"namespaces": {"from": "Same"}})).unwrap(),
        );
        apply(&mut p.cluster.gateways, admitting.clone());
        p.api.clear();
        p.pass(&admitting).await.unwrap();
        assert_eq!(names(&p), ["http", "ls/default/web/extra"]);
        let patch = p
            .api
            .status_patch("gateways", "gw")
            .expect("the Gateway's status");
        let listed: Vec<_> = patch["status"]["listeners"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].clone())
            .collect();
        assert_eq!(listed, ["http"], "a set's listener is the set's to report");
        assert_eq!(patch["status"]["attachedListenerSets"], 1);
        let set = p
            .api
            .status_patch("listenersets", "web")
            .expect("the set's status");
        let conditions: HashMap<String, serde_json::Value> = set["status"]["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["type"].as_str().unwrap().to_string(), c.clone()))
            .collect();
        assert_eq!(conditions["Accepted"]["status"], "True", "{set}");
        assert_eq!(set["status"]["listeners"][0]["name"], "extra", "{set}");
    }

    /// Client certificates asked for on a live Gateway close its HTTPS
    /// listeners, a ListenerSet's too: data planes went on serving them to
    /// anyone.
    #[tokio::test]
    async fn listeners_that_want_client_certificates_leave_the_data_plane() {
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let mut p = Pipeline::new();
        let cert = rcgen::generate_simple_self_signed(vec!["a.test".to_string()]).unwrap();
        let pem = [
            ("tls.crt", cert.cert.pem()),
            ("tls.key", cert.signing_key.serialize_pem()),
        ];
        let mut secret = k8s_openapi::api::core::v1::Secret::default();
        secret.metadata.name = Some("cert".into());
        secret.metadata.namespace = Some("default".into());
        secret.data = Some(
            pem.map(|(k, v)| (k.to_string(), k8s_openapi::ByteString(v.into_bytes())))
                .into(),
        );
        apply(&mut p.cluster.secrets, secret);
        let https = |name: &str, port: i32| {
            serde_json::json!({
                "name": name, "port": port, "protocol": "HTTPS",
                "tls": {"certificateRefs": [{"name": "cert"}]},
                "allowedRoutes": {"kinds": [{"kind": "HTTPRoute"}]},
            })
        };
        let set = serde_json::json!({
            "metadata": {"name": "web", "namespace": "default", "generation": 1},
            "spec": {"parentRef": {"name": "gw"}, "listeners": [https("extra", 8443)]},
        });
        apply(
            &mut p.cluster.listener_sets,
            serde_json::from_value(set).unwrap(),
        );
        let gateway = |generation: i64, tls: serde_json::Value| {
            let mut gw = testkit::gateway("gw", generation);
            let more = serde_json::from_value(https("https", 443)).unwrap();
            gw.spec.listeners.push(more);
            let same = serde_json::json!({"namespaces": {"from": "Same"}});
            gw.spec.allowed_listeners = Some(serde_json::from_value(same).unwrap());
            gw.spec.tls = serde_json::from_value(tls).unwrap();
            gw
        };
        let names = |p: &Pipeline, gw: &Gateway| -> Vec<String> {
            let served = p.served(gw).unwrap();
            let listeners = served.config.gateway.listeners.iter();
            listeners.map(|l| l.name.clone()).collect()
        };

        let gw = gateway(1, serde_json::Value::Null);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert_eq!(names(&p, &gw), ["http", "https", "ls/default/web/extra"]);

        let ca = serde_json::json!({"group": "", "kind": "ConfigMap", "name": "ca"});
        let validation = serde_json::json!({"validation": {
            "caCertificateRefs": [ca], "mode": "AllowInsecureFallback",
        }});
        let gw = gateway(2, serde_json::json!({"frontend": {"default": validation}}));
        apply(&mut p.cluster.gateways, gw.clone());
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(names(&p, &gw), ["http"]);
        for (kind, name, listener) in [("gateways", "gw", 1), ("listenersets", "web", 0)] {
            let patch = p.api.status_patch(kind, name).unwrap();
            let refused = &patch["status"]["listeners"][listener];
            assert_eq!(
                refused["supportedKinds"],
                serde_json::json!([]),
                "{refused}"
            );
            let conditions = refused["conditions"].as_array().unwrap();
            let accepted = conditions.iter().find(|c| c["type"] == "Accepted").unwrap();
            assert_eq!(accepted["reason"], "UnsupportedValue", "{refused}");
            let refs = conditions.iter().find(|c| c["type"] == "ResolvedRefs");
            assert_eq!(refs.unwrap()["status"], "True", "{refused}");
        }
    }

    /// A route naming a ListenerSet attaches to the set's listeners alone,
    /// and its status names the set; one naming the Gateway never reaches
    /// them; a section the set has not is no parent.
    #[tokio::test]
    async fn a_route_naming_a_listener_set_attaches_to_its_listeners() {
        let mut p = Pipeline::new();
        let mut gw = testkit::gateway("gw", 1);
        gw.spec.listeners[0].port = 80;
        gw.spec.allowed_listeners = Some(
            serde_json::from_value(serde_json::json!({"namespaces": {"from": "Same"}})).unwrap(),
        );
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.listener_sets,
            serde_json::from_value(serde_json::json!({
                "apiVersion": "gateway.networking.k8s.io/v1",
                "kind": "ListenerSet",
                "metadata": {"name": "web", "namespace": "default", "generation": 1},
                "spec": {
                    "parentRef": {"name": "gw"},
                    "listeners": [{"name": "extra", "port": 8081, "protocol": "HTTP"}],
                },
            }))
            .unwrap(),
        );
        let route = |name: &str, parent: serde_json::Value| -> HttpRoute {
            serde_json::from_value(serde_json::json!({
                "apiVersion": "gateway.networking.k8s.io/v1",
                "kind": "HTTPRoute",
                "metadata": {"name": name, "namespace": "default", "generation": 1, "resourceVersion": "1"},
                "spec": {"parentRefs": [parent], "rules": [{}]},
            }))
            .unwrap()
        };
        apply(
            &mut p.cluster.http_routes,
            route(
                "on-set",
                serde_json::json!({"kind": "ListenerSet", "name": "web", "sectionName": "extra"}),
            ),
        );
        apply(
            &mut p.cluster.http_routes,
            route("on-gw", serde_json::json!({"name": "gw"})),
        );
        apply(
            &mut p.cluster.http_routes,
            route(
                "no-section",
                serde_json::json!({"kind": "ListenerSet", "name": "web", "sectionName": "nope"}),
            ),
        );

        p.pass(&gw).await.unwrap();
        let parent = |name: &str| {
            let patch = p
                .api
                .status_patch("httproutes", name)
                .expect("a status write");
            patch["status"]["parents"][0].clone()
        };
        let accepted = |entry: &serde_json::Value| {
            entry["conditions"]
                .as_array()
                .unwrap()
                .iter()
                .find(|c| c["type"] == "Accepted")
                .map(|c| (c["status"].clone(), c["reason"].clone()))
                .unwrap()
        };
        let on_set = parent("on-set");
        assert_eq!(on_set["parentRef"]["kind"], "ListenerSet");
        assert_eq!(on_set["parentRef"]["name"], "web");
        assert_eq!(accepted(&on_set), ("True".into(), "Accepted".into()));
        assert_eq!(
            accepted(&parent("on-gw")),
            ("True".into(), "Accepted".into())
        );
        assert_eq!(
            accepted(&parent("no-section")),
            ("False".into(), "NoMatchingParent".into())
        );

        // Each served on its own parent's listener.
        let served = p.served(&gw).unwrap();
        let mut on: Vec<String> = served
            .config
            .http_routes
            .iter()
            .flat_map(|r| r.parent_refs.iter())
            .filter_map(|pr| pr.section_name.clone())
            .collect();
        on.sort();
        assert_eq!(on, ["http", "ls/default/web/extra"]);
    }

    /// A BackendTLSPolicy naming a Service the Gateway routes to gets the
    /// Gateway as an ancestor, with Accepted and ResolvedRefs; one that
    /// moved to a Service the Gateway does not use loses our entry.
    #[tokio::test]
    async fn a_backend_tls_policy_gets_its_gateway_as_ancestor() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("web", "https", 443, serde_json::json!(8443)),
        );
        apply(
            &mut p.cluster.http_routes,
            testkit::with_backend(testkit::http_route("r", &["gw"], 1), "web", 443),
        );
        let policy = |name: &str, target: &str| {
            serde_json::from_value::<gateway_api::backendtlspolicies::BackendTlsPolicy>(
                serde_json::json!({
                    "metadata": {"name": name, "namespace": "default", "generation": 2},
                    "spec": {
                        "targetRefs": [{"group": "", "kind": "Service", "name": target}],
                        "validation": {"hostname": "web.test", "wellKnownCACertificates": "System"},
                    },
                }),
            )
            .unwrap()
        };
        apply(&mut p.cluster.backend_tls_policies, policy("p", "web"));
        let mut moved = policy("moved", "elsewhere");
        moved.status = Some(
            serde_json::from_value(serde_json::json!({ "ancestors": [
                testkit::status_entry(testkit::CONTROLLER, "gw", "ancestorRef"),
            ]}))
            .unwrap(),
        );
        apply(&mut p.cluster.backend_tls_policies, moved);

        p.pass(&gw).await.unwrap();
        let patch = p
            .api
            .status_patch("backendtlspolicies", "p")
            .expect("the policy's ancestor entry");
        let ancestors = patch["status"]["ancestors"].as_array().unwrap();
        assert_eq!(ancestors.len(), 1, "{ancestors:?}");
        assert_eq!(ancestors[0]["ancestorRef"]["name"], "gw");
        let conditions: HashMap<String, serde_json::Value> = ancestors[0]["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["type"].as_str().unwrap().to_string(), c.clone()))
            .collect();
        assert_eq!(conditions["Accepted"]["status"], "True");
        assert_eq!(conditions["ResolvedRefs"]["status"], "True");
        assert_eq!(conditions["Accepted"]["observedGeneration"], 2);
        let stale = p
            .api
            .status_patch("backendtlspolicies", "moved")
            .expect("our stale ancestor is removed");
        assert_eq!(stale["status"]["ancestors"], serde_json::json!([]));
    }

    /// Listener conditions of the first `status_patch` for `gw`, by type.
    fn listener_conditions(patch: &serde_json::Value) -> HashMap<String, serde_json::Value> {
        listener_conditions_of(patch, 0)
    }

    fn listener_conditions_of(
        patch: &serde_json::Value,
        listener: usize,
    ) -> HashMap<String, serde_json::Value> {
        patch["status"]["listeners"][listener]["conditions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| (c["type"].as_str().unwrap().to_string(), c.clone()))
            .collect()
    }

    /// A listener whose port cannot be bound is not Programmed. It used to
    /// report Programmed=True from the spec alone.
    #[test]
    fn unbound_listener_is_not_programmed() {
        alone("unbound_listener_is_not_programmed", async {
            let held = std::net::TcpListener::bind(("0.0.0.0", free_port())).unwrap();
            let mut p = Pipeline::new();
            let mut gw = testkit::gateway("gw", 1);
            gw.spec.listeners[0].port = held.local_addr().unwrap().port().into();
            apply(&mut p.cluster.gateways, gw.clone());

            p.pass(&gw).await.unwrap();
            let patch = p.api.status_patch("gateways", "gw").unwrap();
            let programmed = &listener_conditions(&patch)["Programmed"];
            assert_eq!(programmed["status"], "False", "{programmed}");
            assert_eq!(programmed["reason"], "Pending");
            assert!(
                programmed["message"]
                    .as_str()
                    .unwrap()
                    .contains("not bound"),
                "{programmed}"
            );

            // Once the port frees up, the bind retry programs it.
            drop(held);
            let gw = testkit::with_gateway_status(gw, &patch);
            apply(&mut p.cluster.gateways, gw.clone());
            p.api.clear();
            p.pass(&gw).await.unwrap();
            let patch = p.api.status_patch("gateways", "gw").unwrap();
            assert_eq!(listener_conditions(&patch)["Programmed"]["status"], "True");
        });
    }

    /// This host's first IPv4 address off loopback: one a Gateway can name.
    fn local_ipv4() -> Option<String> {
        crate::dataplane::addresses::local_interface_ips()
            .into_iter()
            .find(|ip| ip.parse::<std::net::Ipv4Addr>().is_ok())
    }

    fn free_port() -> u16 {
        crate::proxy::data_plane::test_ports::wildcard()
    }

    fn with_addresses(mut gw: Gateway, generation: i64, addrs: &[(&str, &str)]) -> Gateway {
        gw.metadata.generation = Some(generation);
        gw.spec.addresses = Some(
            addrs
                .iter()
                .map(|(kind, value)| gateway_api::gateways::GatewayAddresses {
                    r#type: Some(kind.to_string()),
                    value: Some(value.to_string()),
                })
                .collect(),
        );
        gw
    }

    /// Passes `gw` as its `generation`-th spec, with `addrs` for
    /// spec.addresses; returns its first listener's Programmed condition.
    async fn pass_with(
        p: &mut Pipeline,
        gw: &Gateway,
        generation: i64,
        addrs: &[(&str, &str)],
    ) -> serde_json::Value {
        let gw = with_addresses(gw.clone(), generation, addrs);
        apply(&mut p.cluster.gateways, gw.clone());
        p.api.clear();
        p.pass(&gw).await.unwrap();
        let patch = p.api.status_patch("gateways", "gw").unwrap();
        listener_conditions(&patch)["Programmed"].clone()
    }

    /// Runs `test` in a process of its own, on a current-thread runtime.
    /// These tests close a socket and bind an overlapping one in one pass,
    /// and a child another test spawns holds this process's sockets until
    /// its exec.
    fn alone(name: &str, test: impl std::future::Future<Output = ()>) {
        if crate::proxy::test_util::in_own_process(module_path!(), name) {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(test);
        }
    }

    /// A Gateway named `name` with its one listener on `port`.
    fn gateway_on(name: &str, port: u16) -> Gateway {
        let mut gw = testkit::gateway(name, 1);
        gw.spec.listeners[0].port = port.into();
        gw
    }

    /// A Gateway that gains a local address moves its listener off the
    /// wildcard in one pass. The wildcard stayed bound beside the address:
    /// open on every interface, while Programmed.
    #[test]
    fn a_listener_leaves_the_wildcard_for_an_address_in_one_pass() {
        alone(
            "a_listener_leaves_the_wildcard_for_an_address_in_one_pass",
            async {
                // Accepting a probe builds a backend pool: rustls needs its provider.
                let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
                let Some(ip) = local_ipv4() else {
                    return; // no address off loopback to name
                };
                let port = free_port();
                let accepts = |addr: &str| std::net::TcpStream::connect((addr, port)).is_ok();
                let mut p = Pipeline::new();
                let gw = gateway_on("gw", port);

                let programmed = pass_with(&mut p, &gw, 1, &[]).await;
                assert_eq!(programmed["status"], "True", "{programmed}");
                assert!(accepts("127.0.0.1"));

                let address = [("IPAddress", ip.as_str())];
                let programmed = pass_with(&mut p, &gw, 2, &address).await;
                assert_eq!(programmed["status"], "True", "{programmed}");
                assert!(accepts(&ip));
                assert!(!accepts("127.0.0.1"), "the wildcard is closed");
            },
        );
    }

    /// And back. The wildcard bind failed against the specific socket,
    /// still open until its accept loop saw the cancel, and the port stayed
    /// dark until a later pass.
    #[test]
    fn a_listener_leaves_an_address_for_the_wildcard_in_one_pass() {
        alone(
            "a_listener_leaves_an_address_for_the_wildcard_in_one_pass",
            async {
                // Accepting a probe builds a backend pool: rustls needs its provider.
                let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
                let Some(ip) = local_ipv4() else {
                    return; // no address off loopback to name
                };
                let port = free_port();
                let accepts = |addr: &str| std::net::TcpStream::connect((addr, port)).is_ok();
                let mut p = Pipeline::new();
                let gw = gateway_on("gw", port);

                let address = [("IPAddress", ip.as_str())];
                let programmed = pass_with(&mut p, &gw, 1, &address).await;
                assert_eq!(programmed["status"], "True", "{programmed}");
                assert!(!accepts("127.0.0.1"));

                let programmed = pass_with(&mut p, &gw, 2, &[]).await;
                assert_eq!(programmed["status"], "True", "{programmed}");
                assert!(accepts("127.0.0.1"), "the wildcard is bound in this pass");
            },
        );
    }

    const NAD_UDN_A: &str =
        "/apis/k8s.cni.cncf.io/v1/namespaces/default/network-attachment-definitions/udn-a";

    /// NetworkAttachmentDefinition udn-a in `default`, on `subnet`.
    fn nad_udn_a(subnet: &str) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "k8s.cni.cncf.io/v1",
            "kind": "NetworkAttachmentDefinition",
            "metadata": {"name": "udn-a", "namespace": "default"},
            "spec": {
                "config": serde_json::json!({"cniVersion": "0.3.1", "subnets": subnet}).to_string(),
            },
        })
    }

    fn nad_unreadable(p: &Pipeline) {
        p.api.reply_to(
            NAD_UDN_A,
            500,
            serde_json::json!({
                "kind": "Status", "apiVersion": "v1", "status": "Failure",
                "reason": "InternalError", "code": 500,
                "message": "etcdserver: request timed out",
            }),
        );
    }

    /// A NetworkAttachmentDefinition that cannot be read keeps its network's
    /// last CIDRs. An apiserver blip used to close every listener of the
    /// Gateway.
    #[test]
    fn a_failed_network_read_keeps_the_last_ip() {
        alone("a_failed_network_read_keeps_the_last_ip", async {
            // Accepting a probe builds a backend pool: rustls needs its provider.
            let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
            let Some(ip) = local_ipv4() else {
                return; // no address off loopback to name
            };
            let port = free_port();
            let accepts = |addr: &str| std::net::TcpStream::connect((addr, port)).is_ok();
            let mut p = Pipeline::new();
            p.api
                .reply_to(NAD_UDN_A, 200, nad_udn_a(&format!("{ip}/32")));
            let gw = gateway_on("gw", port);
            let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];

            let programmed = pass_with(&mut p, &gw, 1, &network).await;
            assert_eq!(programmed["status"], "True", "{programmed}");
            assert!(accepts(&ip));

            nad_unreadable(&p);
            let programmed = pass_with(&mut p, &gw, 2, &network).await;
            assert_eq!(programmed["status"], "True", "{programmed}");
            assert!(accepts(&ip), "still bound");
        });
    }

    /// A NetworkAttachmentDefinition never read publishes nothing, as no
    /// read said the network is gone: a first pass published the Gateway
    /// bound nowhere, a later one replaced the snapshot served. A read that
    /// may pass next time writes no status either: it says nothing of the
    /// Gateway.
    #[tokio::test]
    async fn an_unread_network_publishes_nothing() {
        let mut p = Pipeline::new();
        nad_unreadable(&p);
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        let gw = with_addresses(testkit::gateway("gw", 1), 1, &network);
        apply(&mut p.cluster.gateways, gw.clone());
        assert!(p.pass(&gw).await.is_ok(), "a read that may pass comes back");
        assert!(p.served(&gw).is_none());
        assert_eq!(
            p.api.status_patch("gateways", "gw"),
            None,
            "nothing written"
        );

        let gw = with_addresses(testkit::gateway("gw", 1), 2, &[]);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        let served = p.served(&gw).unwrap();
        let gw = with_addresses(gw, 3, &network);
        apply(&mut p.cluster.gateways, gw.clone());
        assert!(p.pass(&gw).await.is_ok());
        assert!(
            Arc::ptr_eq(&served, &p.served(&gw).unwrap()),
            "the served snapshot stays"
        );
    }

    /// A NetworkAttachmentDefinition the controller may not read never
    /// will: the Gateway says why.
    #[tokio::test]
    async fn a_refused_network_read_says_why() {
        let mut p = Pipeline::new();
        p.api.reply_to(
            NAD_UDN_A,
            403,
            serde_json::json!({
                "kind": "Status", "apiVersion": "v1", "status": "Failure",
                "reason": "Forbidden", "code": 403, "message": "forbidden",
            }),
        );
        let gw = with_addresses(
            testkit::gateway("gw", 1),
            1,
            &[(NETWORK_ADDRESS_TYPE, "udn-a")],
        );
        apply(&mut p.cluster.gateways, gw.clone());
        assert!(p.pass(&gw).await.is_err());
        assert!(p.served(&gw).is_none());
        assert_eq!(gateway_programmed(&p, "gw")["status"], "False");
    }

    /// An edge on udn-a naming Gateway `target` serves where `target`'s
    /// instances bound on udn-a. It wakes when that moves (an address, the
    /// target's spec, the target gone), never on the target's other report
    /// churn.
    #[tokio::test]
    async fn an_edge_follows_where_its_gateway_backend_bound() {
        use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Transport};
        let mut p = Pipeline::new();
        let mut wakes = p.ctx.backends.wakes().unwrap();
        let mut woken = move || {
            let mut out = vec![];
            while let Ok(key) = wakes.try_recv() {
                out.push(key);
            }
            out
        };
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        let on_port = |port: i32, generation: i64| {
            let mut target = with_addresses(testkit::gateway("target", 1), generation, &network);
            target.spec.listeners[0].port = port;
            target
        };
        let target = on_port(80, 1);
        apply(&mut p.cluster.gateways, target.clone());
        p.pass(&target).await.unwrap();
        let report = |applied: &str, ip: &str| InstanceReport {
            applied: applied.into(),
            listeners: vec![ListenerReport {
                name: "http".into(),
                endpoints: vec![EndpointReport {
                    address: None,
                    port: 8000,
                    transport: Transport::Tcp,
                    bound: true,
                    error: None,
                }],
            }],
            interface_ips: vec![ip.into(), "10.250.9.9".into()],
            networks: [("udn-a".to_string(), ip.to_string())].into(),
            ..Default::default()
        };
        let reported = |p: &Pipeline, r: InstanceReport| {
            p.ctx.reports.record(
                &testkit::key(&target),
                super::super::reports::InstanceId("pod-a".into()),
                InstanceReport {
                    gateway_uid: target.uid().unwrap(),
                    ..r
                },
            );
            super::super::report_trigger(
                &p.ctx,
                super::super::reports::Trigger {
                    gateway: testkit::key(&target),
                    dns_moved: false,
                },
            );
        };
        reported(&p, report("v1", "10.250.0.7"));

        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        let mut route = testkit::http_route("r", &["edge"], 1);
        route.spec.rules = Some(vec![serde_json::from_value(serde_json::json!({
            "backendRefs": [{"group": "gateway.networking.k8s.io", "kind": "Gateway",
                             "name": "target", "port": 80}],
        }))
        .unwrap()]);
        apply(&mut p.cluster.http_routes, route);
        p.pass(&edge).await.unwrap();
        let served = p.served(&edge).unwrap();
        assert_eq!(
            served.backends.external_names,
            [crate::sync::ExternalName {
                host: "target.default.gateway".into(),
                port: 80,
                targets: vec![("10.250.0.7".into(), 8000)],
            }],
            "its udn-a address alone, not 10.250.9.9"
        );
        assert_eq!(
            p.ctx.backends.dependents(&testkit::key(&target)),
            [testkit::key(&edge)]
        );
        let edge_key = testkit::key(&edge);
        woken();

        reported(&p, report("v2", "10.250.0.7"));
        assert!(woken().is_empty(), "a new version alone");

        reported(&p, report("v2", "10.250.0.8"));
        assert_eq!(woken(), std::slice::from_ref(&edge_key), "an address moved");

        let target = on_port(81, 2);
        apply(&mut p.cluster.gateways, target.clone());
        p.pass(&target).await.unwrap();
        assert_eq!(
            woken(),
            std::slice::from_ref(&edge_key),
            "its spec moved a listener"
        );

        p.delete(&target).await;
        assert_eq!(woken(), [edge_key], "it is gone");
    }

    /// Right after taking the lead, a Gateway this controller has not
    /// heard from yet is marked pending, never left out as if spec dropped
    /// it: its trusters and edges keep what they served for one hold. What
    /// spec does drop goes at once, inside the window too. After the window
    /// nothing is pending, and a takeover opens a new one.
    #[tokio::test]
    async fn after_taking_the_lead_an_unheard_trusted_gateway_is_pending() {
        use super::super::reports::{InstanceId, Trigger};
        use crate::kubernetes::crds::{
            GatewayParameters, GatewayParametersSpec, Provisioning, ProxyProtocolParameters,
            TrustedGateway, TrustedSource,
        };
        use crate::sync::{InstanceReport, TrustedFrom};

        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        let parameters = |trusting: bool| {
            let mut params = GatewayParameters::new(
                "unmanaged",
                GatewayParametersSpec {
                    provisioning: Some(Provisioning::Unmanaged),
                    proxy_protocol: trusting.then(|| ProxyProtocolParameters {
                        trusted_sources: Some(vec![TrustedSource {
                            cidr: None,
                            gateway: Some(TrustedGateway {
                                namespace: "default".into(),
                                name: "edge".into(),
                            }),
                        }]),
                    }),
                    ..Default::default()
                },
            );
            params.metadata.namespace = Some("default".into());
            params
        };
        apply(&mut p.cluster.parameters, parameters(true));
        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        let project = with_addresses(testkit::gateway("project", 1), 1, &network);
        apply(&mut p.cluster.gateways, project.clone());
        let pending = |p: &Pipeline| -> Vec<(String, String)> {
            p.served(&project)
                .unwrap()
                .pending
                .trusted
                .iter()
                .map(|t| (t.gateway.clone(), t.uid.clone()))
                .collect()
        };
        let edge_as = |uid: &str| vec![("default/edge".to_string(), uid.to_string())];

        p.pass(&project).await.unwrap();
        assert_eq!(
            pending(&p),
            edge_as("edge-uid"),
            "edge neither served nor heard"
        );
        assert_eq!(
            p.served(&project).unwrap().config.gateway.proxy_protocol,
            None
        );

        // Published, its data plane not yet heard from.
        let _ = publish(&edge, &p.ctx).await;
        p.pass(&project).await.unwrap();
        assert_eq!(
            pending(&p),
            edge_as("edge-uid"),
            "served, but not heard from"
        );

        p.ctx.reports.record(
            &testkit::key(&edge),
            InstanceId("edge-pod".into()),
            InstanceReport {
                gateway_uid: edge.uid().unwrap(),
                interface_ips: vec!["10.250.0.9".into()],
                networks: [("udn-a".to_string(), "10.250.0.9".to_string())].into(),
                ..Default::default()
            },
        );
        super::super::report_trigger(
            &p.ctx,
            Trigger {
                gateway: testkit::key(&edge),
                dns_moved: false,
            },
        );
        p.pass(&project).await.unwrap();
        let served = p.served(&project).unwrap();
        assert!(served.pending.is_empty(), "heard from");
        assert_eq!(
            served.trusted_from,
            [TrustedFrom {
                gateway: "default/edge".into(),
                uid: "edge-uid".into(),
                sources: vec!["10.250.0.9/32".into()],
            }]
        );

        // Recreated under the same name: another Gateway, pending under its
        // own uid, so nothing trusted for the old one is kept for it.
        p.delete(&edge).await;
        let mut edge = edge.clone();
        edge.metadata.uid = Some("edge-uid-2".into());
        apply(&mut p.cluster.gateways, edge.clone());
        p.pass(&project).await.unwrap();
        assert_eq!(pending(&p), edge_as("edge-uid-2"));
        assert!(p.served(&project).unwrap().trusted_from.is_empty());

        apply(&mut p.cluster.parameters, parameters(false));
        p.pass(&project).await.unwrap();
        let served = p.served(&project).unwrap();
        assert!(
            served.pending.is_empty() && served.trusted_from.is_empty(),
            "a trustedSources entry removed inside the window drops at once"
        );
        assert_eq!(served.config.gateway.proxy_protocol, None);

        apply(&mut p.cluster.parameters, parameters(true));
        p.ctx.reports.retain(|k| *k != testkit::key(&edge));
        p.pass(&project).await.unwrap();
        assert_eq!(pending(&p), edge_as("edge-uid-2"), "unheard, window open");

        p.ctx.leader.led_for(HOLD + Duration::from_secs(1));
        p.pass(&project).await.unwrap();
        assert!(pending(&p).is_empty(), "the window passed: nothing pending");

        p.ctx.leader.take_over();
        p.pass(&project).await.unwrap();
        assert_eq!(
            pending(&p),
            edge_as("edge-uid-2"),
            "a takeover opens a new window"
        );
    }

    /// The same for Gateway backends: an unheard target is pending, while
    /// a deleted backendRef, a revoked ReferenceGrant or a deleted target
    /// drops at once. A Gateway naming no Gateway marks nothing.
    #[tokio::test]
    async fn after_taking_the_lead_an_unheard_gateway_backend_is_pending() {
        use crate::sync::PendingBackend;
        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        p.api.reply_to(
            "/apis/k8s.cni.cncf.io/v1/namespaces/projects/network-attachment-definitions/udn-a",
            200,
            nad_udn_a("10.250.0.0/16"),
        );
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        // Never passed: not served, not heard from.
        let mut target = with_addresses(testkit::gateway("target", 1), 1, &network);
        target.metadata.namespace = Some("projects".into());
        target.spec.listeners[0].port = 80;
        apply(&mut p.cluster.gateways, target.clone());
        let grant: gateway_api::referencegrants::v1beta1::ReferenceGrant =
            serde_json::from_value(serde_json::json!({
                "apiVersion": "gateway.networking.k8s.io/v1beta1",
                "kind": "ReferenceGrant",
                "metadata": {"name": "edge", "namespace": "projects"},
                "spec": {
                    "from": [{"group": "gateway.networking.k8s.io", "kind": "HTTPRoute",
                              "namespace": "default"}],
                    "to": [{"group": "gateway.networking.k8s.io", "kind": "Gateway"}],
                },
            }))
            .unwrap();
        apply(&mut p.cluster.reference_grants, grant.clone());

        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        let naming = |target: bool| {
            let mut route = testkit::http_route("r", &["edge"], 1);
            let refs = if target {
                serde_json::json!([{"group": "gateway.networking.k8s.io", "kind": "Gateway",
                                    "name": "target", "namespace": "projects", "port": 80}])
            } else {
                serde_json::json!([])
            };
            route.spec.rules = Some(vec![serde_json::from_value(
                serde_json::json!({"backendRefs": refs}),
            )
            .unwrap()]);
            route
        };
        let pending = |p: &Pipeline| p.served(&edge).unwrap().pending.backends.clone();
        let unheard_as = |uid: &str| {
            vec![PendingBackend {
                host: "target.projects.gateway".into(),
                port: 80,
                uid: uid.into(),
            }]
        };
        let unheard = unheard_as("target-uid");

        apply(&mut p.cluster.http_routes, naming(true));
        p.pass(&edge).await.unwrap();
        assert_eq!(pending(&p), unheard);
        assert!(p.served(&edge).unwrap().backends.external_names.is_empty());

        apply(&mut p.cluster.http_routes, naming(false));
        p.pass(&edge).await.unwrap();
        assert!(pending(&p).is_empty(), "a deleted backendRef drops at once");

        apply(&mut p.cluster.http_routes, naming(true));
        p.pass(&edge).await.unwrap();
        assert_eq!(pending(&p), unheard);
        p.cluster
            .reference_grants
            .apply_watcher_event(&kube::runtime::watcher::Event::Delete(grant));
        p.pass(&edge).await.unwrap();
        assert!(pending(&p).is_empty(), "a revoked grant drops at once");

        apply(&mut p.cluster.reference_grants, {
            let g: gateway_api::referencegrants::v1beta1::ReferenceGrant =
                serde_json::from_value(serde_json::json!({
                    "apiVersion": "gateway.networking.k8s.io/v1beta1",
                    "kind": "ReferenceGrant",
                    "metadata": {"name": "edge", "namespace": "projects"},
                    "spec": {
                        "from": [{"group": "gateway.networking.k8s.io", "kind": "HTTPRoute",
                                  "namespace": "default"}],
                        "to": [{"group": "gateway.networking.k8s.io", "kind": "Gateway"}],
                    },
                }))
                .unwrap();
            g
        });
        p.pass(&edge).await.unwrap();
        assert_eq!(pending(&p), unheard);

        // Recreated under the same name: pending under its own uid.
        p.delete(&target).await;
        let mut target = target.clone();
        target.metadata.uid = Some("target-uid-2".into());
        apply(&mut p.cluster.gateways, target.clone());
        p.pass(&edge).await.unwrap();
        assert_eq!(pending(&p), unheard_as("target-uid-2"));

        p.delete(&target).await;
        p.pass(&edge).await.unwrap();
        assert!(pending(&p).is_empty(), "a deleted target drops at once");

        let plain = testkit::gateway("plain", 1);
        apply(&mut p.cluster.gateways, plain.clone());
        p.pass(&plain).await.unwrap();
        assert!(
            p.served(&plain).unwrap().pending.is_empty(),
            "names no Gateway"
        );
    }

    /// A project Gateway trusting Gateway `edge` trusts edge's address on
    /// their shared Network once edge reports it, and is woken when that
    /// moves. A Gateway never depends on itself, and one of another
    /// controller is trusted for nothing.
    #[tokio::test]
    async fn a_project_gateway_trusts_its_edge_once_the_edge_reports() {
        use super::super::reports::{InstanceId, Trigger};
        use crate::kubernetes::crds::{
            GatewayParameters, GatewayParametersSpec, Provisioning, ProxyProtocolParameters,
            TrustedGateway, TrustedSource,
        };
        use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Transport};

        let mut p = Pipeline::new();
        let mut wakes = p.ctx.backends.wakes().unwrap();
        let mut woken = move || {
            let mut out = vec![];
            while let Ok(key) = wakes.try_recv() {
                out.push(key);
            }
            out
        };
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        apply(
            &mut p.cluster.gateway_classes,
            testkit::gateway_class("other", "example.com/other"),
        );
        let mut foreign = with_addresses(testkit::gateway("foreign", 1), 1, &network);
        foreign.spec.gateway_class_name = "other".into();
        apply(&mut p.cluster.gateways, foreign.clone());

        let trusting = |name: &str| TrustedSource {
            cidr: None,
            gateway: Some(TrustedGateway {
                namespace: "default".into(),
                name: name.into(),
            }),
        };
        let mut params = GatewayParameters::new(
            "unmanaged",
            GatewayParametersSpec {
                provisioning: Some(Provisioning::Unmanaged),
                proxy_protocol: Some(ProxyProtocolParameters {
                    trusted_sources: Some(vec![trusting("edge"), trusting("foreign")]),
                }),
                ..Default::default()
            },
        );
        params.metadata.namespace = Some("default".into());
        apply(&mut p.cluster.parameters, params);

        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        p.pass(&edge).await.unwrap();
        let project = with_addresses(testkit::gateway("project", 1), 1, &network);
        apply(&mut p.cluster.gateways, project.clone());
        p.pass(&project).await.unwrap();
        assert_eq!(
            p.served(&project).unwrap().config.gateway.proxy_protocol,
            None,
            "nothing trusted before edge reports"
        );
        assert_eq!(
            p.ctx.backends.dependents(&testkit::key(&edge)),
            [testkit::key(&project)],
            "edge trusts itself through the same parameters, and never depends on itself"
        );

        let at = |ip: &str| InstanceReport {
            listeners: vec![ListenerReport {
                name: "http".into(),
                endpoints: vec![EndpointReport {
                    address: None,
                    port: 8000,
                    transport: Transport::Tcp,
                    bound: true,
                    error: None,
                }],
            }],
            interface_ips: vec!["10.128.0.9".into(), ip.into()],
            networks: [("udn-a".to_string(), ip.to_string())].into(),
            ..Default::default()
        };
        let reported = |p: &Pipeline, gw: &Gateway, r: InstanceReport| {
            p.ctx.reports.record(
                &testkit::key(gw),
                InstanceId(format!("{}-pod", gw.name_any())),
                InstanceReport {
                    gateway_uid: gw.uid().unwrap(),
                    ..r
                },
            );
            super::super::report_trigger(
                &p.ctx,
                Trigger {
                    gateway: testkit::key(gw),
                    dns_moved: false,
                },
            );
        };
        woken();
        reported(&p, &edge, at("10.250.0.9"));
        reported(&p, &foreign, at("10.250.0.10"));
        assert!(woken().contains(&testkit::key(&project)));
        p.pass(&project).await.unwrap();
        let trusted = |p: &Pipeline| {
            p.served(&project)
                .unwrap()
                .config
                .gateway
                .proxy_protocol
                .clone()
                .map(|c| c.trusted_sources)
        };
        assert_eq!(
            trusted(&p),
            Some(vec!["10.250.0.9/32".to_string()]),
            "its udn-a address alone; foreign is another controller's"
        );

        reported(&p, &edge, at("10.250.0.8"));
        assert!(woken().contains(&testkit::key(&project)), "edge moved");
        p.pass(&project).await.unwrap();
        assert_eq!(trusted(&p), Some(vec!["10.250.0.8/32".to_string()]));
    }

    /// An edge attached to udn-a only to dial out names no address there:
    /// its snapshot still carries udn-a, flagged so nothing binds on it,
    /// it reaches the project Gateway on udn-a, and the project trusts its
    /// udn-a address, which it reports though it binds elsewhere.
    #[tokio::test]
    async fn an_edge_dialing_out_on_a_network_reaches_and_is_trusted_there() {
        use super::super::reports::{InstanceId, Trigger};
        use crate::kubernetes::crds::{
            GatewayParameters, GatewayParametersSpec, NetworkSelection, Provisioning,
            ProxyProtocolParameters, TrustedGateway, TrustedSource,
        };
        use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Transport};

        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let parameters = |name: &str, spec: GatewayParametersSpec| {
            let mut params = GatewayParameters::new(name, spec);
            params.metadata.namespace = Some("default".into());
            params
        };
        apply(
            &mut p.cluster.parameters,
            parameters(
                "unmanaged",
                GatewayParametersSpec {
                    provisioning: Some(Provisioning::Unmanaged),
                    proxy_protocol: Some(ProxyProtocolParameters {
                        trusted_sources: Some(vec![TrustedSource {
                            cidr: None,
                            gateway: Some(TrustedGateway {
                                namespace: "default".into(),
                                name: "edge".into(),
                            }),
                        }]),
                    }),
                    ..Default::default()
                },
            ),
        );
        apply(
            &mut p.cluster.parameters,
            parameters(
                "edge",
                GatewayParametersSpec {
                    networks: Some(vec![NetworkSelection {
                        name: "udn-a".into(),
                        listeners: Some(false),
                        ..Default::default()
                    }]),
                    ..Default::default()
                },
            ),
        );

        let mut project = with_addresses(
            testkit::gateway("project", 1),
            1,
            &[(NETWORK_ADDRESS_TYPE, "udn-a")],
        );
        project.spec.listeners[0].port = 80;
        apply(&mut p.cluster.gateways, project.clone());
        p.pass(&project).await.unwrap();
        let mut edge = testkit::gateway("edge", 1);
        edge.spec.infrastructure = Some(gateway_api::gateways::GatewayInfrastructure {
            parameters_ref: Some(gateway_api::gateways::GatewayInfrastructureParametersRef {
                group: "portail.epheo.eu".into(),
                kind: "GatewayParameters".into(),
                name: "edge".into(),
            }),
            ..Default::default()
        });
        apply(&mut p.cluster.gateways, edge.clone());
        let mut route = testkit::http_route("r", &["edge"], 1);
        route.spec.rules = Some(vec![serde_json::from_value(serde_json::json!({
            "backendRefs": [{"group": "gateway.networking.k8s.io", "kind": "Gateway",
                             "name": "project", "port": 80}],
        }))
        .unwrap()]);
        apply(&mut p.cluster.http_routes, route);

        let instance = |bound_on: Option<&str>, udn_a: &str| InstanceReport {
            listeners: vec![ListenerReport {
                name: "http".into(),
                endpoints: vec![EndpointReport {
                    address: bound_on.map(str::to_string),
                    port: 8000,
                    transport: Transport::Tcp,
                    bound: true,
                    error: None,
                }],
            }],
            interface_ips: vec!["10.128.0.9".into(), udn_a.into()],
            networks: [("udn-a".to_string(), udn_a.to_string())].into(),
            ..Default::default()
        };
        let reported = |p: &Pipeline, gw: &Gateway, r: InstanceReport| {
            p.ctx.reports.record(
                &testkit::key(gw),
                InstanceId(format!("{}-pod", gw.name_any())),
                InstanceReport {
                    gateway_uid: gw.uid().unwrap(),
                    ..r
                },
            );
            super::super::report_trigger(
                &p.ctx,
                Trigger {
                    gateway: testkit::key(gw),
                    dns_moved: false,
                },
            );
        };
        reported(&p, &project, instance(None, "10.250.0.7"));

        p.pass(&edge).await.unwrap();
        let served = p.served(&edge).unwrap();
        assert_eq!(
            served.networks,
            [crate::sync::NetworkCidrs {
                name: "udn-a".into(),
                cidrs: vec!["10.250.0.0/16".into()],
                listeners: false,
            }]
        );
        assert_eq!(
            served.backends.external_names,
            [crate::sync::ExternalName {
                host: "project.default.gateway".into(),
                port: 80,
                targets: vec![("10.250.0.7".into(), 8000)],
            }]
        );

        reported(&p, &edge, instance(Some("10.128.0.9"), "10.250.0.9"));
        p.pass(&project).await.unwrap();
        assert_eq!(
            p.served(&project)
                .unwrap()
                .config
                .gateway
                .proxy_protocol
                .clone()
                .map(|c| c.trusted_sources),
            Some(vec!["10.250.0.9/32".to_string()]),
            "the edge's udn-a address, though nothing binds there"
        );

        // The NAD gone while the edge's pods keep their interface: udn-a
        // stays in its snapshot with no CIDRs, so nothing binds where it
        // might be.
        p.api.reply_to(
            NAD_UDN_A,
            404,
            serde_json::json!({
                "kind": "Status", "apiVersion": "v1", "status": "Failure",
                "reason": "NotFound", "code": 404, "message": "not found",
            }),
        );
        p.pass(&edge).await.unwrap();
        assert_eq!(
            p.served(&edge).unwrap().networks,
            [crate::sync::NetworkCidrs {
                name: "udn-a".into(),
                cidrs: vec![],
                listeners: false,
            }]
        );
    }

    /// An IPAddress inside a network the Gateway only dials out on is
    /// InvalidParameters once that network's CIDRs are read.
    #[tokio::test]
    async fn an_address_inside_a_dialed_network_is_invalid_parameters() {
        use crate::kubernetes::crds::{GatewayParameters, GatewayParametersSpec, NetworkSelection};
        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let mut params = GatewayParameters::new(
            "edge",
            GatewayParametersSpec {
                networks: Some(vec![NetworkSelection {
                    name: "udn-a".into(),
                    listeners: Some(false),
                    ..Default::default()
                }]),
                ..Default::default()
            },
        );
        params.metadata.namespace = Some("default".into());
        apply(&mut p.cluster.parameters, params);
        let mut edge = with_addresses(
            testkit::gateway("edge", 1),
            1,
            &[("IPAddress", "10.250.0.5")],
        );
        edge.spec.infrastructure = Some(gateway_api::gateways::GatewayInfrastructure {
            parameters_ref: Some(gateway_api::gateways::GatewayInfrastructureParametersRef {
                group: "portail.epheo.eu".into(),
                kind: "GatewayParameters".into(),
                name: "edge".into(),
            }),
            ..Default::default()
        });
        apply(&mut p.cluster.gateways, edge.clone());
        let _ = p.pass(&edge).await;
        assert!(p.served(&edge).is_none(), "nothing published");
        let patch = p.api.status_patch("gateways", "edge").unwrap();
        let accepted = &patch["status"]["conditions"][0];
        assert_eq!(accepted["reason"], "InvalidParameters", "{patch}");
        assert!(
            accepted["message"].as_str().unwrap().contains("10.250.0.5"),
            "{accepted}"
        );
    }

    /// A pass that fails keeps what the Gateway served, but never the
    /// endpoints of, or the trust in, a Gateway deleted since.
    #[tokio::test]
    async fn a_failed_pass_drops_what_a_deleted_gateway_gave() {
        use super::super::reports::{InstanceId, Trigger};
        use crate::kubernetes::crds::{
            GatewayParameters, GatewayParametersSpec, Provisioning, ProxyProtocolParameters,
            TrustedGateway, TrustedSource,
        };
        use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Transport};

        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        let unmanaged = |source: TrustedSource| {
            let mut params = GatewayParameters::new(
                "unmanaged",
                GatewayParametersSpec {
                    provisioning: Some(Provisioning::Unmanaged),
                    proxy_protocol: Some(ProxyProtocolParameters {
                        trusted_sources: Some(vec![source]),
                    }),
                    ..Default::default()
                },
            );
            params.metadata.namespace = Some("default".into());
            params
        };
        apply(
            &mut p.cluster.parameters,
            unmanaged(TrustedSource {
                cidr: None,
                gateway: Some(TrustedGateway {
                    namespace: "default".into(),
                    name: "target".into(),
                }),
            }),
        );
        let mut target = with_addresses(testkit::gateway("target", 1), 1, &network);
        target.spec.listeners[0].port = 80;
        apply(&mut p.cluster.gateways, target.clone());
        p.pass(&target).await.unwrap();
        p.ctx.reports.record(
            &testkit::key(&target),
            InstanceId("pod-a".into()),
            InstanceReport {
                gateway_uid: target.uid().unwrap(),
                listeners: vec![ListenerReport {
                    name: "http".into(),
                    endpoints: vec![EndpointReport {
                        address: None,
                        port: 8000,
                        transport: Transport::Tcp,
                        bound: true,
                        error: None,
                    }],
                }],
                interface_ips: vec!["10.250.0.7".into()],
                networks: [("udn-a".to_string(), "10.250.0.7".to_string())].into(),
                ..Default::default()
            },
        );
        super::super::report_trigger(
            &p.ctx,
            Trigger {
                gateway: testkit::key(&target),
                dns_moved: false,
            },
        );

        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        let mut route = testkit::http_route("r", &["edge"], 1);
        route.spec.rules = Some(vec![serde_json::from_value(serde_json::json!({
            "backendRefs": [{"group": "gateway.networking.k8s.io", "kind": "Gateway",
                             "name": "target", "port": 80}],
        }))
        .unwrap()]);
        apply(&mut p.cluster.http_routes, route);
        p.pass(&edge).await.unwrap();
        let served = p.served(&edge).unwrap();
        assert_eq!(served.backends.external_names.len(), 1);
        assert_eq!(
            served
                .config
                .gateway
                .proxy_protocol
                .as_ref()
                .unwrap()
                .trusted_sources,
            ["10.250.0.7/32"]
        );

        apply(
            &mut p.cluster.parameters,
            unmanaged(TrustedSource {
                cidr: Some("10.0.0.1/8".into()),
                gateway: None,
            }),
        );
        p.delete(&target).await;
        let _ = p.pass(&edge).await;
        let served = p.served(&edge).unwrap();
        assert!(
            served.backends.external_names.is_empty(),
            "its endpoints dropped"
        );
        assert_eq!(
            served.config.gateway.proxy_protocol, None,
            "its trust dropped"
        );
        assert_eq!(served.config.http_routes.len(), 1, "the rest as served");
    }

    /// Parameters that fail keep a truster depending on the Gateways its
    /// last trust was for, and its failed pass drops an address the named
    /// Gateway holds no more: a live Gateway's instance that left.
    #[tokio::test]
    async fn a_failed_pass_keeps_the_trust_dependency_and_drops_what_left() {
        use super::super::reports::{InstanceId, Trigger};
        use crate::kubernetes::crds::{
            GatewayParameters, GatewayParametersSpec, Provisioning, ProxyProtocolParameters,
            TrustedGateway, TrustedSource,
        };
        use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Transport};

        let mut p = Pipeline::new();
        p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("10.250.0.0/16"));
        let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
        let unmanaged = |source: TrustedSource| {
            let mut params = GatewayParameters::new(
                "unmanaged",
                GatewayParametersSpec {
                    provisioning: Some(Provisioning::Unmanaged),
                    proxy_protocol: Some(ProxyProtocolParameters {
                        trusted_sources: Some(vec![source]),
                    }),
                    ..Default::default()
                },
            );
            params.metadata.namespace = Some("default".into());
            params
        };
        apply(
            &mut p.cluster.parameters,
            unmanaged(TrustedSource {
                cidr: None,
                gateway: Some(TrustedGateway {
                    namespace: "default".into(),
                    name: "edge".into(),
                }),
            }),
        );
        let edge = with_addresses(testkit::gateway("edge", 1), 1, &network);
        apply(&mut p.cluster.gateways, edge.clone());
        p.pass(&edge).await.unwrap();
        let instance = |ip: &str, leaving: bool| InstanceReport {
            listeners: vec![ListenerReport {
                name: "http".into(),
                endpoints: vec![EndpointReport {
                    address: None,
                    port: 8000,
                    transport: Transport::Tcp,
                    bound: true,
                    error: None,
                }],
            }],
            interface_ips: vec![ip.into()],
            networks: [("udn-a".to_string(), ip.to_string())].into(),
            leaving,
            ..Default::default()
        };
        let reported = |p: &Pipeline, pod: &str, r: InstanceReport| {
            p.ctx.reports.record(
                &testkit::key(&edge),
                InstanceId(pod.into()),
                InstanceReport {
                    gateway_uid: edge.uid().unwrap(),
                    ..r
                },
            );
            super::super::report_trigger(
                &p.ctx,
                Trigger {
                    gateway: testkit::key(&edge),
                    dns_moved: false,
                },
            );
        };
        reported(&p, "edge-a", instance("10.250.0.8", false));
        reported(&p, "edge-b", instance("10.250.0.9", false));

        let project = with_addresses(testkit::gateway("project", 1), 1, &network);
        apply(&mut p.cluster.gateways, project.clone());
        p.pass(&project).await.unwrap();
        let trusted = |p: &Pipeline| {
            p.served(&project)
                .unwrap()
                .config
                .gateway
                .proxy_protocol
                .clone()
                .map(|c| c.trusted_sources)
        };
        assert_eq!(
            trusted(&p),
            Some(vec![
                "10.250.0.8/32".to_string(),
                "10.250.0.9/32".to_string()
            ])
        );

        apply(
            &mut p.cluster.parameters,
            unmanaged(TrustedSource {
                cidr: Some("10.0.0.1/8".into()),
                gateway: None,
            }),
        );
        let _ = p.pass(&project).await;
        assert_eq!(
            p.ctx.backends.dependents(&testkit::key(&edge)),
            [testkit::key(&project)],
            "still woken by edge"
        );
        assert_eq!(
            trusted(&p),
            Some(vec![
                "10.250.0.8/32".to_string(),
                "10.250.0.9/32".to_string()
            ]),
            "nothing moved"
        );

        reported(&p, "edge-b", instance("10.250.0.9", true));
        let _ = p.pass(&project).await;
        assert_eq!(
            trusted(&p),
            Some(vec!["10.250.0.8/32".to_string()]),
            "edge-b left"
        );
        assert_eq!(
            p.ctx.backends.dependents(&testkit::key(&edge)),
            [testkit::key(&project)]
        );
    }

    /// The Programmed condition of Gateway `name`'s last status write.
    fn gateway_programmed(p: &Pipeline, name: &str) -> serde_json::Value {
        let patch = p.api.status_patch("gateways", name).unwrap();
        let conditions = patch["status"]["conditions"].as_array().unwrap();
        conditions
            .iter()
            .find(|c| c["type"] == "Programmed")
            .unwrap()
            .clone()
    }

    /// A network dropped from spec.addresses forgets its CIDRs. They were
    /// kept, and a failed read of the network once re-added bound on an
    /// answer from a spec the Gateway no longer had; now that read
    /// publishes nothing.
    #[test]
    fn a_dropped_network_forgets_its_ip() {
        alone("a_dropped_network_forgets_its_ip", async {
            // Accepting a probe builds a backend pool: rustls needs its provider.
            let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
            let Some(ip) = local_ipv4() else {
                return; // no address off loopback to name
            };
            let port = free_port();
            let accepts = |addr: &str| std::net::TcpStream::connect((addr, port)).is_ok();
            let mut p = Pipeline::new();
            p.api
                .reply_to(NAD_UDN_A, 200, nad_udn_a(&format!("{ip}/32")));
            let gw = gateway_on("gw", port);
            let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];

            let programmed = pass_with(&mut p, &gw, 1, &network).await;
            assert_eq!(programmed["status"], "True", "{programmed}");
            assert!(accepts(&ip));
            let programmed = pass_with(&mut p, &gw, 2, &[]).await;
            assert_eq!(programmed["status"], "True", "{programmed}");

            nad_unreadable(&p);
            let gw = with_addresses(gw, 3, &network);
            apply(&mut p.cluster.gateways, gw.clone());
            assert!(p.pass(&gw).await.is_ok());
            let served = p.served(&gw).unwrap();
            assert_eq!(served.gateway.generation, 2);
            assert!(served.networks.is_empty(), "published a forgotten answer");
        });
    }

    /// A deleted Gateway's networks go with it. They were kept for the life
    /// of the process, and a Gateway created again under its name bound the
    /// old IP on a failed read.
    #[test]
    fn a_deleted_gateway_forgets_its_networks() {
        alone("a_deleted_gateway_forgets_its_networks", async {
            // Accepting a probe builds a backend pool: rustls needs its provider.
            let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
            let Some(ip) = local_ipv4() else {
                return; // no address off loopback to name
            };
            let port = free_port();
            let accepts = |addr: &str| std::net::TcpStream::connect((addr, port)).is_ok();
            let mut p = Pipeline::new();
            p.api
                .reply_to(NAD_UDN_A, 200, nad_udn_a(&format!("{ip}/32")));
            let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
            let gw = with_addresses(gateway_on("gw", port), 1, &network);
            apply(&mut p.cluster.gateways, gw.clone());
            p.pass(&gw).await.unwrap();
            assert!(accepts(&ip));

            p.delete(&gw).await;

            nad_unreadable(&p);
            apply(&mut p.cluster.gateways, gw.clone());
            p.api.clear();
            assert!(p.pass(&gw).await.is_ok());
            assert!(p.served(&gw).is_none());
            assert!(!accepts(&ip), "bound on a deleted Gateway's answer");
        });
    }

    /// A network with no IP on the pod binds nothing, every interface least
    /// of all.
    #[test]
    fn an_absent_network_binds_nothing() {
        alone("an_absent_network_binds_nothing", async {
            // Accepting a probe builds a backend pool: rustls needs its provider.
            let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
            let port = free_port();
            let accepts = |port: u16| std::net::TcpStream::connect(("127.0.0.1", port)).is_ok();
            let mut p = Pipeline::new();
            // TEST-NET-1: no pod has an address there.
            p.api.reply_to(NAD_UDN_A, 200, nad_udn_a("192.0.2.0/24"));
            let network = [(NETWORK_ADDRESS_TYPE, "udn-a")];
            let gw = with_addresses(gateway_on("gw", port), 1, &network);
            apply(&mut p.cluster.gateways, gw.clone());

            p.pass(&gw).await.unwrap();
            assert!(
                !accepts(port),
                "bound nowhere, every interface least of all"
            );
            assert_eq!(gateway_programmed(&p, "gw")["reason"], "AddressNotUsable");
            assert!(!p.ready.load(std::sync::atomic::Ordering::Acquire));
        });
    }

    fn endpoint_slice_lists(p: &Pipeline) -> usize {
        p.api
            .requests()
            .iter()
            .filter(|r| r.method == "GET" && r.path.contains("/endpointslices"))
            .count()
    }

    /// Services no route of this Gateway references cost nothing. A headless
    /// one with a named targetPort cost an EndpointSlice LIST per pass, and
    /// any change to one rebuilt the table and rewrote status, in every pod.
    #[tokio::test]
    async fn unreferenced_services_cost_nothing() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let named = serde_json::json!("http");
        apply(
            &mut p.cluster.services,
            testkit::service("elsewhere", "web", 80, named),
        );

        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 0);
        let gw = testkit::with_gateway_status(gw, &p.api.status_patch("gateways", "gw").unwrap());
        apply(&mut p.cluster.gateways, gw.clone());
        let served = p.served(&gw).unwrap();

        let mut changed = testkit::service("elsewhere", "web", 80, serde_json::json!(8080));
        changed.spec.as_mut().unwrap().ports.as_mut().unwrap()[0].app_protocol =
            Some("https".into());
        apply(&mut p.cluster.services, changed);
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert!(
            Arc::ptr_eq(&served, &p.served(&gw).unwrap()),
            "an unrelated Service changed the snapshot"
        );
        assert!(p.api.requests().is_empty(), "{:?}", p.api.requests());
    }

    /// A backendRef this route may not use reads nothing about its Service:
    /// without a ReferenceGrant, the other namespace is not this Gateway's
    /// to list.
    #[tokio::test]
    async fn refused_backend_reads_no_endpoint_slices() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let mut svc = testkit::service("db", "web", 80, serde_json::json!("http"));
        svc.metadata.namespace = Some("other".into());
        apply(&mut p.cluster.services, svc);
        let mut route = testkit::http_route("r", &["gw"], 1);
        route.spec.rules = Some(vec![serde_json::from_value(serde_json::json!({
            "backendRefs": [{"name": "db", "namespace": "other", "port": 80}],
        }))
        .unwrap()]);
        apply(&mut p.cluster.http_routes, route);

        p.pass(&gw).await.unwrap();
        let patch = p.api.status_patch("httproutes", "r").unwrap();
        assert_eq!(
            patch["status"]["parents"][0]["conditions"][1]["reason"],
            "RefNotPermitted"
        );
        assert_eq!(endpoint_slice_lists(&p), 0);
    }

    fn endpoint_slices(ports: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "apiVersion": "discovery.k8s.io/v1",
            "kind": "EndpointSliceList",
            "metadata": {},
            "items": [{
                "metadata": {"name": "db-1"},
                "addressType": "IPv4",
                "endpoints": [],
                "ports": ports,
            }],
        })
    }

    const SLICES: &str = "/apis/discovery.k8s.io/v1/namespaces/default/endpointslices";

    /// A Pipeline with Gateway `gw` routing to headless Service `db`, whose
    /// targetPort is named.
    fn named_target_port_cluster() -> (Pipeline, Gateway) {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.services,
            testkit::service("db", "web", 80, serde_json::json!("http")),
        );
        apply(
            &mut p.cluster.http_routes,
            testkit::with_backend(testkit::http_route("r", &["gw"], 1), "db", 80),
        );
        (p, gw)
    }

    /// The served snapshot's headless targetPort of `db`, port 80.
    fn served_target_port(p: &Pipeline, gw: &Gateway) -> Option<u16> {
        p.served(gw)
            .unwrap()
            .to_config()
            .headless_target_ports
            .get(&("db.default.svc".to_string(), 80))
            .copied()
    }

    /// A referenced headless backend with a named targetPort connects on
    /// the number its EndpointSlices publish.
    #[tokio::test]
    async fn referenced_named_target_port_is_resolved() {
        let (mut p, gw) = named_target_port_cluster();
        p.api.reply_to(
            SLICES,
            200,
            endpoint_slices(serde_json::json!([{"name": "web", "port": 8080}])),
        );

        p.pass(&gw).await.unwrap();
        assert_eq!(served_target_port(&p, &gw), Some(8080));
        assert_eq!(endpoint_slice_lists(&p), 1);
    }

    /// A named targetPort is read once per Service version and DNS epoch;
    /// every pass used to list EndpointSlices again.
    #[tokio::test]
    async fn named_target_port_reads_wait_for_a_change() {
        let (mut p, gw) = named_target_port_cluster();
        p.api.reply_to(
            SLICES,
            200,
            endpoint_slices(serde_json::json!([{"name": "web", "port": 8080}])),
        );
        assert!(
            !p.ctx.named_ports.dns_changed(),
            "nothing cached: a DNS change is not worth a reconcile"
        );

        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 1);

        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 0, "nothing moved");

        let mut changed = testkit::service("db", "web", 80, serde_json::json!("http"));
        changed.metadata.resource_version = Some("2".into());
        apply(&mut p.cluster.services, changed);
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 1, "the Service changed");

        assert!(p.ctx.named_ports.dns_changed());
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 1, "the pods changed");
    }

    /// With DNS refresh off, a read taken before the Service had pods kept
    /// the service port forever. It now expires at the resync interval.
    #[tokio::test]
    async fn named_target_port_read_expires_at_the_resync_interval() {
        let (mut p, gw) = named_target_port_cluster();
        p.api
            .reply_to(SLICES, 200, endpoint_slices(serde_json::json!([])));

        p.pass(&gw).await.unwrap();
        assert_eq!(
            served_target_port(&p, &gw),
            Some(80),
            "no pods yet: the service port"
        );

        p.api.reply_to(
            SLICES,
            200,
            endpoint_slices(serde_json::json!([{"name": "web", "port": 8080}])),
        );
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(super::super::RESYNC_SECS - 1)).await;
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 0, "still fresh");

        tokio::time::advance(Duration::from_secs(1)).await;
        p.pass(&gw).await.unwrap();
        assert_eq!(endpoint_slice_lists(&p), 1, "expired");
        assert_eq!(served_target_port(&p, &gw), Some(8080));
    }

    /// A moved DNS epoch in a report reads named targetPorts again, for
    /// that Gateway: the DNS refresh now runs in the data plane.
    #[tokio::test]
    async fn a_report_with_a_moved_dns_epoch_triggers_its_gateway() {
        use futures::StreamExt;
        let (mut p, gw) = named_target_port_cluster();
        let mut triggers = p.ctx.reports.triggers().unwrap();
        p.pass(&gw).await.unwrap();
        let first = triggers.next().await.unwrap();
        assert!(!first.dns_moved);
        assert_eq!(first.gateway, testkit::key(&gw));

        let mut report = p.ctx.reports.live(&testkit::key(&gw))[0].1.clone();
        report.dns_epoch += 1;
        p.ctx.reports.record(
            &testkit::key(&gw),
            super::super::reports::InstanceId("pipeline-pod".into()),
            report,
        );
        assert!(triggers.next().await.unwrap().dns_moved);
    }

    /// Deleting a Gateway closes its listener and empties the table: its
    /// snapshot leaves the hub and its data plane, answered 404, clears.
    /// Deletion ran no reconcile, so they served on.
    #[test]
    fn deleted_gateway_stops_serving() {
        alone("deleted_gateway_stops_serving", async {
            let port = free_port();
            let mut p = Pipeline::new();
            let mut gw = testkit::gateway("gw", 1);
            gw.spec.listeners[0].port = port.into();
            apply(&mut p.cluster.gateways, gw.clone());
            p.pass(&gw).await.unwrap();
            assert!(std::net::TcpListener::bind(("0.0.0.0", port)).is_err());

            p.delete(&gw).await;
            assert!(p.served(&gw).is_none());
            assert!(p.ctx.reports.live(&testkit::key(&gw)).is_empty());
            assert!(
                std::net::TcpListener::bind(("0.0.0.0", port)).is_ok(),
                "the deleted Gateway's port is released"
            );
        });
    }

    /// Before every reflector listed, a pass publishes and writes nothing:
    /// it would serve and report a cluster missing the objects not listed
    /// yet.
    #[tokio::test]
    async fn nothing_is_published_before_the_caches_sync() {
        let mut p = Pipeline::new();
        let routes = p.ctx.synced.track("HTTPRoute", false);
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());

        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_none());
        assert!(p.api.requests().is_empty(), "{:?}", p.api.requests());

        routes.observe::<HttpRoute>(&Ok(kube::runtime::watcher::Event::InitDone));
        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_some());
    }

    /// A pass of a Gateway deleted since it was queued serves nothing: the
    /// delete's forget ran before this pass published, and the slot it
    /// left served the deleted Gateway until the next delete event.
    #[tokio::test]
    async fn a_pass_after_the_delete_serves_nothing() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        p.delete(&gw).await;

        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_none());
        assert!(!p.ready.load(std::sync::atomic::Ordering::Acquire));
        assert!(
            p.api.status_patch("gateways", "gw").is_none(),
            "no status for a deleted Gateway"
        );
    }

    /// A pass of a Gateway recreated since it was queued (another uid)
    /// serves nothing and writes nothing: the old object's snapshot stayed
    /// served, and its status went onto the new object.
    #[tokio::test]
    async fn a_pass_of_a_recreated_gateway_serves_nothing() {
        let mut p = Pipeline::new();
        let old = testkit::gateway("gw", 1);
        let mut new = testkit::gateway("gw", 1);
        new.metadata.uid = Some("gw-uid-2".into());
        apply(&mut p.cluster.gateways, new.clone());

        p.pass(&old).await.unwrap();
        assert!(p.served(&old).is_none());
        assert!(
            p.api.status_patch("gateways", "gw").is_none(),
            "the old pass's status on the new object"
        );

        p.pass(&new).await.unwrap();
        assert_eq!(p.served(&new).unwrap().gateway.uid, "gw-uid-2");
    }

    /// Parameters that cannot be used publish nothing, and no status comes
    /// from the translation that was not published: a route's and the
    /// listeners' stay as written for the published one. Both were written
    /// from the unpublished translation.
    #[tokio::test]
    async fn invalid_parameters_write_nothing_of_the_unpublished_translation() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        let route = testkit::http_route("r", &["gw"], 1);
        apply(&mut p.cluster.http_routes, route.clone());
        p.pass(&gw).await.unwrap();
        let mut route =
            testkit::with_route_status(route, &p.api.status_patch("httproutes", "r").unwrap());
        route.metadata.generation = Some(2);
        apply(&mut p.cluster.http_routes, route);
        let mut gw =
            testkit::with_gateway_status(gw, &p.api.status_patch("gateways", "gw").unwrap());
        gw.metadata.generation = Some(2);
        gw.spec.listeners[0].name = "renamed".into();
        apply(&mut p.cluster.gateways, gw.clone());

        p.api.clear();
        let pass = Pass {
            key: testkit::key(&gw),
            plan: match translate(&p.ctx, &gw, ExternalNameBackends::Refused, &[], &[]).await {
                Ok(plan) => Ok(plan),
                Err(Unplanned::Rejected(rejected)) => Err(rejected),
                Err(Unplanned::Retry(why)) => panic!("{why}"),
            },
            provisioned: Provisioned::unmanaged(),
            invalid_parameters: Some("GatewayParameters default/missing not found".into()),
            published: false,
            pending_until: None,
            addresses: Assignment::default(),
            served: gw.clone(),
            sets: Vec::new(),
        };
        finish(&gw, &p.ctx, pass).await.unwrap();
        assert!(p.api.status_patch("httproutes", "r").is_none());
        let patch = p.api.status_patch("gateways", "gw").unwrap();
        assert_eq!(patch["status"]["listeners"][0]["name"], "http", "{patch}");
        let accepted = &patch["status"]["conditions"][0];
        assert_eq!(accepted["reason"], "InvalidParameters");
        assert_eq!(accepted["observedGeneration"], 2);
    }

    /// A TCP listener carries the oldest route; the newer one is Conflicted
    /// yet still attached, and attachedRoutes counts both. It counted only
    /// accepted routes.
    #[tokio::test]
    async fn attached_routes_count_conflicted_routes() {
        let mut p = Pipeline::new();
        let mut gw = testkit::gateway("gw", 1);
        gw.spec.listeners[0].protocol = "TCP".into();
        apply(&mut p.cluster.gateways, gw.clone());
        for (name, created) in [
            ("old", "2020-01-01T00:00:00Z"),
            ("new", "2021-01-01T00:00:00Z"),
        ] {
            let route: TcpRoute = serde_json::from_value(serde_json::json!({
                "apiVersion": "gateway.networking.k8s.io/v1",
                "kind": "TCPRoute",
                "metadata": {
                    "name": name, "namespace": "default", "generation": 1,
                    "resourceVersion": "1", "creationTimestamp": created,
                },
                "spec": {
                    "parentRefs": [{"name": "gw"}],
                    "rules": [{"backendRefs": [{"name": "svc", "port": 80}]}],
                },
            }))
            .unwrap();
            apply(&mut p.cluster.tcp_routes, route);
        }

        p.pass(&gw).await.unwrap();
        let newer = p.api.status_patch("tcproutes", "new").unwrap();
        assert_eq!(
            newer["status"]["parents"][0]["conditions"][0]["reason"],
            "Accepted"
        );
        let gateway = p.api.status_patch("gateways", "gw").unwrap();
        assert_eq!(gateway["status"]["listeners"][0]["attachedRoutes"], 2);
    }

    /// A write computed from a stale read is refused (409), not applied
    /// over a concurrent writer's entry; the pass retries soon.
    #[tokio::test]
    async fn stale_route_read_retries_instead_of_clobbering() {
        let mut p = Pipeline::new();
        p.api.reply_to(
            "/apis/gateway.networking.k8s.io/v1/namespaces/default/httproutes/r/status",
            409,
            serde_json::json!({
                "kind": "Status", "apiVersion": "v1", "status": "Failure",
                "reason": "Conflict", "code": 409, "message": "object was modified",
            }),
        );
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        apply(
            &mut p.cluster.http_routes,
            testkit::http_route("r", &["gw"], 1),
        );

        let action = p.pass(&gw).await.unwrap();
        assert_eq!(action, Action::requeue(Duration::from_secs(10)));
    }

    /// A class naming another controller takes its Gateways out of the hub
    /// (their data planes get 404) and drops their reports; a missing class
    /// leaves them served.
    #[tokio::test]
    async fn only_a_class_of_another_controller_takes_a_gateway_away() {
        let mut p = Pipeline::new();
        let gw = testkit::gateway("gw", 1);
        apply(&mut p.cluster.gateways, gw.clone());
        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_some());

        p.cluster
            .gateway_classes
            .apply_watcher_event(&kube::runtime::watcher::Event::Delete(
                testkit::gateway_class("portail", testkit::CONTROLLER),
            ));
        p.api.clear();
        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_some(), "a deleted class changes nothing");
        assert!(p.api.requests().is_empty(), "nor writes anything");

        apply(
            &mut p.cluster.gateway_classes,
            testkit::gateway_class("portail", "example.com/other"),
        );
        p.pass(&gw).await.unwrap();
        assert!(p.served(&gw).is_none());
        assert!(!p.ready.load(std::sync::atomic::Ordering::Acquire));
        assert!(
            p.ctx.reports.live(&testkit::key(&gw)).is_empty(),
            "another controller's Gateway keeps no report here"
        );
    }

    /// The pipeline end to end: HTTPS, HTTP and TCP listeners bind, the
    /// report reaches the store, and status says Programmed; the Gateway's
    /// deletion clears its data plane.
    #[test]
    fn a_gateway_reaches_programmed_through_its_report() {
        alone("a_gateway_reaches_programmed_through_its_report", async {
            let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
            let mut p = Pipeline::new();
            let cert =
                rcgen::generate_simple_self_signed(vec!["secure.example".to_string()]).unwrap();
            let secret: k8s_openapi::api::core::v1::Secret =
                serde_json::from_value(serde_json::json!({
                    "metadata": {"name": "tls", "namespace": "default"},
                    "type": "kubernetes.io/tls",
                    "stringData": {},
                }))
                .unwrap();
            let mut secret = secret;
            secret.data = Some(
                [
                    ("tls.crt", cert.cert.pem()),
                    ("tls.key", cert.signing_key.serialize_pem()),
                ]
                .into_iter()
                .map(|(k, v)| (k.to_string(), k8s_openapi::ByteString(v.into_bytes())))
                .collect(),
            );
            apply(&mut p.cluster.secrets, secret);

            let ports: Vec<u16> = {
                let mut ports = Vec::new();
                while ports.len() < 3 {
                    let port = free_port();
                    if !ports.contains(&port) {
                        ports.push(port);
                    }
                }
                ports
            };
            let mut gw = testkit::gateway("gw", 1);
            gw.spec.listeners = serde_json::from_value(serde_json::json!([
                {"name": "https", "protocol": "HTTPS", "port": ports[0], "hostname": "secure.example",
                 "tls": {"mode": "Terminate", "certificateRefs": [{"name": "tls"}]}},
                {"name": "http", "protocol": "HTTP", "port": ports[1]},
                {"name": "tcp", "protocol": "TCP", "port": ports[2]},
            ]))
            .unwrap();
            apply(&mut p.cluster.gateways, gw.clone());

            p.pass(&gw).await.unwrap();
            let snapshot = p.served(&gw).unwrap();
            assert_eq!(snapshot.certificates.len(), 1, "the PEMs ride the wire");
            let reports = p.ctx.reports.live(&testkit::key(&gw));
            assert_eq!(reports.len(), 1);
            assert_eq!(reports[0].1.applied, snapshot.version);
            let patch = p.api.status_patch("gateways", "gw").unwrap();
            assert_eq!(gateway_programmed(&p, "gw")["status"], "True", "{patch}");
            for listener in 0..3 {
                let programmed = &listener_conditions_of(&patch, listener)["Programmed"];
                assert_eq!(programmed["status"], "True", "{programmed}");
            }
            for port in &ports {
                assert!(std::net::TcpStream::connect(("127.0.0.1", *port)).is_ok());
            }

            p.delete(&gw).await;
            for port in &ports {
                assert!(
                    std::net::TcpListener::bind(("0.0.0.0", *port)).is_ok(),
                    "port {port} released"
                );
            }
            assert!(!p.ready.load(std::sync::atomic::Ordering::Acquire));
        });
    }

    fn gateway_class_named(name: &str, controller: &str) -> Arc<GatewayClass> {
        Arc::new(testkit::gateway_class(name, controller))
    }

    /// Only a class naming this controller makes a Gateway ours; one
    /// naming another controller makes it someone else's; an absent class
    /// is neither.
    #[test]
    fn gateway_class_ownership() {
        let classes = vec![
            gateway_class_named("portail", "epheo.eu/portail"),
            gateway_class_named("other", "example.com/other"),
        ];
        assert_eq!(
            class_owner(&classes, "portail", "epheo.eu/portail"),
            ClassOwner::Ours
        );
        assert_eq!(
            class_owner(&classes, "other", "epheo.eu/portail"),
            ClassOwner::Other
        );
        assert_eq!(
            class_owner(&classes, "missing", "epheo.eu/portail"),
            ClassOwner::Missing
        );
    }

    fn gwl(name: &str) -> gateway_api::gateways::GatewayListeners {
        gateway_api::gateways::GatewayListeners {
            name: name.to_string(),
            port: 80,
            protocol: "HTTP".to_string(),
            hostname: None,
            tls: None,
            allowed_routes: None,
        }
    }

    fn accepted_ra(name: &str, section: Option<&str>, listeners: &[&str]) -> RouteAcceptance {
        RouteAcceptance {
            parent: Named::Gateway,
            name: name.to_string(),
            namespace: "default".to_string(),
            kind: "HTTPRoute",
            accepted: true,
            accepted_reason: "Accepted",
            message: "Accepted".to_string(),
            partially_invalid: None,
            refs_resolved: true,
            refs_reason: "ResolvedRefs",
            refs_message: "ok".to_string(),
            generation: None,
            section_name: section.map(String::from),
            port: None,
            listener_names: listeners.iter().map(|s| s.to_string()).collect(),
        }
    }

    /// attachedRoutes counts routes, not parentRefs: two refs of one route
    /// landing on the same listener count once (the old per-entry sum
    /// double-counted every multi-parentRef route).
    #[test]
    fn attached_routes_dedupes_parent_refs_per_route() {
        let listeners = [gwl("http"), gwl("https")];
        let status = [
            accepted_ra("a", Some("http"), &["http"]),
            accepted_ra("a", None, &["http", "https"]),
            accepted_ra("b", None, &["https"]),
            {
                let mut rejected = accepted_ra("c", None, &[]);
                rejected.accepted = false;
                rejected
            },
            {
                // Attached by allowedRoutes and parentRef, then rejected.
                let mut conflicted = accepted_ra("d", None, &["https"]);
                conflicted.accepted = false;
                conflicted
            },
        ];
        let counts = count_attached_routes(&listeners, &status);
        assert_eq!(counts["http"], 1, "route a counted once on http");
        assert_eq!(counts["https"], 3, "routes a, b and the rejected d");
    }
}
