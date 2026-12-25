//! One Gateway's snapshot onto the data plane: bind what it asks for,
//! close what it no longer does, build and swap the route table when the
//! config moved, and report what is bound.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use arc_swap::{ArcSwap, ArcSwapOption};
use tokio_util::sync::CancellationToken;

use super::addresses::{
    bind_addresses_resolved, listening_ips, local_interfaces, resolve_networks, DialOut,
};
use super::dns_refresh::{spawn_dns_refresh, Published};
use crate::config::{
    parse_gateway_backend_name, ListenerConfig, PerformanceConfig, PortailConfig,
    ProxyProtocolConfig,
};
use crate::dns::{Found, LookupError};
use crate::logging::{error, info, warn};
use crate::proxy::data_plane::{BindError, DataPlane, Endpoint};
use crate::routing::RouteTable;
use crate::sync::{EndpointReport, InstanceReport, ListenerReport, Snapshot, Transport, HOLD};

/// Applies snapshots to a data plane, one at a time.
pub struct Applier {
    data_plane: Arc<Mutex<DataPlane>>,
    routes: Arc<ArcSwap<RouteTable>>,
    perf: PerformanceConfig,
    /// /readyz: a table is published and the snapshot's endpoints have live
    /// accept loops.
    ready: Arc<AtomicBool>,
    /// The last built config and the table built from it, for the DNS
    /// refresh to re-resolve. `None` until a table builds.
    published: Arc<ArcSwapOption<Published>>,
    lookup: Lookup,
    /// A snapshot with the same fingerprint and live listeners skips the
    /// bind and the rebuild: no table is built, so nothing is resolved or
    /// compiled for one.
    last: Option<Applied>,
    dns_epoch: tokio::sync::watch::Sender<u64>,
    /// Cold-start latency context for the "Data plane ready" log line.
    started: Instant,
    keep: Keep,
    /// When the first value [`Keep`] carried lapses: the snapshot is applied
    /// again then, without it.
    kept_until: Option<tokio::time::Instant>,
    /// status.podIP, from the downward API: the kubelet's, not the pod's
    /// own word. Its interface is known to listen while a dial-out network
    /// cannot be told apart.
    pod_ip: Option<String>,
}

/// A Gateway backend or a trusted Gateway, as the controller marks it
/// pending, with the uid of the Gateway its value comes from.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Kept {
    Backend(String, u16, String),
    Trusted(String, String),
}

/// How long a value stays fresh after the controller last vouched for it
/// (applied it resolved, or confirmed it unchanged). Two holds: an
/// unchanged config is confirmed once per hold, and a failover adds a
/// reconnect. The controller counts an instance live as long.
const FRESH: std::time::Duration = std::time::Duration::from_secs(2 * HOLD.as_secs());

/// One value served: its Gateway's uid, the value, when the controller
/// last vouched for it (None: never), and whether this data plane kept it
/// itself.
#[derive(Clone)]
struct Value<T> {
    uid: String,
    value: T,
    fresh: Option<tokio::time::Instant>,
    kept: bool,
}

/// What each Gateway backend and trusted Gateway served at the last apply,
/// and since when each has been pending. A pending one serves what it last
/// did, for the same Gateway (same uid) only, while that value is fresh and
/// for one hold from when it was first seen pending, then nothing. That
/// deadline never moves while it stays pending, across snapshots,
/// reconnects and leaders, or a flapping controller would keep stale
/// addresses trusted. It starts afresh only once the item was seen
/// resolved. Nothing survives a restart of the data plane: it fails closed.
#[derive(Default)]
struct Keep {
    backends: HashMap<(String, u16), Value<Vec<(String, u16)>>>,
    trusted: HashMap<String, Value<Vec<String>>>,
    since: HashMap<Kept, tokio::time::Instant>,
}

/// `old` when it may stand in for a pending item of Gateway `uid` at
/// `now`, with when it lapses: the same Gateway only, while fresh, and
/// within one hold of the item first seen pending (`deadline`).
fn carried<'a, T>(
    old: Option<&'a Value<T>>,
    uid: &str,
    deadline: tokio::time::Instant,
    now: tokio::time::Instant,
) -> Option<(&'a Value<T>, tokio::time::Instant)> {
    old.filter(|old| !uid.is_empty() && old.uid == uid)
        .and_then(|old| Some((old, deadline.min(old.fresh? + FRESH))))
        .filter(|(_, until)| now < *until)
}

/// A resolved value's freshness: now when the controller vouched for it,
/// else the stamp its last resolved value of the same Gateway had.
fn stamp<T>(
    old: Option<&Value<T>>,
    uid: &str,
    now: tokio::time::Instant,
    vouched: bool,
) -> Option<tokio::time::Instant> {
    if vouched {
        return Some(now);
    }
    old.filter(|v| !v.kept && v.uid == uid)
        .and_then(|v| v.fresh)
}

impl Keep {
    /// Fill into `config` what `snapshot` marks pending and the last apply
    /// served, until it lapses. Returns when the first value carried lapses.
    /// `vouched`: the controller just sent `snapshot`. Applied again on the
    /// data plane's own account, it vouches for nothing: what it resolves
    /// keeps the stamp it had, so a data plane cut off retrying binds never
    /// makes a stale value fresh.
    fn carry(
        &mut self,
        snapshot: &Snapshot,
        config: &mut PortailConfig,
        now: tokio::time::Instant,
        vouched: bool,
    ) -> Option<tokio::time::Instant> {
        let backend_uid = |host: &str, port: u16| {
            snapshot
                .backends_from
                .iter()
                .find(|b| b.host == host && b.port == port)
                .map(|b| b.uid.clone())
                .unwrap_or_default()
        };
        let mut backends: HashMap<(String, u16), Value<Vec<(String, u16)>>> = config
            .endpoint_overrides
            .iter()
            .filter(|((host, _), _)| parse_gateway_backend_name(host).is_some())
            .map(|((host, port), targets)| {
                let key = (host.clone(), *port);
                let uid = backend_uid(host, *port);
                let value = Value {
                    fresh: stamp(self.backends.get(&key), &uid, now, vouched),
                    uid,
                    value: targets.clone(),
                    kept: false,
                };
                (key, value)
            })
            .collect();
        let mut trusted: HashMap<String, Value<Vec<String>>> = snapshot
            .trusted_from
            .iter()
            .map(|t| {
                let value = Value {
                    uid: t.uid.clone(),
                    value: t.sources.clone(),
                    fresh: stamp(self.trusted.get(&t.gateway), &t.uid, now, vouched),
                    kept: false,
                };
                (t.gateway.clone(), value)
            })
            .collect();
        let mut until: Option<tokio::time::Instant> = None;
        let mut lapse = |at: tokio::time::Instant| {
            until = Some(until.map_or(at, |u| u.min(at)));
        };

        let mut pending = HashSet::new();
        for b in &snapshot.pending.backends {
            let key = Kept::Backend(b.host.clone(), b.port, b.uid.clone());
            let deadline = *self.since.entry(key.clone()).or_insert(now) + HOLD;
            pending.insert(key);
            let served = (b.host.clone(), b.port);
            if backends.contains_key(&served) {
                continue;
            }
            if let Some((old, at)) = carried(self.backends.get(&served), &b.uid, deadline, now) {
                config
                    .endpoint_overrides
                    .insert(served.clone(), old.value.clone());
                let kept = Value {
                    kept: true,
                    ..old.clone()
                };
                backends.insert(served, kept);
                lapse(at);
            }
        }
        for t in &snapshot.pending.trusted {
            let key = Kept::Trusted(t.gateway.clone(), t.uid.clone());
            let deadline = *self.since.entry(key.clone()).or_insert(now) + HOLD;
            pending.insert(key);
            if trusted.contains_key(&t.gateway) {
                continue;
            }
            if let Some((old, at)) = carried(self.trusted.get(&t.gateway), &t.uid, deadline, now) {
                let proxy = config
                    .gateway
                    .proxy_protocol
                    .get_or_insert_with(ProxyProtocolConfig::default);
                for source in &old.value {
                    if !proxy.trusted_sources.contains(source) {
                        proxy.trusted_sources.push(source.clone());
                    }
                }
                let kept = Value {
                    kept: true,
                    ..old.clone()
                };
                trusted.insert(t.gateway.clone(), kept);
                lapse(at);
            }
        }

        // Seen resolved: a later pending starts a fresh hold. Absent: the
        // deadline stands until it lapses, so a revoke and re-add cannot
        // restart it either.
        self.since.retain(|key, since| {
            let resolved = match key {
                Kept::Backend(host, port, _) => backends
                    .get(&(host.clone(), *port))
                    .is_some_and(|v| !v.kept),
                Kept::Trusted(gateway, _) => trusted.get(gateway).is_some_and(|v| !v.kept),
            };
            pending.contains(key) || (!resolved && now < *since + HOLD)
        });
        self.backends = backends;
        self.trusted = trusted;
        until
    }

