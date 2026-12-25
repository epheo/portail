//! DNS-layer refresh of resolved backends (STRICT_DNS-style).
//!
//! Each portail pod serves a single Gateway and dials every address its
//! backends' names resolve to. Headless pods come and go without any
//! Gateway/Route/EndpointSlice change, so freshness is bounded by DNS, not the
//! apiserver: this task asks again, on an interval, for each name the live table
//! was built from, builds a new table when a name's set of addresses changed,
//! and swaps it in **only when it dials other addresses**. A name DNS does not
//! answer for keeps its last ones (see [`Answers`]): an outage of DNS is not one
//! of the backends.
//!
//! It deliberately reuses the existing `Arc<ArcSwap<RouteTable>>` swap that
//! already backs config reload - a DNS change triggers the same atomic swap an
//! apply would, with no apiserver call and no hot-path change (every
//! resolved address is an ordinary fixed-`socket_addr` backend). Health state is
//! keyed by `socket_addr` and lives outside the table: a swap prunes the pods
//! that left it, so surviving pods keep their passive-health status and new or
//! recycled pod IPs start optimistically healthy, matching the apply-driven
//! swap.
//!
//! The swap is a **compare-and-swap** against the table this task snapshotted at
//! the start of the tick: the [`Applier`](super::Applier) is a second,
//! authoritative writer of the same cell, so if it stores a fresher table
//! during this task's (blocking) re-resolve, the CAS leaves that table in
//! place and this tick is dropped. That keeps the task stateless and unable
//! to clobber a just-applied config change.
//!
//! The config and the table built from it are read as one [`Published`] pair.
//! From two cells, a tick could pair an older config with a newer table and
//! CAS a table built from the older config into place.

use std::sync::Arc;
use std::time::Duration;

use arc_swap::{ArcSwap, ArcSwapOption};
use tokio_util::sync::CancellationToken;

use crate::config::core::BuildPolicy;
use crate::config::PortailConfig;
use crate::dns::{Answers, Found, LookupError};
use crate::logging::{debug, info, warn};
use crate::metrics::METRICS;
use crate::proxy::health::HealthRegistry;
use crate::routing::RouteTable;

/// A config, and the route table built from it and from `answers`.
pub struct Published {
    pub config: Arc<PortailConfig>,
    pub table: Arc<RouteTable>,
    pub answers: Arc<Answers>,
}

impl Published {
    /// Build `config`'s table, a name that gets no answer where `last` had
    /// it. Blocks: DNS, and regex compilation.
    pub(super) fn build(
        config: Arc<PortailConfig>,
        last: &Answers,
        lookup: impl Fn(&str, Option<&Found>) -> Result<Found, LookupError>,
    ) -> anyhow::Result<Self> {
        let mut answers = Answers::default();
        let table = config.build_route_table(BuildPolicy::Lenient, &mut |name, port| {
            Ok(answers.ask(last, name, port, &lookup)?)
        })?;
        Ok(Self {
            config,
            table: Arc::new(table),
            answers: Arc::new(answers),
        })
    }

    /// This config on what DNS says now. `None`: every name has the
    /// addresses it had, and nothing was built. This very table, when the
    /// one built dials no other address. Blocks, as [`build`](Self::build).
    fn refreshed(
        &self,
        lookup: impl Fn(&str, Option<&Found>) -> Result<Found, LookupError>,
    ) -> anyhow::Result<Option<Self>> {
        let answers = self.answers.again(lookup);
        if answers.same_sets(&self.answers) {
            return Ok(None);
        }
        let table = self
            .config
            .build_route_table(BuildPolicy::Lenient, &mut |name, port| {
                Ok(answers.get(name, port)?)
            })?;
        Ok(Some(Self {
            config: self.config.clone(),
            table: if table.dials_as(&self.table) {
                self.table.clone()
            } else {
                Arc::new(table)
            },
            answers: Arc::new(answers),
        }))
    }
}

