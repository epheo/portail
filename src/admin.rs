//! Management endpoint: liveness + readiness probes + metrics scrape.
//!
//! Serves a tiny HTTP/1.1 responder on a dedicated management port.
//! `GET /metrics` returns the process metrics in Prometheus text format.
//! `GET /livez` is always `200` once the process is up: it answers "should
//! kubelet restart this process", nothing more. A livenessProbe must point
//! here — never at a data-plane port or Gateway VIP: kubelet dials those
//! from the host netns, the one path with no delivery guarantee to a
//! localnet/UDN VIP, and a restart cannot fix fabric conditions anyway
//! (VIP reachability belongs to blackbox monitoring, from a client vantage).
//! Any other path returns the readiness state: `200` while the data plane
//! has a route table and live accept loops on this instance's listener ports,
//! `503` otherwise.
//!
//! Wired by the operator as the data-plane pod's `readinessProbe` (default
//! path) and `livenessProbe` (`/livez`), so traffic gates on real binds while
//! restarts only trigger on a genuinely dead process — and the Gateway
//! `Programmed` condition (derived from readiness) stays meaningful.

use std::borrow::Cow;
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;

use crate::logging::{info, warn};
use crate::proxy::{data_plane, listener::AcceptBackoff};

const READY_200: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\nready";
const NOT_READY_503: &[u8] =
    b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 9\r\nConnection: close\r\n\r\nnot ready";
const LIVE_200: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\nConnection: close\r\n\r\nlive";

/// Extract the request-target from the request line. Only the request line is
/// inspected — this is a dedicated management port, not a router. Accepts any
/// method and any sub-path fragment boundary ("/metrics?..." etc.).
fn request_path(buf: &[u8]) -> &[u8] {
    let line = buf.split(|&b| b == b'\r').next().unwrap_or(buf);
    let mut parts = line.split(|&b| b == b' ');
    let _method = parts.next();
    parts.next().unwrap_or(b"")
}

#[derive(Debug, PartialEq)]
enum Probe {
    Metrics,
    Livez,
    Other,
}

fn classify(buf: &[u8]) -> Probe {
    let path = request_path(buf);
    if path == b"/metrics" || path.starts_with(b"/metrics?") {
        Probe::Metrics
    } else if path == b"/livez" || path.starts_with(b"/livez?") {
        Probe::Livez
    } else {
        Probe::Other
    }
}

fn metrics_response(ready: bool) -> Vec<u8> {
    let body = crate::metrics::render(ready);
    let mut resp = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain; version=0.0.4; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    )
    .into_bytes();
    resp.extend_from_slice(body.as_bytes());
    resp
}

/// Run the management HTTP server on `address`, or every interface, until
/// shutdown: `/metrics` scrapes, any other path is the readiness probe.
pub async fn serve(
    address: Option<IpAddr>,
    port: u16,
    ready: Arc<AtomicBool>,
    shutdown: CancellationToken,
) {
    let addr = SocketAddr::new(address.unwrap_or(Ipv6Addr::UNSPECIFIED.into()), port);
    let listener = match data_plane::listen(address, port, None, None) {
        Ok(l) => l,
        Err(e) => {
            warn!("Admin endpoint failed to bind {}: {}", addr, e);
            return;
        }
    };
    info!(
        "Admin endpoint listening on {} (/livez, /readyz, /metrics)",
        addr
    );

    let mut backoff = AcceptBackoff::default();
    loop {
        tokio::select! {
            biased;
            _ = shutdown.cancelled() => return,
            accept = listener.accept() => {
                let (mut stream, _peer) = match accept {
                    Ok(v) => {
                        backoff.reset();
                        v
                    }
                    Err(e) => {
                        if let Some(pause) = backoff.after(&e) {
                            warn!("Admin endpoint accept error: {}; retrying in {:?}", e, pause);
                            // Cut short by a shutdown, which the loop then sees.
                            let _ = tokio::time::timeout(pause, shutdown.cancelled()).await;
                        }
                        continue;
                    }
                };
                let is_ready = ready.load(Ordering::Acquire);
                tokio::spawn(async move {
                    // Best-effort: read the request line/headers so the peer
                    // doesn't see an RST, then reply. Bounded so a slow client
                    // can't pin the task.
                    let mut buf = [0u8; 1024];
                    let n = tokio::time::timeout(Duration::from_secs(2), stream.read(&mut buf))
                        .await
                        .ok()
                        .and_then(|r| r.ok())
                        .unwrap_or(0);
                    let resp: Cow<'static, [u8]> = match classify(&buf[..n]) {
                        Probe::Metrics => Cow::Owned(metrics_response(is_ready)),
                        // Liveness: the fact this handler ran IS the answer.
                        Probe::Livez => Cow::Borrowed(LIVE_200),
                        Probe::Other if is_ready => Cow::Borrowed(READY_200),
                        Probe::Other => Cow::Borrowed(NOT_READY_503),
                    };
                    let _ = stream.write_all(&resp).await;
                    let _ = stream.flush().await;
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_path_dispatch() {
        assert_eq!(
            classify(b"GET /metrics HTTP/1.1\r\nHost: x\r\n\r\n"),
            Probe::Metrics
        );
        assert_eq!(
            classify(b"GET /metrics?x=1 HTTP/1.1\r\n\r\n"),
            Probe::Metrics
        );
        // Everything else keeps readiness semantics.
        assert_eq!(classify(b"GET /readyz HTTP/1.1\r\n\r\n"), Probe::Other);
        assert_eq!(classify(b"GET / HTTP/1.1\r\n\r\n"), Probe::Other);
        assert_eq!(classify(b"GET /metricsx HTTP/1.1\r\n\r\n"), Probe::Other);
        assert_eq!(classify(b""), Probe::Other);
    }

    #[test]
    fn livez_path_dispatch() {
        assert_eq!(classify(b"GET /livez HTTP/1.1\r\n\r\n"), Probe::Livez);
        assert_eq!(
            classify(b"GET /livez?verbose HTTP/1.1\r\n\r\n"),
            Probe::Livez
        );
        // Liveness must not swallow readiness or metrics paths.
        assert_eq!(classify(b"GET /readyz HTTP/1.1\r\n\r\n"), Probe::Other);
        assert_eq!(classify(b"GET /livezz HTTP/1.1\r\n\r\n"), Probe::Other);
        assert_eq!(classify(b"GET /metrics HTTP/1.1\r\n\r\n"), Probe::Metrics);
    }
}