    /// The controller confirmed the config served unchanged: what it
    /// resolved is fresh again, what this data plane kept is not.
    fn confirmed(&mut self, now: tokio::time::Instant) {
        let backends = self.backends.values_mut().map(|v| (&mut v.fresh, v.kept));
        let trusted = self.trusted.values_mut().map(|v| (&mut v.fresh, v.kept));
        for (fresh, kept) in backends.chain(trusted) {
            if !kept {
                *fresh = Some(now);
            }
        }
    }
}

/// The data plane's last apply.
#[derive(Clone)]
struct Applied {
    fingerprint: u64,
    build_error: Option<String>,
}

/// How an apply left the data plane.
struct DataPlaneState {
    rebuilt: bool,
    build_error: Option<String>,
    /// From this apply's binds.
    bind_errors: Vec<BindError>,
}

fn lock(data_plane: &Mutex<DataPlane>) -> MutexGuard<'_, DataPlane> {
    data_plane.lock().unwrap_or_else(|p| p.into_inner())
}

impl Applier {
    pub fn new(
        data_plane: Arc<Mutex<DataPlane>>,
        routes: Arc<ArcSwap<RouteTable>>,
        perf: PerformanceConfig,
        ready: Arc<AtomicBool>,
    ) -> Self {
        // Let the data plane flip /readyz false itself the instant an accept
        // loop dies, instead of waiting for the next apply to notice.
        lock(&data_plane).set_ready_flag(ready.clone());
        Self {
            data_plane,
            routes,
            perf,
            ready,
            published: Arc::new(ArcSwapOption::empty()),
            lookup: crate::dns::lookup,
            last: None,
            dns_epoch: tokio::sync::watch::Sender::new(0),
            started: Instant::now(),
            keep: Keep::default(),
            kept_until: None,
            pod_ip: None,
        }
    }

    /// This pod's IP, as `POD_IP` carries it; `None` knows none.
    pub fn with_pod_ip(mut self, pod_ip: Option<String>) -> Self {
        self.pod_ip = pod_ip.filter(|ip| ip.parse::<std::net::IpAddr>().is_ok());
        self
    }

    /// When a value kept for something pending lapses: apply again then.
    pub fn kept_until(&self) -> Option<tokio::time::Instant> {
        self.kept_until
    }

    /// The controller confirmed the snapshot served current.
    pub fn confirmed(&mut self) {
        self.keep.confirmed(tokio::time::Instant::now());
    }

    /// Bring the data plane in line with `snapshot` and report the result,
    /// under the snapshot's version as sent.
    pub async fn apply(&mut self, snapshot: &Snapshot) -> InstanceReport {
        self.apply_as(snapshot, true).await
    }

    /// [`Self::apply`] of the snapshot already served, on the data plane's
    /// own account (a rebind, a lapse): the controller vouched for nothing.
    pub async fn reapply(&mut self, snapshot: &Snapshot) -> InstanceReport {
        self.apply_as(snapshot, false).await
    }

    async fn apply_as(&mut self, snapshot: &Snapshot, vouched: bool) -> InstanceReport {
        let mut config = snapshot.to_config();
        self.kept_until =
            self.keep
                .carry(snapshot, &mut config, tokio::time::Instant::now(), vouched);
        let interfaces = local_interfaces();
        let local: Vec<String> = interfaces.iter().map(|(_, ip)| ip.clone()).collect();
        let networks = resolve_networks(&config.gateway.addresses, &snapshot.networks, &local);
        let known = listening_ips(&networks, &snapshot.networks, self.pod_ip.as_deref());
        let dial_out = DialOut::of(&interfaces, &snapshot.networks, &known);
        let served = Served {
            bind: bind_addresses_resolved(&config.gateway.addresses, &networks, &local, &dial_out),
            config: Arc::new(config),
        };
        let state = self.bring_up(&served).await;
        let gateway = snapshot.gateway.key();
        let config = &served.config;
        match &state.build_error {
            Some(e) if state.rebuilt => {
                error!("Failed to build route table for Gateway {}: {}", gateway, e)
            }
            None if state.rebuilt => info!(
                "Gateway {} applied ({}): {} HTTP, {} TCP, {} TLS, {} UDP routes",
                gateway,
                snapshot.version,
                config.http_routes.len(),
                config.tcp_routes.len(),
                config.tls_routes.len(),
                config.udp_routes.len(),
            ),
            _ => {}
        }
        InstanceReport {
            applied: snapshot.version.clone(),
            listeners: self.listener_reports(&served, &state.bind_errors),
            apply_error: state.build_error,
            interface_ips: local,
            networks,
            dial_out_ips: dial_out.ips,
            dns_epoch: self.dns_epoch(),
            leaving: false,
            gateway_uid: snapshot.gateway.uid.clone(),
        }
    }

    /// The Gateway is gone (404): close every listener, drop the table and
    /// its certs, turn NotReady. The next apply starts afresh.
    pub async fn clear(&mut self) {
        let closing = lock(&self.data_plane).close_unwanted(&[]);
        for accept_loop in closing {
            let _ = accept_loop.await;
        }
        // An empty pass drops the closed ports' TLS plans: no cert outlives
        // its listener.
        lock(&self.data_plane).add_tcp_listeners(&[], self.routes.clone(), &self.perf);
        let empty = Arc::new(RouteTable::new());
        self.routes.store(empty.clone());
        lock(&self.data_plane).health().prune(&empty);
        self.published.store(None);
        self.last = None;
        self.keep = Keep::default();
        self.kept_until = None;
        if self.ready.swap(false, Ordering::AcqRel) {
            info!("Data plane cleared: no listener bound");
        }
    }

    /// DNS refresh swaps so far.
    pub fn dns_epoch(&self) -> u64 {
        *self.dns_epoch.borrow()
    }