/// Spawn the background DNS-refresh task.
///
/// `published` is the shared cell the Applier publishes its last-built
/// config and table into. This task is spawned only in data-plane mode (the
/// standalone config-file path re-resolves on reload via `config_watcher`,
/// not here), and it no-ops on each tick until the first apply populates
/// the cell. A zero `interval` disables the task entirely.
///
/// `on_swap` runs after each swap: the backends' pods changed.
pub fn spawn_dns_refresh(
    published: Arc<ArcSwapOption<Published>>,
    routes: Arc<ArcSwap<RouteTable>>,
    health: Arc<HealthRegistry>,
    interval: Duration,
    shutdown: CancellationToken,
    on_swap: impl Fn() + Send + 'static,
) {
    if interval.is_zero() {
        info!("DNS refresh disabled (interval is zero)");
        return;
    }

    tokio::spawn(async move {
        info!("DNS refresh task started (every {:?})", interval);

        let mut ticker = tokio::time::interval(interval);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        // interval()'s first tick fires immediately; consume it so the first
        // re-resolve happens after a full interval, not at startup.
        ticker.tick().await;

        loop {
            tokio::select! {
                _ = ticker.tick() => {}
                _ = shutdown.cancelled() => {
                    debug!("DNS refresh task shutting down");
                    break;
                }
            }

            // The pair's table is the one to replace: the CAS in
            // `apply_refresh` tells whether an apply swapped a fresher
            // table in while we were resolving.
            let Some(pair) = published.load_full() else {
                continue;
            };
            let was = pair.clone();
            let refreshed =
                tokio::task::spawn_blocking(move || was.refreshed(crate::dns::lookup)).await;
            let built = match refreshed {
                Ok(Ok(Some(built))) => built,
                Ok(Ok(None)) => {
                    METRICS.dns_refresh_unchanged_total.inc();
                    continue;
                }
                Ok(Err(e)) => {
                    warn!(
                        "DNS refresh: route-table rebuild failed, keeping current table: {}",
                        e
                    );
                    continue;
                }
                Err(e) => {
                    warn!("DNS refresh: rebuild task panicked: {}", e);
                    continue;
                }
            };

            match apply_refresh(&published, &routes, &pair, built) {
                SwapOutcome::Swapped => {
                    health.prune(&routes.load());
                    METRICS.dns_refresh_swaps_total.inc();
                    info!("DNS refresh: resolved backend set changed; route table swapped");
                    on_swap();
                }
                SwapOutcome::Superseded => {
                    METRICS.dns_refresh_superseded_total.inc();
                    debug!("DNS refresh: an apply swapped concurrently; dropping re-resolved table")
                }
                SwapOutcome::Unchanged => METRICS.dns_refresh_unchanged_total.inc(),
            }
        }
    });
}

/// Outcome of one DNS-refresh swap attempt.
#[derive(Debug, PartialEq, Eq)]
enum SwapOutcome {
    /// The live table already dials these addresses: only the answers moved.
    Unchanged,
    /// Re-resolved table installed.
    Swapped,
    /// A concurrent writer (the Applier) swapped first — re-resolve dropped.
    Superseded,
}