    /// Wakes on each DNS refresh swap: the report's `dnsEpoch` moved.
    pub fn dns_epochs(&self) -> tokio::sync::watch::Receiver<u64> {
        self.dns_epoch.subscribe()
    }

    /// Re-resolve the applied config's backends on the performance config's
    /// interval, swapping the table when the resolved set changes.
    pub fn spawn_dns_refresh(&self, shutdown: CancellationToken) {
        let health = lock(&self.data_plane).health().clone();
        let epoch = self.dns_epoch.clone();
        spawn_dns_refresh(
            self.published.clone(),
            self.routes.clone(),
            health,
            self.perf.dns_refresh_interval,
            shutdown,
            move || epoch.send_modify(|e| *e += 1),
        );
    }

    /// The gate is three-way:
    /// - unchanged fingerprint, every endpoint live: nothing to do. The
    ///   fingerprint covers the cert bytes (no hot-reload can be pending),
    ///   and readiness is read from live accept loops, so a dead listener
    ///   takes the bind path.
    /// - unchanged, not live: the one thing still owed is a bind retry.
    /// - changed: bind, rebuild the table, publish it.
    async fn bring_up(&mut self, served: &Served) -> DataPlaneState {
        let binds = served.binds();
        let fingerprint = data_plane_fingerprint(&served.config, &binds);
        let unchanged = self
            .last
            .clone()
            .filter(|applied| applied.fingerprint == fingerprint);
        if self.settle_readiness(served) {
            if let Some(applied) = &unchanged {
                return DataPlaneState {
                    rebuilt: false,
                    build_error: applied.build_error.clone(),
                    bind_errors: Vec::new(),
                };
            }
        }

        let bind_errors = self.ensure_listeners(&binds).await;
        // Before the build, which may wait on DNS: a listener that failed to
        // bind shows at once.
        self.settle_readiness(served);
        if let Some(applied) = unchanged {
            return DataPlaneState {
                rebuilt: false,
                build_error: applied.build_error,
                bind_errors,
            };
        }

        let last = self.published.load_full();
        let build_error = match build(served.config.clone(), last, self.lookup).await {
            Ok(built) => {
                self.routes.store(built.table.clone());
                lock(&self.data_plane).health().prune(&built.table);
                // Publish only after the table is live: the DNS-refresh task
                // re-resolves from this pair and must never pick up a config
                // whose build failed. Its CAS against the pair's table drops a
                // tick that read the previous pair.
                self.published.store(Some(Arc::new(built)));
                None
            }
            Err(e) => Some(e.to_string()),
        };
        self.settle_readiness(served);
        self.last = Some(Applied {
            fingerprint,
            build_error: build_error.clone(),
        });
        DataPlaneState {
            rebuilt: true,
            build_error,
            bind_errors,
        }
    }

    /// Bring /readyz in line, up or down. Returns whether every required
    /// endpoint has a live accept loop.
    ///
    /// Without a table nothing is routed: a rollout would replace pods that
    /// serve with one that does not yet.
    fn settle_readiness(&self, served: &Served) -> bool {
        let (live, endpoints) = {
            let dp = lock(&self.data_plane);
            // Which listeners terminate nothing is the last pass's to say.
            let required = served.required(&dp);
            (dp.is_ready_for_endpoints(&required), required.len())
        };
        let ready = live && self.published.load().is_some();
        let was_ready = self.ready.swap(ready, Ordering::AcqRel);
        if ready && !was_ready {
            info!(
                "Data plane ready: {} listener endpoint(s) live, {:.1}s after start",
                endpoints,
                self.started.elapsed().as_secs_f32()
            );
        }
        live
    }

    /// Bind the data plane to `binds` (see [`Served::binds`]) and close what
    /// they no longer hold. Returns the bind errors.
    async fn ensure_listeners(&self, binds: &[ListenerConfig]) -> Vec<BindError> {
        info!(
            "Ensuring data plane listeners for ports: {:?}",
            binds.iter().map(|l| l.port).collect::<Vec<_>>()
        );
        let closing = lock(&self.data_plane).close_unwanted(binds);
        // A listener moving between the wildcard and a specific address binds
        // once its old socket is gone, in this apply: the port is dark until
        // then.
        for accept_loop in closing {
            let _ = accept_loop.await;
        }
        let (opened, errors) =
            lock(&self.data_plane).add_tcp_listeners(binds, self.routes.clone(), &self.perf);
        if opened > 0 {
            info!("Opened {} new port(s)", opened);
        }
        for e in &errors {
            warn!("Failed to bind {}: {}", e.endpoint, e.error);
        }
        errors
    }

    /// Each listener's endpoints, bound or not, the unbound ones with their
    /// bind error.
    fn listener_reports(&self, served: &Served, bind_errors: &[BindError]) -> Vec<ListenerReport> {
        let dp = lock(&self.data_plane);
        served
            .config
            .gateway
            .listeners
            .iter()
            .map(|l| ListenerReport {
                name: l.name.clone(),
                endpoints: match served.bind.as_deref() {
                    None => Vec::new(),
                    Some(bind) => required_endpoints(std::slice::from_ref(l), bind)
                        .into_iter()
                        .map(|endpoint| {
                            // Its socket may be a sibling's: it serves none
                            // of it.
                            let refusal = dp.refusal(l);
                            let bound = refusal.is_none()
                                && dp.is_ready_for_endpoints(std::slice::from_ref(&endpoint));
                            let error = refusal.or_else(|| {
                                bind_errors
                                    .iter()
                                    .find(|e| !bound && e.endpoint == endpoint)
                                    .map(|e| e.error.clone())
                            });
                            EndpointReport {
                                error,
                                address: endpoint.address,
                                port: endpoint.port,
                                transport: endpoint.transport,
                                bound,
                            }
                        })
                        .collect(),
                },
            })
            .collect()
    }
}

/// The Gateway as the data plane serves it.
struct Served {
    config: Arc<PortailConfig>,
    /// Where its listeners bind (see
    /// [`bind_addresses`](super::addresses::bind_addresses)).
    bind: Option<Vec<String>>,
}

impl Served {
    /// Its listeners as the data plane binds them: one per bind address,
    /// with `address` set to it; as they are on every interface; none when
    /// nothing may bind.
    fn binds(&self) -> Vec<ListenerConfig> {
        let listeners = &self.config.gateway.listeners;
        match self.bind.as_deref() {
            None => Vec::new(),
            Some([]) => listeners.clone(),
            Some(addresses) => listeners
                .iter()
                .flat_map(|l| {
                    addresses.iter().map(|a| ListenerConfig {
                        address: Some(a.clone()),
                        ..l.clone()
                    })
                })
                .collect(),
        }
    }

    /// The endpoints its listeners must have live to be ready. Unbindable
    /// listeners still count, so readiness stays down. An HTTPS listener
    /// that terminates nothing does not (no certificateRef left, or its
    /// certs failed to build): it can never serve, and counting it took
    /// every other listener of the pod out with it.
    fn required(&self, dp: &DataPlane) -> Vec<Endpoint> {
        let bind = self.bind.as_deref().unwrap_or_default();
        self.config
            .gateway
            .listeners
            .iter()
            .filter(|l| dp.refusal(l).is_none())
            .flat_map(|l| required_endpoints(std::slice::from_ref(l), bind))
            .collect()
    }
}

/// The endpoints the data plane must be bound to for these listeners to
/// be ready. Keyed on each listener's bound port (`target_port` when the
/// controller decoupled it from the published port).
fn required_endpoints(listeners: &[ListenerConfig], bind_addresses: &[String]) -> Vec<Endpoint> {
    let on = |address: Option<&String>, l: &ListenerConfig| Endpoint {
        address: address.cloned(),
        port: l.target_port.unwrap_or(l.port),
        transport: Transport::of(&l.protocol),
    };
    if bind_addresses.is_empty() {
        listeners.iter().map(|l| on(None, l)).collect()
    } else {
        bind_addresses
            .iter()
            .flat_map(|addr| listeners.iter().map(move |l| on(Some(addr), l)))
            .collect()
    }
}

type Lookup = fn(&str, Option<&Found>) -> Result<Found, LookupError>;

/// Build the route table on a blocking thread, a name DNS does not answer for
/// where `last` had it.
async fn build(
    config: Arc<PortailConfig>,
    last: Option<Arc<Published>>,
    lookup: Lookup,
) -> anyhow::Result<Published> {
    tokio::task::spawn_blocking(move || {
        let last = last.map(|l| l.answers.clone()).unwrap_or_default();
        Published::build(config, &last, lookup)
    })
    .await
    .map_err(|e| anyhow::anyhow!("route table build panicked: {}", e))?
}