/// Install `built`, refreshed from `pair`, in place of `pair`, but only if no
/// other writer swapped in the meantime.
///
/// The compare-and-swap against `pair.table` is what stops a slow re-resolve
/// from clobbering a fresh apply: if the Applier stored a newer table
/// while we were resolving, the CAS leaves it in place and we drop our
/// (now-stale) rebuild.
fn apply_refresh(
    published: &ArcSwapOption<Published>,
    routes: &ArcSwap<RouteTable>,
    pair: &Arc<Published>,
    built: Published,
) -> SwapOutcome {
    let same = Arc::ptr_eq(&pair.table, &built.table);
    let prev = routes.compare_and_swap(&pair.table, built.table.clone());
    if !Arc::ptr_eq(&pair.table, &prev) {
        return SwapOutcome::Superseded;
    }
    // The next tick must compare against what is now live. An apply
    // that published since keeps its newer pair.
    published.compare_and_swap(&Some(pair.clone()), Some(Arc::new(built)));
    if same {
        SwapOutcome::Unchanged
    } else {
        SwapOutcome::Swapped
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dns::{at, down};

    /// Two hostnames, each to its own Service.
    fn config() -> Arc<PortailConfig> {
        let route = |host: &str, backend: &str| {
            serde_json::json!({
                "parentRefs": [{"name": "g", "sectionName": "h"}],
                "hostnames": [host],
                "rules": [{"backendRefs": [{"name": backend, "port": 8001}]}]
            })
        };
        let config = serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "h", "protocol": "HTTP", "port": 80}]},
            "httpRoutes": [route("a.example", "a.svc"), route("b.example", "b.svc")]
        });
        Arc::new(serde_json::from_value(config).unwrap())
    }

    type Said = Result<Found, LookupError>;

    /// DNS answering `a` for a.svc and `b` for b.svc, none for no address.
    fn dns(a: &'static [u8], b: &'static [u8]) -> impl Fn(&str, Option<&Found>) -> Said {
        move |name, _| at(if name == "a.svc" { a } else { b })
    }

    fn built(lookup: impl Fn(&str, Option<&Found>) -> Said) -> Published {
        Published::build(config(), &Answers::default(), lookup).unwrap()
    }

    /// Where `host`'s requests go, in address order.
    fn backends(table: &RouteTable, host: &str) -> Vec<String> {
        let rule = table
            .find_http_route(host, "GET", "/", &[], "", 80)
            .unwrap();
        let mut addrs: Vec<_> = rule.backends.iter().map(|b| b.socket_addr).collect();
        addrs.sort();
        addrs.iter().map(ToString::to_string).collect()
    }

    /// The cells as an apply leaves them.
    fn applied(
        published: Published,
    ) -> (
        ArcSwapOption<Published>,
        ArcSwap<RouteTable>,
        Arc<Published>,
    ) {
        let pair = Arc::new(published);
        (
            ArcSwapOption::new(Some(pair.clone())),
            ArcSwap::new(pair.table.clone()),
            pair,
        )
    }

    #[test]
    fn reordered_records_build_nothing() {
        let was = built(dns(&[1, 2], &[3]));
        assert!(was.refreshed(dns(&[2, 1], &[3])).unwrap().is_none());
    }

    #[test]
    fn a_replaced_pod_is_built_in() {
        let was = built(dns(&[1, 2], &[3]));
        let now = was.refreshed(dns(&[1, 4], &[3])).unwrap().unwrap();
        assert_eq!(
            backends(&now.table, "a.example"),
            ["10.0.0.1:8001", "10.0.0.4:8001"]
        );
        // The next refresh compares against these answers.
        assert!(now.refreshed(dns(&[1, 4], &[3])).unwrap().is_none());
    }

    /// The addresses overall are the same, and each Service's are not.
    #[test]
    fn addresses_moved_between_two_services_are_seen() {
        let was = built(dns(&[1], &[2]));
        let now = was.refreshed(dns(&[2], &[1])).unwrap().unwrap();
        assert_eq!(backends(&now.table, "a.example"), ["10.0.0.2:8001"]);
        assert_eq!(backends(&now.table, "b.example"), ["10.0.0.1:8001"]);
    }

    #[test]
    fn a_dns_outage_changes_nothing_and_a_name_gone_empties_its_backend() {
        let was = built(dns(&[1, 2], &[3]));
        assert!(was.refreshed(down).unwrap().is_none());

        // One name unanswered, the other moved: only the other changes.
        let half = |name: &str, last: Option<&Found>| match name {
            "a.svc" => down(name, last),
            _ => at(&[5]),
        };
        let now = was.refreshed(half).unwrap().unwrap();
        assert_eq!(
            backends(&now.table, "a.example"),
            ["10.0.0.1:8001", "10.0.0.2:8001"]
        );
        assert_eq!(backends(&now.table, "b.example"), ["10.0.0.5:8001"]);

        let now = was.refreshed(dns(&[], &[])).unwrap().unwrap();
        assert!(backends(&now.table, "a.example").is_empty());
        // And back, once it has addresses again.
        let now = now.refreshed(dns(&[6], &[3])).unwrap().unwrap();
        assert_eq!(backends(&now.table, "a.example"), ["10.0.0.6:8001"]);
    }

    /// An ExternalName dials one address of its set: records that come and
    /// go around it move nothing, and swap nothing.
    #[test]
    fn a_set_that_moves_around_the_address_dialed_swaps_nothing() {
        let mut config = (*config()).clone();
        let external = ("a.svc".to_string(), 8001);
        config
            .endpoint_overrides
            .insert(external, vec![("a.example.org".to_string(), 443)]);
        let one = |ips: &'static [u8]| {
            move |name: &str, _: Option<&Found>| {
                at(if name == "a.example.org" { ips } else { &[9] })
            }
        };
        let was = Published::build(Arc::new(config), &Answers::default(), one(&[1, 2])).unwrap();
        let picked = backends(&was.table, "a.example");
        let (kept, other): (&[u8], &[u8]) = if picked == ["10.0.0.1:443"] {
            (&[1], &[2])
        } else {
            (&[2], &[1])
        };
        let (published, routes, pair) = applied(was);

        let now = pair.refreshed(one(kept)).unwrap().unwrap();
        let outcome = apply_refresh(&published, &routes, &pair, now);
        assert_eq!(outcome, SwapOutcome::Unchanged);
        assert!(Arc::ptr_eq(&routes.load_full(), &pair.table));
        // The answers moved on: the next refresh compares against them.
        let pair = published.load_full().unwrap();
        assert!(pair.refreshed(one(kept)).unwrap().is_none());

        let now = pair.refreshed(one(other)).unwrap().unwrap();
        let outcome = apply_refresh(&published, &routes, &pair, now);
        assert_eq!(outcome, SwapOutcome::Swapped);
    }

    /// A config applied during an outage dials the names it shares with the
    /// last one where they were.
    #[test]
    fn an_apply_during_an_outage_keeps_known_backends() {
        let was = built(dns(&[1], &[2]));
        let now = Published::build(config(), &was.answers, down).unwrap();
        assert_eq!(backends(&now.table, "a.example"), ["10.0.0.1:8001"]);
        assert_eq!(backends(&now.table, "b.example"), ["10.0.0.2:8001"]);
    }

    #[test]
    fn a_refresh_swaps_table_and_pair() {
        let (published, routes, pair) = applied(built(dns(&[1], &[2])));
        let now = pair.refreshed(dns(&[3], &[2])).unwrap().unwrap();
        assert_eq!(
            apply_refresh(&published, &routes, &pair, now),
            SwapOutcome::Swapped
        );
        let live = routes.load_full();
        assert_eq!(backends(&live, "a.example"), ["10.0.0.3:8001"]);
        // The pair follows, so the next tick compares against the live table.
        let now = published.load_full().unwrap();
        assert!(Arc::ptr_eq(&now.table, &live));
        assert!(Arc::ptr_eq(&now.config, &pair.config));
    }

    /// A swap is reported: the backends' pods changed.
    #[tokio::test]
    async fn swap_runs_on_swap() {
        // Resolved elsewhere when applied: the hosts file differs.
        let config = serde_json::json!({
            "gateway": {"name": "g", "listeners": [{"name": "h", "protocol": "HTTP", "port": 80}]},
            "httpRoutes": [{
                "parentRefs": [{"name": "g", "sectionName": "h"}],
                "hostnames": ["a.example"],
                "rules": [{"backendRefs": [{"name": "localhost", "port": 8001}]}]
            }]
        });
        let config = Arc::new(serde_json::from_value(config).unwrap());
        let (published, routes, _) =
            applied(Published::build(config, &Answers::default(), dns(&[], &[1])).unwrap());
        let (swapped, mut on_swap) = tokio::sync::mpsc::unbounded_channel();
        let shutdown = CancellationToken::new();
        spawn_dns_refresh(
            Arc::new(published),
            Arc::new(routes),
            Arc::new(HealthRegistry::new()),
            Duration::from_millis(10),
            shutdown.clone(),
            move || {
                let _ = swapped.send(());
            },
        );
        let called = tokio::time::timeout(Duration::from_secs(5), on_swap.recv()).await;
        shutdown.cancel();
        assert!(matches!(called, Ok(Some(()))));
    }

    /// An apply stores its table, then its pair. A tick reading between the
    /// two sees the old pair, whose table is no longer live: its rebuild from
    /// the old config must not take the place of the apply's table.
    #[test]
    fn a_concurrent_apply_is_not_clobbered() {
        let (published, routes, pair) = applied(built(dns(&[1], &[2])));
        let fresher = built(dns(&[9], &[2])).table;
        routes.store(fresher.clone());

        let stale = pair.refreshed(dns(&[3], &[2])).unwrap().unwrap();
        assert_eq!(
            apply_refresh(&published, &routes, &pair, stale),
            SwapOutcome::Superseded
        );
        assert!(Arc::ptr_eq(&routes.load_full(), &fresher));
    }
}