/// Fingerprint of what the data plane runs: the config (its JSON plus the
/// cert/key bytes and override maps that serde skips) and the bind plan.
/// Hash inputs with non-deterministic iteration order (HashMaps) are
/// canonicalized by sorting.
fn data_plane_fingerprint(config: &PortailConfig, binds: &[ListenerConfig]) -> u64 {
    use std::hash::Hasher;

    fn write_sorted(h: &mut fnv::FnvHasher, mut items: Vec<String>) {
        items.sort_unstable();
        for item in &items {
            h.write(item.as_bytes());
            h.write(&[0]);
        }
    }

    let mut h = fnv::FnvHasher::default();
    if let Ok(bytes) = serde_json::to_vec(config) {
        h.write(&bytes);
    }
    // Fields the JSON serialization skips but an apply still applies:
    // cert/key PEM bytes and the override maps.
    for l in &config.gateway.listeners {
        if let Some(tls) = &l.tls {
            for cr in &tls.certificate_refs {
                h.write(cr.name.as_bytes());
                if let Some(pem) = &cr.cert_pem {
                    h.write(pem);
                }
                if let Some(pem) = &cr.key_pem {
                    h.write(pem);
                }
            }
        }
    }
    write_sorted(
        &mut h,
        config
            .endpoint_overrides
            .iter()
            .map(|(k, v)| format!("ep{:?}={:?}", k, v))
            .chain(
                config
                    .app_protocol_overrides
                    .iter()
                    .map(|(k, v)| format!("ap{:?}={}", k, v)),
            )
            .chain(
                config
                    .headless_target_ports
                    .iter()
                    .map(|(k, v)| format!("ht{:?}={}", k, v)),
            )
            .collect(),
    );
    // What a Service backend may resolve to: a network read again, or the
    // parameters allowing it, rebuilds the table though the routes did not move.
    h.write(format!("{:?}", config.dial_rules).as_bytes());
    for b in binds {
        h.write(format!("{:?}:{}", b.address, b.port).as_bytes());
        h.write(&[0]);
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Protocol;
    use crate::proxy::data_plane::NO_CERTIFICATE;
    use crate::sync::GatewayRef;
    use std::time::Duration;

    fn lc(port: u16, target_port: Option<u16>) -> ListenerConfig {
        ListenerConfig {
            name: "l".to_string(),
            protocol: Protocol::HTTP,
            port,
            target_port,
            hostname: None,
            address: None,
            interface: None,
            tls: None,
            rate_limit: None,
        }
    }

    fn tcp(address: Option<&str>, port: u16) -> Endpoint {
        Endpoint {
            address: address.map(str::to_string),
            port,
            transport: Transport::Tcp,
        }
    }

    #[test]
    fn required_endpoints_keys_on_bound_port() {
        let listeners = [lc(80, Some(8000)), lc(8080, None)];
        let eps = required_endpoints(&listeners, &[]);
        assert!(eps.contains(&tcp(None, 8000)));
        assert!(eps.contains(&tcp(None, 8080)));
        assert!(
            !eps.contains(&tcp(None, 80)),
            "published port must not be the readiness key"
        );
    }

    #[test]
    fn required_endpoints_products_bind_addresses() {
        let listeners = [lc(443, Some(8001))];
        let eps = required_endpoints(
            &listeners,
            &["10.0.0.1".to_string(), "10.0.0.2".to_string()],
        );
        assert_eq!(eps.len(), 2);
        assert!(eps.contains(&tcp(Some("10.0.0.1"), 8001)));
        assert!(eps.contains(&tcp(Some("10.0.0.2"), 8001)));
    }

    /// A UDP listener needs a UDP socket: a TCP one on its port is not it.
    #[test]
    fn required_endpoints_carry_the_transport() {
        let udp = ListenerConfig {
            protocol: Protocol::UDP,
            ..lc(53, None)
        };
        let eps = required_endpoints(&[lc(53, None), udp], &[]);
        assert_eq!(
            eps.iter().map(|e| e.transport).collect::<Vec<_>>(),
            [Transport::Tcp, Transport::Udp]
        );
    }

    /// The skip gate is only sound if the fingerprint is deterministic and
    /// moves with everything the data plane applies, serde-skipped fields
    /// and the bind plan included.
    #[test]
    fn fingerprint_deterministic_and_sensitive() {
        let config = PortailConfig::default();
        let bind = vec!["10.0.0.1".to_string()];
        let fp = |c: &PortailConfig, bind: Option<&[String]>| {
            let served = Served {
                config: Arc::new(c.clone()),
                bind: bind.map(<[String]>::to_vec),
            };
            data_plane_fingerprint(c, &served.binds())
        };

        assert_eq!(fp(&config, Some(&bind)), fp(&config, Some(&bind)));

        // Wildcard, specific address and binding nothing are three plans.
        assert_ne!(fp(&config, Some(&bind)), fp(&config, Some(&[])));
        assert_ne!(fp(&config, Some(&[])), fp(&config, None));

        // Override maps are serde-skipped but change what the table resolves.
        let mut headless = config.clone();
        headless
            .headless_target_ports
            .insert(("db.prod.svc".into(), 5432), 15432);
        assert_ne!(fp(&config, None), fp(&headless, None));

        // So are the cert bytes a hot-reload must pick up.
        let with_cert = |pem: &[u8]| {
            let mut c = config.clone();
            c.gateway.listeners[0].tls = Some(crate::config::TlsConfig {
                mode: crate::config::TlsMode::Terminate,
                certificate_refs: vec![crate::config::CertificateRef {
                    name: "cert".into(),
                    hostname: None,
                    cert_pem: Some(pem.to_vec()),
                    key_pem: Some(b"K".to_vec()),
                    namespace: None,
                }],
            });
            c
        };
        assert_ne!(fp(&with_cert(b"A"), None), fp(&with_cert(b"B"), None));
    }

    fn applier() -> (Applier, Arc<AtomicBool>) {
        let perf = PerformanceConfig::default();
        let data_plane = DataPlane::new(&[], &perf, std::path::Path::new("/unused")).unwrap();
        let ready = Arc::new(AtomicBool::new(false));
        let applier = Applier::new(
            Arc::new(Mutex::new(data_plane)),
            Arc::new(ArcSwap::from_pointee(RouteTable::new())),
            perf,
            ready.clone(),
        );
        (applier, ready)
    }

    /// One HTTP and one TCP listener on free ports, wildcard-bound.
    fn snapshot(http: u16, tcp: u16, generation: i64) -> Snapshot {
        let config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "gw", "listeners": [
                {"name": "http", "protocol": "HTTP", "port": http},
                {"name": "tcp", "protocol": "TCP", "port": tcp},
            ]},
            "tcpRoutes": [{
                "parentRefs": [{"name": "gw", "sectionName": "tcp"}],
                "rules": [{"backendRefs": [{"name": "127.0.0.1", "port": 9}]}],
            }],
        }))
        .unwrap();
        let gateway = GatewayRef {
            namespace: "default".into(),
            name: "gw".into(),
            uid: "gw-uid".into(),
            generation,
        };
        Snapshot::from_config(gateway, config, vec![])
    }

    /// An edge's snapshot: Gateway backend `target.p.gateway:80` at
    /// `endpoints` and Gateway `p/edge` trusted at `trusted`, either marked
    /// pending when `pending`.
    fn edge(endpoints: &[&str], trusted: &[&str], pending: bool, generation: i64) -> Snapshot {
        edge_of(endpoints, trusted, pending, generation, "u1")
    }

    /// [`edge`], both named Gateways of `uid`.
    fn edge_of(
        endpoints: &[&str],
        trusted: &[&str],
        pending: bool,
        generation: i64,
        uid: &str,
    ) -> Snapshot {
        // No listener: nothing here binds, only what is served is read.
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "gw", "listeners": []},
        }))
        .unwrap();
        if !endpoints.is_empty() {
            config.endpoint_overrides.insert(
                ("target.p.gateway".into(), 80),
                endpoints.iter().map(|ip| (ip.to_string(), 8000)).collect(),
            );
        }
        if !trusted.is_empty() {
            config.gateway.proxy_protocol = Some(ProxyProtocolConfig {
                trusted_sources: trusted.iter().map(|s| s.to_string()).collect(),
            });
        }
        let gateway = GatewayRef {
            namespace: "default".into(),
            name: "gw".into(),
            uid: "gw-uid".into(),
            generation,
        };
        let mut snapshot = Snapshot::from_config(gateway, config, vec![]);
        if !endpoints.is_empty() {
            snapshot.backends_from = vec![crate::sync::BackendFrom {
                host: "target.p.gateway".into(),
                port: 80,
                uid: uid.into(),
            }];
        }
        if !trusted.is_empty() {
            snapshot.trusted_from = vec![crate::sync::TrustedFrom {
                gateway: "p/edge".into(),
                uid: uid.into(),
                sources: trusted.iter().map(|s| s.to_string()).collect(),
            }];
        }
        if pending {
            snapshot.pending = crate::sync::Pending {
                backends: vec![crate::sync::PendingBackend {
                    host: "target.p.gateway".into(),
                    port: 80,
                    uid: uid.into(),
                }],
                trusted: vec![crate::sync::PendingTrusted {
                    gateway: "p/edge".into(),
                    uid: uid.into(),
                }],
            };
        }
        snapshot.seal()
    }

    /// What `snapshot`, sent by the controller, serves through `keep` at
    /// `now`: the backend's endpoint IPs, the trusted sources, and when the
    /// first kept value lapses.
    fn served_through(
        keep: &mut Keep,
        snapshot: &Snapshot,
        now: tokio::time::Instant,
    ) -> (Vec<String>, Vec<String>, Option<tokio::time::Instant>) {
        carried_through(keep, snapshot, now, true)
    }

    /// [`served_through`], the snapshot sent by the controller (`vouched`)
    /// or applied again on the data plane's own account.
    fn carried_through(
        keep: &mut Keep,
        snapshot: &Snapshot,
        now: tokio::time::Instant,
        vouched: bool,
    ) -> (Vec<String>, Vec<String>, Option<tokio::time::Instant>) {
        let mut config = snapshot.to_config();
        let until = keep.carry(snapshot, &mut config, now, vouched);
        let endpoints = config
            .endpoint_overrides
            .get(&("target.p.gateway".to_string(), 80))
            .map(|t| t.iter().map(|(ip, _)| ip.clone()).collect())
            .unwrap_or_default();
        let trusted = config
            .gateway
            .proxy_protocol
            .map(|p| p.trusted_sources)
            .unwrap_or_default();
        (endpoints, trusted, until)
    }

    /// A pending item serves what it last did, until one hold from when
    /// it was first seen pending. More pending snapshots, from a reconnect
    /// or a new leader, never move that deadline.
    #[test]
    fn a_pending_item_keeps_what_it_served_for_one_hold_from_first_seen() {
        let t0 = tokio::time::Instant::now();
        let s = Duration::from_secs;
        let mut keep = Keep::default();
        let (endpoints, trusted, until) = served_through(
            &mut keep,
            &edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1),
            t0,
        );
        assert_eq!((endpoints.len(), trusted.len(), until), (1, 1, None));

        let first = t0 + s(1);
        let deadline = first + HOLD;
        for (now, generation) in [(first, 1), (t0 + s(10), 1), (t0 + s(20), 2)] {
            let (endpoints, trusted, until) =
                served_through(&mut keep, &edge(&[], &[], true, generation), now);
            assert_eq!(endpoints, ["10.250.0.7"], "kept at {:?}", now - t0);
            assert_eq!(trusted, ["10.250.0.9/32"], "kept at {:?}", now - t0);
            assert_eq!(until, Some(deadline), "the deadline never moves");
        }
        for now in [deadline, deadline + s(5)] {
            let (endpoints, trusted, until) =
                served_through(&mut keep, &edge(&[], &[], true, 2), now);
            assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
        }
    }

    /// Seen resolved, a later pending starts a fresh hold, keeping what
    /// was resolved last.
    #[test]
    fn a_pending_after_a_resolved_one_starts_a_fresh_hold() {
        let t0 = tokio::time::Instant::now();
        let s = Duration::from_secs;
        let mut keep = Keep::default();
        served_through(
            &mut keep,
            &edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1),
            t0,
        );
        served_through(&mut keep, &edge(&[], &[], true, 1), t0 + s(1));
        served_through(
            &mut keep,
            &edge(&["10.250.0.8"], &["10.250.0.8/32"], false, 1),
            t0 + s(25),
        );
        let later = t0 + s(40);
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], true, 2), later);
        assert_eq!(endpoints, ["10.250.0.8"]);
        assert_eq!(trusted, ["10.250.0.8/32"]);
        assert_eq!(
            until,
            Some(later + HOLD),
            "past the first hold, a fresh one"
        );
    }

    /// A Gateway recreated under the same name is another: what was served
    /// for the old one is never kept for the new.
    #[test]
    fn a_recreated_gateway_keeps_nothing_of_the_old_one() {
        let t0 = tokio::time::Instant::now();
        let mut keep = Keep::default();
        served_through(
            &mut keep,
            &edge_of(&["10.250.0.7"], &["10.250.0.9/32"], false, 1, "u1"),
            t0,
        );
        let (endpoints, trusted, until) = served_through(
            &mut keep,
            &edge_of(&[], &[], true, 2, "u2"),
            t0 + Duration::from_secs(1),
        );
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
    }

    /// A value is kept only while the controller vouched for it within two
    /// holds: applied resolved, or confirmed unchanged since. One a data
    /// plane cut off for minutes still holds is not.
    #[test]
    fn only_a_fresh_value_is_kept() {
        let t0 = tokio::time::Instant::now();
        let s = Duration::from_secs;
        let resolved = edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1);
        let mut keep = Keep::default();
        served_through(&mut keep, &resolved, t0);
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], true, 2), t0 + FRESH + s(1));
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());

        let mut keep = Keep::default();
        served_through(&mut keep, &resolved, t0);
        keep.confirmed(t0 + s(50));
        let pending = t0 + s(70);
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], true, 2), pending);
        assert_eq!((endpoints.len(), trusted.len()), (1, 1), "confirmed at 50s");
        assert_eq!(
            until,
            Some(pending + HOLD),
            "the earlier of the hold and freshness"
        );
    }

    /// A data plane cut off from the controller applies its snapshot again
    /// on its own (rebinds, listener exits): that vouches for nothing. Past
    /// two holds of it, reconnecting to a leader marking the item pending
    /// keeps nothing.
    #[test]
    fn applying_again_on_its_own_never_makes_a_value_fresh() {
        let t0 = tokio::time::Instant::now();
        let s = Duration::from_secs;
        let resolved = edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1);
        let mut keep = Keep::default();
        served_through(&mut keep, &resolved, t0);
        for at in [s(20), s(50), s(80), s(110)] {
            let (endpoints, trusted, _) = carried_through(&mut keep, &resolved, t0 + at, false);
            assert_eq!((endpoints.len(), trusted.len()), (1, 1), "still served");
        }
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], true, 2), t0 + s(120));
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
    }

    /// What a snapshot no longer carries, pending or not, is gone at once:
    /// spec dropped it. Re-added pending, nothing is left to keep.
    #[test]
    fn what_a_snapshot_drops_is_never_kept() {
        let t0 = tokio::time::Instant::now();
        let s = Duration::from_secs;
        let mut keep = Keep::default();
        served_through(
            &mut keep,
            &edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1),
            t0,
        );
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], false, 2), t0 + s(1));
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
        let (endpoints, trusted, until) =
            served_through(&mut keep, &edge(&[], &[], true, 3), t0 + s(2));
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
    }

    /// The marks ride the envelope: a data plane that does not know them
    /// drops them, keeps nothing and fails closed.
    #[test]
    fn a_data_plane_without_pending_keeps_nothing() {
        let t0 = tokio::time::Instant::now();
        let mut keep = Keep::default();
        served_through(
            &mut keep,
            &edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1),
            t0,
        );
        let mut json = serde_json::to_value(edge(&[], &[], true, 2)).unwrap();
        assert!(json.get("pending").is_some() && json["config"].get("pending").is_none());
        let envelope = json.as_object_mut().unwrap();
        envelope.remove("pending");
        envelope.remove("trustedFrom");
        let older: Snapshot = serde_json::from_value(json).unwrap();
        let (endpoints, trusted, until) =
            served_through(&mut keep, &older, t0 + Duration::from_secs(1));
        assert!(endpoints.is_empty() && trusted.is_empty() && until.is_none());
    }

    /// The applier schedules the apply that drops a kept value.
    #[tokio::test]
    async fn an_apply_that_keeps_something_says_until_when() {
        let (mut applier, _ready) = applier();
        applier
            .apply(&edge(&["10.250.0.7"], &["10.250.0.9/32"], false, 1))
            .await;
        assert_eq!(applier.kept_until(), None);
        applier.apply(&edge(&[], &[], true, 2)).await;
        let until = applier.kept_until().expect("kept");
        assert!(until > tokio::time::Instant::now() + HOLD - Duration::from_secs(5));
        applier.clear().await;
        assert_eq!(applier.kept_until(), None);
    }

    fn free_ports() -> (u16, u16) {
        let http = crate::proxy::data_plane::test_ports::wildcard();
        let tcp = std::iter::repeat_with(crate::proxy::data_plane::test_ports::wildcard)
            .find(|&port| port != http)
            .unwrap();
        (http, tcp)
    }

    fn bindable(port: u16) -> bool {
        std::net::TcpListener::bind(("0.0.0.0", port)).is_ok()
    }

    /// The report names every listener's endpoints as bound, at the
    /// snapshot's version; /readyz follows.
    #[test]
    fn an_apply_binds_and_reports() {
        alone("an_apply_binds_and_reports", async {
            let (mut applier, ready) = applier();
            let (http, tcp) = free_ports();
            let snapshot = snapshot(http, tcp, 1);

            let report = applier.apply(&snapshot).await;
            assert_eq!(report.applied, snapshot.version);
            assert_eq!(report.apply_error, None);
            let endpoints: Vec<(&str, Option<&str>, u16, Transport, bool)> = report
                .listeners
                .iter()
                .flat_map(|l| {
                    l.endpoints.iter().map(move |e| {
                        (
                            l.name.as_str(),
                            e.address.as_deref(),
                            e.port,
                            e.transport,
                            e.bound,
                        )
                    })
                })
                .collect();
            assert_eq!(
                endpoints,
                [
                    ("http", None, http, Transport::Tcp, true),
                    ("tcp", None, tcp, Transport::Tcp, true),
                ]
            );
            assert!(ready.load(Ordering::Acquire));
            assert!(!bindable(http) && !bindable(tcp));
        });
    }

    /// A listener bound by a retry of the snapshot already served turns the
    /// pod Ready, with no build to do it.
    #[test]
    fn a_retried_bind_turns_ready() {
        alone("a_retried_bind_turns_ready", async {
            let (mut applier, ready) = applier();
            let (_, tcp) = free_ports();
            let holder = std::net::TcpListener::bind(("0.0.0.0", tcp)).unwrap();
            let snapshot = to_named(tcp, "127.0.0.1");
            applier.apply(&snapshot).await;
            assert!(!ready.load(Ordering::Acquire));
            drop(holder);
            applier.reapply(&snapshot).await;
            assert!(ready.load(Ordering::Acquire));
        });
    }

    /// The listeners accept while the first table waits on DNS, and nothing
    /// is routed until it is there: /readyz says no. It said yes, and a
    /// rollout replaced pods that served.
    #[test]
    fn not_ready_before_the_first_table() {
        static READY: std::sync::OnceLock<Arc<AtomicBool>> = std::sync::OnceLock::new();
        static SEEN: Mutex<Vec<bool>> = Mutex::new(Vec::new());
        alone("not_ready_before_the_first_table", async {
            let (mut applier, ready) = applier();
            READY.set(ready.clone()).unwrap();
            applier.lookup = |_, _| {
                let ready = READY.get().unwrap().load(Ordering::Acquire);
                SEEN.lock().unwrap().push(ready);
                crate::dns::at(&[1])
            };
            let (_, tcp) = free_ports();

            applier.apply(&to_named(tcp, "a.svc")).await;
            assert!(ready.load(Ordering::Acquire));
            applier.apply(&to_named(tcp, "b.svc")).await;
            assert!(ready.load(Ordering::Acquire));
            applier.clear().await;
            applier.apply(&to_named(tcp, "b.svc")).await;
            assert!(ready.load(Ordering::Acquire));
            assert_eq!(*SEEN.lock().unwrap(), [false, true, false]);
        });
    }

    fn snapshot_of(config: serde_json::Value) -> Snapshot {
        let gateway = GatewayRef {
            namespace: "default".into(),
            name: "gw".into(),
            uid: "gw-uid".into(),
            generation: 1,
        };
        Snapshot::from_config(gateway, serde_json::from_value(config).unwrap(), vec![])
    }

    /// A TCP listener on `port` whose route dials `backend`.
    fn to_named(port: u16, backend: &str) -> Snapshot {
        snapshot_of(serde_json::json!({
            "gateway": {"name": "gw", "listeners": [
                {"name": "tcp", "protocol": "TCP", "port": port},
            ]},
            "tcpRoutes": [{
                "parentRefs": [{"name": "gw", "sectionName": "tcp"}],
                "rules": [{"backendRefs": [{"name": backend, "port": 9}]}],
            }],
        }))
    }

    /// A newer controller's snapshot, with a field this data plane does not
    /// know hashed into its version, applies and reports that version.
    #[tokio::test]
    async fn a_newer_controllers_snapshot_applies() {
        let (mut applier, _) = applier();
        let config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "gw", "listeners": [
                {"name": "http", "protocol": "HTTP", "port": crate::proxy::data_plane::test_ports::wildcard()},
            ]},
        }))
        .unwrap();
        let gateway = GatewayRef {
            namespace: "default".into(),
            name: "gw".into(),
            uid: "gw-uid".into(),
            generation: 1,
        };
        let mut json =
            serde_json::to_value(Snapshot::from_config(gateway, config, vec![])).unwrap();
        json["runtime"] = serde_json::json!({"workers": 4});
        json["version"] = serde_json::json!("");
        let version =
            crate::sync::sha256_hex(&serde_json::to_vec(&json).unwrap())[..16].to_string();
        json["version"] = serde_json::json!(version);
        let received: Snapshot = serde_json::from_value(json).unwrap();

        let report = applier.apply(&received).await;
        assert_eq!(report.applied, version);
        assert_eq!(report.apply_error, None);
    }

    /// A generation bump with the same config rebuilds nothing.
    #[tokio::test]
    async fn an_unchanged_config_is_not_rebuilt() {
        let (mut applier, _) = applier();
        let (http, tcp) = free_ports();
        applier.apply(&snapshot(http, tcp, 1)).await;
        let table = applier.routes.load_full();

        let bumped = snapshot(http, tcp, 2);
        let report = applier.apply(&bumped).await;
        assert_eq!(report.applied, bumped.version);
        assert!(Arc::ptr_eq(&table, &applier.routes.load_full()));
    }

    /// A config applied while DNS is out dials a name it shares with the
    /// last one where that found it; a cleared Gateway's names are forgotten.
    #[tokio::test]
    async fn an_apply_during_a_dns_outage_keeps_the_names_it_knows() {
        let (mut applier, _) = applier();
        let (_, tcp) = free_ports();
        let weighing = |weight: u32| {
            let config = serde_json::json!({
                "gateway": {"name": "gw", "listeners": [
                    {"name": "tcp", "protocol": "TCP", "port": tcp},
                ]},
                "tcpRoutes": [{
                    "parentRefs": [{"name": "gw", "sectionName": "tcp"}],
                    "rules": [{"backendRefs": [{"name": "a.svc", "port": 9, "weight": weight}]}],
                }],
            });
            let gateway = snapshot(0, 0, weight.into()).gateway;
            Snapshot::from_config(gateway, serde_json::from_value(config).unwrap(), vec![])
        };
        let dialed = |applier: &Applier| -> Vec<(String, u32)> {
            let table = applier.routes.load_full();
            let backends = table.tcp_routes.values().flatten();
            backends
                .map(|b| (b.socket_addr.to_string(), b.weight))
                .collect()
        };

        applier.lookup = |_, _| crate::dns::at(&[1]);
        applier.apply(&weighing(1)).await;
        assert_eq!(dialed(&applier), [("10.0.0.1:9".to_string(), 1)]);

        applier.lookup = crate::dns::down;
        applier.apply(&weighing(2)).await;
        assert_eq!(dialed(&applier), [("10.0.0.1:9".to_string(), 2)]);

        applier.clear().await;
        applier.apply(&weighing(3)).await;
        assert_eq!(dialed(&applier), []);
    }

    /// A port held elsewhere is reported unbound, with the bind error.
    #[tokio::test]
    async fn a_held_port_is_reported_unbound() {
        let (mut applier, ready) = applier();
        // Held before the apply: another test probing the same port cannot
        // take it in between.
        let (tcp, _held) = std::iter::repeat_with(crate::proxy::data_plane::test_ports::wildcard)
            .find_map(|port| Some((port, std::net::TcpListener::bind(("0.0.0.0", port)).ok()?)))
            .unwrap();
        let http = crate::proxy::data_plane::test_ports::wildcard();

        let report = applier.apply(&snapshot(http, tcp, 1)).await;
        let tcp_endpoint = &report.listeners[1].endpoints[0];
        assert!(!tcp_endpoint.bound);
        assert!(
            tcp_endpoint
                .error
                .as_deref()
                .is_some_and(|e| e.contains("bind")),
            "{tcp_endpoint:?}"
        );
        assert!(!ready.load(Ordering::Acquire));
    }

    /// A TCP and a UDP listener on one port both bind, and the report says
    /// so per transport.
    #[test]
    fn tcp_and_udp_on_one_port_both_report_bound() {
        alone("tcp_and_udp_on_one_port_both_report_bound", async {
            let (mut applier, ready) = applier();
            let port = std::iter::repeat_with(crate::proxy::data_plane::test_ports::wildcard)
                .find(|&port| std::net::UdpSocket::bind(("0.0.0.0", port)).is_ok())
                .unwrap();
            let config: PortailConfig = serde_json::from_value(serde_json::json!({
                "gateway": {"name": "gw", "listeners": [
                    {"name": "tcp", "protocol": "TCP", "port": port},
                    {"name": "udp", "protocol": "UDP", "port": port},
                ]},
            }))
            .unwrap();
            let gateway = GatewayRef {
                namespace: "default".into(),
                name: "gw".into(),
                uid: "gw-uid".into(),
                generation: 1,
            };

            let report = applier
                .apply(&Snapshot::from_config(gateway, config, vec![]))
                .await;
            let endpoints: Vec<(&str, Transport, bool)> = report
                .listeners
                .iter()
                .flat_map(|l| {
                    l.endpoints
                        .iter()
                        .map(move |e| (l.name.as_str(), e.transport, e.bound))
                })
                .collect();
            assert_eq!(
                endpoints,
                [("tcp", Transport::Tcp, true), ("udp", Transport::Udp, true)]
            );
            assert!(ready.load(Ordering::Acquire));
        });
    }

    /// An HTTPS listener with `refs` (Secret name, cert PEM, key PEM) and
    /// an HTTP one, on `(https, http)`.
    fn https_and_http((https, http): (u16, u16), refs: &[(&str, &[u8], &[u8])]) -> Snapshot {
        let names: Vec<_> = refs
            .iter()
            .map(|(name, ..)| serde_json::json!({"name": name}))
            .collect();
        let mut config: PortailConfig = serde_json::from_value(serde_json::json!({
            "gateway": {"name": "gw", "listeners": [
                {"name": "https", "protocol": "HTTPS", "port": https,
                 "tls": {"mode": "Terminate", "certificateRefs": names}},
                {"name": "http", "protocol": "HTTP", "port": http},
            ]},
        }))
        .unwrap();
        let tls = config.gateway.listeners[0].tls.as_mut().unwrap();
        for (r, (_, cert, key)) in tls.certificate_refs.iter_mut().zip(refs) {
            r.cert_pem = Some(cert.to_vec());
            r.key_pem = Some(key.to_vec());
        }
        let gateway = GatewayRef {
            namespace: "default".into(),
            name: "gw".into(),
            uid: "gw-uid".into(),
            generation: 1,
        };
        Snapshot::from_config(gateway, config, vec![])
    }

    /// An HTTPS listener whose certs fail to build terminates nothing, as
    /// a revoked one: out of readiness, reported unbound with the build
    /// error, its port closed on a running data plane, and the pod's other
    /// listeners serve on. It counted for readiness, and the whole pod went
    /// NotReady.
    #[test]
    fn a_listener_whose_certs_fail_keeps_the_pod_ready() {
        alone("a_listener_whose_certs_fail_keeps_the_pod_ready", async {
            let bad: (&str, &[u8], &[u8]) = ("bad", b"not a cert", b"not a key");
            let (mut fresh, fresh_ready) = applier();
            let report = fresh.apply(&https_and_http(free_ports(), &[bad])).await;
            assert!(fresh_ready.load(Ordering::Acquire), "{report:?}");
            let https = &report.listeners[0].endpoints[0];
            assert!(!https.bound);
            assert!(
                https
                    .error
                    .as_deref()
                    .is_some_and(|e| e.starts_with("TLS config build failed")),
                "{https:?}"
            );
            assert!(report.listeners[1].endpoints[0].bound);

            let Some((cert, key)) = crate::proxy::tls::test_util::generate_test_cert("app.test")
            else {
                return; // openssl unavailable
            };
            let (mut running, running_ready) = applier();
            let ports = free_ports();
            let good = https_and_http(ports, &[("good", &cert, &key)]);
            running.apply(&good).await;
            assert!(running_ready.load(Ordering::Acquire));
            let report = running.apply(&https_and_http(ports, &[bad])).await;
            assert!(running_ready.load(Ordering::Acquire), "{report:?}");
            assert!(!report.listeners[0].endpoints[0].bound);
            assert!(report.listeners[1].endpoints[0].bound);
        });
    }

    /// A revoked listener (no certificateRef left) is out of readiness and
    /// reported unbound with why, whether the data plane starts with it or
    /// served its certs before: the binds and the report end the same.
    #[test]
    fn a_revoked_listener_ends_the_same_fresh_or_running() {
        alone("a_revoked_listener_ends_the_same_fresh_or_running", async {
            let Some((cert, key)) = crate::proxy::tls::test_util::generate_test_cert("app.test")
            else {
                return; // openssl unavailable
            };
            let snapshot = |ports, with_cert: bool| match with_cert {
                true => https_and_http(ports, &[("cert", &cert, &key)]),
                false => https_and_http(ports, &[]),
            };
            // Ports differ between the two: neither binds one the other just
            // closed.
            let shape = |report: &InstanceReport| -> Vec<(String, bool, Option<String>)> {
                report
                    .listeners
                    .iter()
                    .flat_map(|l| {
                        l.endpoints
                            .iter()
                            .map(|e| (l.name.clone(), e.bound, e.error.clone()))
                    })
                    .collect()
            };
            let https_endpoint = |port| Endpoint {
                address: None,
                port,
                transport: Transport::Tcp,
            };

            let (mut fresh, fresh_ready) = applier();
            let ports = free_ports();
            let fresh_report = fresh.apply(&snapshot(ports, false)).await;
            assert!(fresh_ready.load(Ordering::Acquire));
            let fresh_bound =
                lock(&fresh.data_plane).is_ready_for_endpoints(&[https_endpoint(ports.0)]);
            assert!(!fresh_bound);

            let (mut running, running_ready) = applier();
            let ports = free_ports();
            running.apply(&snapshot(ports, true)).await;
            assert!(running_ready.load(Ordering::Acquire));
            assert!(lock(&running.data_plane).is_ready_for_endpoints(&[https_endpoint(ports.0)]));
            let running_report = running.apply(&snapshot(ports, false)).await;
            assert!(running_ready.load(Ordering::Acquire));
            assert_eq!(shape(&running_report), shape(&fresh_report));
            assert_eq!(
                shape(&running_report),
                [
                    ("https".to_string(), false, Some(NO_CERTIFICATE.to_string())),
                    ("http".to_string(), true, None),
                ]
            );
            assert!(!lock(&running.data_plane).is_ready_for_endpoints(&[https_endpoint(ports.0)]));
            let closing = lock(&running.data_plane).close_unwanted(&[]);
            for accept_loop in closing {
                accept_loop.await.unwrap();
            }
            assert!(
                bindable(ports.0),
                "the running data plane kept the revoked port"
            );
        });
    }

    /// Runs `test` in a process of its own, on a current-thread runtime:
    /// it binds a port it just saw freed, and a child another test spawns
    /// holds this process's sockets until its exec.
    fn alone(name: &str, test: impl std::future::Future<Output = ()>) {
        if crate::proxy::test_util::in_own_process(module_path!(), name) {
            tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap()
                .block_on(test);
        }
    }

    /// The DNS refresh rebuilds from the published config: it carries the
    /// snapshot's dial rules, so a name re-resolved there meets them too.
    #[tokio::test]
    async fn the_published_config_carries_the_snapshots_dial_rules() {
        let (mut applier, _) = applier();
        let mut snapshot = edge(&[], &[], false, 1);
        snapshot.networks = vec![crate::sync::NetworkCidrs {
            name: "transit".into(),
            cidrs: vec!["10.250.0.0/16".into()],
            listeners: false,
        }];
        let snapshot = snapshot.seal();
        applier.apply(&snapshot).await;
        let published = applier.published.load_full().expect("published");
        let rules = published
            .config
            .dial_rules
            .clone()
            .expect("the snapshot's rules");
        assert!(rules.refuses("10.250.0.9".parse().unwrap(), true).is_some());
        assert_eq!(rules.refuses("10.128.0.5".parse().unwrap(), true), None);
    }

    /// A 404 closes every listener and turns NotReady; the next snapshot
    /// binds again.
    #[test]
    fn clear_closes_every_listener() {
        alone("clear_closes_every_listener", async {
            let (mut applier, ready) = applier();
            let (http, tcp) = free_ports();
            let snapshot = snapshot(http, tcp, 1);
            applier.apply(&snapshot).await;

            applier.clear().await;
            assert!(!ready.load(Ordering::Acquire));
            assert!(applier.published.load().is_none());
            assert!(
                bindable(http) && bindable(tcp),
                "the cleared ports are released"
            );

            applier.apply(&snapshot).await;
            assert!(ready.load(Ordering::Acquire), "bound again after a clear");
        });
    }
}
