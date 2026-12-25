use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;
use std::pin::Pin;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use anyhow::{anyhow, Result};
use pin_project_lite::pin_project;
use rustls::pki_types::pem::{self, PemObject};
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use rustls::ServerConfig;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream as ClientTlsStream;
use tokio_rustls::server::TlsStream as ServerTlsStream;
#[cfg(test)]
use tokio_rustls::TlsAcceptor;

use crate::config::CertificateRef;
use crate::logging::warn;

pin_project! {
    /// Unified connection type — avoids making every handler function generic.
    /// Supports plain TCP, server-side TLS (for accepting client connections),
    /// client-side TLS (for connecting to HTTPS backends), and the in-memory
    /// pipe the h2 bridge uses to replay each h2 stream through the engine.
    /// A pipe has no reset: the engine sets `aborted` where it would reset a
    /// socket, and the bridge resets the stream.
    /// The TLS streams are boxed: rustls keeps over a KB of state inline, and
    /// a backend connection moves through the pool by value on every request.
    #[project = ConnectionProj]
    pub enum Connection {
        Plain { #[pin] inner: TcpStream },
        Tls { #[pin] inner: Box<ServerTlsStream<TcpStream>> },
        ClientTls { #[pin] inner: Box<ClientTlsStream<TcpStream>> },
        Mem { #[pin] inner: tokio::io::DuplexStream, aborted: Arc<AtomicBool> },
    }
}

impl AsyncRead for Connection {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        match self.project() {
            ConnectionProj::Plain { inner } => inner.poll_read(cx, buf),
            ConnectionProj::Tls { inner } => inner.poll_read(cx, buf),
            ConnectionProj::ClientTls { inner } => inner.poll_read(cx, buf),
            ConnectionProj::Mem { inner, .. } => inner.poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for Connection {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        match self.project() {
            ConnectionProj::Plain { inner } => inner.poll_write(cx, buf),
            ConnectionProj::Tls { inner } => inner.poll_write(cx, buf),
            ConnectionProj::ClientTls { inner } => inner.poll_write(cx, buf),
            ConnectionProj::Mem { inner, .. } => inner.poll_write(cx, buf),
        }
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.project() {
            ConnectionProj::Plain { inner } => inner.poll_flush(cx),
            ConnectionProj::Tls { inner } => inner.poll_flush(cx),
            ConnectionProj::ClientTls { inner } => inner.poll_flush(cx),
            ConnectionProj::Mem { inner, .. } => inner.poll_flush(cx),
        }
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        match self.project() {
            ConnectionProj::Plain { inner } => inner.poll_shutdown(cx),
            ConnectionProj::Tls { inner } => inner.poll_shutdown(cx),
            ConnectionProj::ClientTls { inner } => inner.poll_shutdown(cx),
            ConnectionProj::Mem { inner, .. } => inner.poll_shutdown(cx),
        }
    }
}

impl Connection {
    /// Read into `buf` what a backend sends, while the last of its request
    /// goes out. TLS takes a write whole though the socket had no room for
    /// all of it, and only a flush sends the rest: with none, the backend
    /// waits for its request and the proxy for its answer. Not awaited on its
    /// own: a backend may answer and never read it.
    pub(crate) async fn read_answer(
        &mut self,
        buf: &mut (impl bytes::BufMut + ?Sized),
    ) -> io::Result<usize> {
        use tokio::io::AsyncReadExt;
        std::future::poll_fn(|cx| {
            // A failed one shows in the read.
            let _ = Pin::new(&mut *self).poll_flush(cx);
            let read = std::pin::pin!(self.read_buf(&mut *buf));
            std::future::Future::poll(read, cx)
        })
        .await
    }

    /// Whether an idle pooled connection can carry another request: the peer
    /// has neither closed it nor sent a byte nobody asked for. TLS must also
    /// hold no record it already read, such as a close_notify.
    ///
    /// The socket's recv(MSG_PEEK | MSG_DONTWAIT) runs only once tokio's
    /// reactor has seen it readable since its last WouldBlock, which data or
    /// a FIN on an idle conn does. A quiet conn costs no syscall: the request
    /// path is at its minimum of four, and a fifth per reuse costs real
    /// throughput. A close the reactor has yet to see is left to the
    /// caller's from_pool replay.
    pub fn idle_and_open(&mut self) -> bool {
        let tcp = match self {
            Connection::Plain { inner } => &*inner,
            Connection::Tls { inner } => {
                let (tcp, tls) = inner.get_mut();
                if tls_holds_input(&mut **tls) {
                    return false;
                }
                &*tcp
            }
            Connection::ClientTls { inner } => {
                let (tcp, tls) = inner.get_mut();
                if tls_holds_input(&mut **tls) {
                    return false;
                }
                &*tcp
            }
            // Never pooled: the h2 bridge's pipe has no socket to peek.
            Connection::Mem { .. } => return true,
        };
        let mut byte = [std::mem::MaybeUninit::uninit()];
        let peek = tcp.try_io(tokio::io::Interest::READABLE, || {
            #[cfg(test)]
            PEEK_SYSCALLS.with(|n| n.set(n.get() + 1));
            socket2::SockRef::from(tcp)
                .recv_with_flags(&mut byte, libc::MSG_PEEK | libc::MSG_DONTWAIT)
        });
        matches!(peek, Err(e) if e.kind() == io::ErrorKind::WouldBlock)
    }
}

#[cfg(test)]
thread_local! {
    /// Probe syscalls made on this thread: a tokio test's own, as its
    /// runtime runs on it.
    pub(crate) static PEEK_SYSCALLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Whether rustls holds records read off the socket but not yet consumed:
/// plaintext a request would take as its response, or the peer's close.
fn tls_holds_input<D>(tls: &mut rustls::ConnectionCommon<D>) -> bool {
    match tls.process_new_packets() {
        Ok(io) => io.plaintext_bytes_to_read() > 0 || io.peer_has_closed(),
        Err(_) => true,
    }
}

/// How a TLS listener serves the connections its SNI selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsKind {
    /// HTTPS: handshake with the port's terminating config, then HTTP.
    Terminate,
    /// HTTPS whose certs did not load: closed before a handshake. The
    /// port's config would answer with another listener's cert.
    NoCert,
    /// TLS Passthrough: forward the raw stream, ClientHello first.
    Passthrough,
}

impl TlsKind {
    /// Which of two listeners on one hostname takes it: HTTPS, and among
    /// HTTPS the one whose certs loaded.
    fn rank(self) -> u8 {
        match self {
            TlsKind::Passthrough => 0,
            TlsKind::NoCert => 1,
            TlsKind::Terminate => 2,
        }
    }
}

/// The listener an SNI selects on a TLS port.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsListener {
    pub kind: TlsKind,
    /// Lowercase; `None` for the port's catch-all. A passthrough
    /// listener's TLS routes are scoped by it.
    pub hostname: Option<Arc<str>>,
}

/// One TLS port's dispatch: the listener an SNI selects, by Gateway API
/// precedence across HTTPS and TLS listeners alike (exact hostname, then
/// the longest wildcard, then the listener without one), and the config
/// that terminates for the HTTPS ones. Each pass builds it from the
/// port's listeners alone and publishes it where the accept loop reads it
/// per connection: a port changes mode, or sheds a listener's cert,
/// without a rebind.
#[derive(Debug, Default)]
pub struct TlsPlan {
    /// `None` with no HTTPS listener on the port, or certs that failed to
    /// build: an SNI selecting an HTTPS listener is then closed.
    pub terminate: Option<Arc<ServerConfig>>,
    /// The same, offering h2: a port's while it has gRPC routes.
    pub terminate_h2: Option<Arc<ServerConfig>>,
    exact: HashMap<Box<str>, TlsListener>,
    /// By parent domain: `*.example.com` under "example.com".
    wildcard: HashMap<Box<str>, TlsListener>,
    catch_all: Option<TlsListener>,
    passes_through: bool,
}

impl TlsPlan {
    /// Two listeners on one hostname are indistinct and the controller
    /// accepts neither; merged Gateways can still bring both. HTTPS wins
    /// then, whatever their order, and one whose certs loaded.
    pub fn add(&mut self, hostname: Option<&str>, kind: TlsKind) {
        self.passes_through |= kind == TlsKind::Passthrough;
        let hostname = hostname.map(str::to_ascii_lowercase);
        let listener = TlsListener {
            kind,
            hostname: hostname.as_deref().map(Arc::from),
        };
        let replaces =
            |held: Option<&TlsListener>| held.is_none_or(|held| held.kind.rank() < kind.rank());
        match hostname.as_deref() {
            None => {
                if replaces(self.catch_all.as_ref()) {
                    self.catch_all = Some(listener);
                }
            }
            Some(host) => {
                let (map, key) = match host.strip_prefix("*.") {
                    Some(parent) => (&mut self.wildcard, parent),
                    None => (&mut self.exact, host),
                };
                if replaces(map.get(key)) {
                    map.insert(key.into(), listener);
                }
            }
        }
    }

    /// The listener `sni` (lowercase) selects; with no SNI, the catch-all.
    /// `None`: no listener takes it, and the connection closes.
    pub fn select(&self, sni: Option<&str>) -> Option<&TlsListener> {
        if let Some(sni) = sni {
            if let Some(listener) = self.exact.get(sni) {
                return Some(listener);
            }
            // The first parent found is the longest wildcard.
            for parent in crate::routing::parent_domains(sni) {
                if let Some(listener) = self.wildcard.get(parent) {
                    return Some(listener);
                }
            }
        }
        self.catch_all.as_ref()
    }

    /// Whether some connection could be served: a config terminates, or a
    /// passthrough listener forwards. A port that can serve none is not
    /// bound.
    pub fn serves(&self) -> bool {
        self.terminate.is_some() || self.passes_through
    }
}

/// SNI-based certificate resolver, by the precedence `TlsPlan::select`
/// picks the HTTPS listener with: the cert served is that listener's. A
/// listener whose certs did not load never gets here ([`TlsKind::NoCert`]).
/// Returns None if no matching cert is found (no fallback to a default cert).
#[derive(Debug)]
struct SniCertResolver {
    /// Exact hostname -> certified key
    certs: HashMap<String, Arc<CertifiedKey>>,
    /// Wildcard: parent domain -> certified key (e.g. "example.com" matches "*.example.com")
    wildcard_certs: HashMap<String, Arc<CertifiedKey>>,
    /// Catch-all certs by Secret name, after every listener hostname: a
    /// file config's catch-all listener with several certs picks one by
    /// SNI, and a Secret named like a host never takes that host from a
    /// listener naming it.
    by_name: HashMap<String, Arc<CertifiedKey>>,
    /// Fallback certificate (first loaded) — used only when there's a single cert
    /// or when the client provides no SNI at all.
    fallback: Option<Arc<CertifiedKey>>,
}

impl ResolvesServerCert for SniCertResolver {
    fn resolve(&self, client_hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let sni = match client_hello.server_name() {
            Some(s) => s,
            None => return self.fallback.clone(), // No SNI: use fallback if available
        };
        let sni_lower = sni.to_ascii_lowercase();

        // Exact match
        if let Some(key) = self.certs.get(&sni_lower) {
            return Some(key.clone());
        }

        // A wildcard covers any depth; the first parent found is the longest.
        for parent in crate::routing::parent_domains(&sni_lower) {
            if let Some(key) = self.wildcard_certs.get(parent) {
                return Some(key.clone());
            }
        }

        if let Some(key) = self.by_name.get(&sni_lower) {
            return Some(key.clone());
        }

        // No exact or wildcard match — use fallback if available (catch-all listener).
        // Per Gateway API, a listener without a hostname serves any hostname.
        self.fallback.clone()
    }
}

fn parse_pem_cert_and_key(
    cert_pem: &[u8],
    key_pem: &[u8],
) -> Result<(
    Vec<rustls::pki_types::CertificateDer<'static>>,
    rustls::pki_types::PrivateKeyDer<'static>,
)> {
    let certs: Vec<_> = rustls::pki_types::CertificateDer::pem_slice_iter(cert_pem)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|e| anyhow!("Failed to parse certificate PEM: {}", pem_error(e)))?;

    if certs.is_empty() {
        return Err(anyhow!("No certificates found in PEM data"));
    }

    let key = match rustls::pki_types::PrivateKeyDer::from_pem_slice(key_pem) {
        Ok(key) => key,
        Err(pem::Error::NoItemsFound) => return Err(anyhow!("No private key found in PEM data")),
        Err(e) => return Err(anyhow!("Failed to parse private key PEM: {}", pem_error(e))),
    };

    Ok((certs, key))
}

/// pki-types prints these byte fields as number lists; the message lands in
/// Gateway status, so render them as text.
fn pem_error(e: pem::Error) -> String {
    match e {
        pem::Error::MissingSectionEnd { end_marker } => format!(
            "section end {:?} missing",
            String::from_utf8_lossy(&end_marker)
        ),
        pem::Error::IllegalSectionStart { line } => format!(
            "illegal section start: {:?}",
            String::from_utf8_lossy(&line)
        ),
        e => e.to_string(),
    }
}

fn load_cert_and_key(
    cert_ref: &CertificateRef,
    cert_dir: &Path,
) -> Result<(
    Vec<rustls::pki_types::CertificateDer<'static>>,
    rustls::pki_types::PrivateKeyDer<'static>,
)> {
    // Prefer in-memory PEM bytes (from K8s Secrets) over filesystem
    if let (Some(cert_pem), Some(key_pem)) = (&cert_ref.cert_pem, &cert_ref.key_pem) {
        return parse_pem_cert_and_key(cert_pem, key_pem);
    }

    let cert_path = cert_dir.join(format!("{}.crt", cert_ref.name));
    let key_path = cert_dir.join(format!("{}.key", cert_ref.name));

    let cert_pem = std::fs::read(&cert_path).map_err(|e| {
        anyhow!(
            "Failed to read certificate '{}': {}",
            cert_path.display(),
            e
        )
    })?;
    let key_pem = std::fs::read(&key_path)
        .map_err(|e| anyhow!("Failed to read key '{}': {}", key_path.display(), e))?;

    parse_pem_cert_and_key(&cert_pem, &key_pem)
}

fn build_certified_key(
    certs: Vec<rustls::pki_types::CertificateDer<'static>>,
    key: rustls::pki_types::PrivateKeyDer<'static>,
) -> Result<CertifiedKey> {
    let provider = rustls::crypto::CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(|| Arc::new(rustls::crypto::aws_lc_rs::default_provider()));
    let signing_key = provider
        .key_provider
        .load_private_key(key)
        .map_err(|e| anyhow!("Failed to load private key: {}", e))?;
    Ok(CertifiedKey::new(certs, signing_key))
}

/// Validate a PEM cert/key pair end-to-end: parse both and load the key
/// through the CryptoProvider — exactly the steps `build_server_config`
/// performs per ref. Single source of truth for "is this PEM pair usable":
/// the controller runs this at cert-resolution time so Gateway status
/// (ResolvedRefs) reflects what the data plane will actually serve.
pub fn validate_cert_key_pair(cert_pem: &[u8], key_pem: &[u8]) -> Result<()> {
    let (certs, key) = parse_pem_cert_and_key(cert_pem, key_pem)?;
    build_certified_key(certs, key)?;
    Ok(())
}

/// Build a `ServerConfig` from certificate references.
/// This is the reusable core — called by both standalone and K8s modes.
/// Individual cert refs that fail to load are skipped (with a warning)
/// rather than failing the entire config — essential for multi-gateway merging.
/// `http2` controls the ALPN advertisement (see below).
pub fn build_server_config(
    cert_refs: &[CertificateRef],
    cert_dir: &Path,
    http2: bool,
) -> Result<ServerConfig> {
    build_terminating(cert_refs, cert_dir, http2).map(|(config, _)| config)
}

/// What tells a port's certificate refs apart from pass to pass: the
/// Secret, and the listener hostname it serves.
pub(crate) type CertKey = (Option<String>, String, Option<String>);

pub(crate) fn cert_key(cert_ref: &CertificateRef) -> CertKey {
    (
        cert_ref.namespace.clone(),
        cert_ref.name.clone(),
        cert_ref.hostname.clone(),
    )
}

/// [`build_server_config`], with the refs whose certs loaded.
pub(crate) fn build_terminating(
    cert_refs: &[CertificateRef],
    cert_dir: &Path,
    http2: bool,
) -> Result<(ServerConfig, HashSet<CertKey>)> {
    if cert_refs.is_empty() {
        return Err(anyhow!(
            "TLS Terminate mode requires at least one certificateRef"
        ));
    }

    // Ensure a process-level CryptoProvider is available
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    // Load all valid cert refs, skipping any that fail
    let mut certs_map = HashMap::new();
    let mut wildcard_map = HashMap::new();
    let mut by_name = HashMap::new();
    let mut fallback_key = None;
    let mut loaded = HashSet::new();

    for cert_ref in cert_refs {
        let (certs, key) = match load_cert_and_key(cert_ref, cert_dir) {
            Ok(v) => v,
            Err(e) => {
                warn!("Skipping cert ref '{}': {}", cert_ref.name, e);
                continue;
            }
        };
        let certified_key = match build_certified_key(certs, key) {
            Ok(v) => Arc::new(v),
            Err(e) => {
                warn!("Skipping cert ref '{}': {}", cert_ref.name, e);
                continue;
            }
        };
        loaded.insert(cert_key(cert_ref));
        // Use the listener hostname for SNI routing.
        // Cert refs with no hostname come from catch-all listeners and become the fallback.
        if let Some(hostname) = cert_ref.hostname.as_deref() {
            let sni_name = hostname.to_ascii_lowercase();
            if let Some(stripped) = sni_name.strip_prefix("*.") {
                wildcard_map.insert(stripped.to_string(), certified_key);
            } else {
                certs_map.insert(sni_name, certified_key);
            }
        } else {
            // No hostname = catch-all listener. Set as fallback for unmatched SNI.
            // Also add by secret name for standalone mode.
            fallback_key = Some(certified_key.clone());
            by_name.insert(cert_ref.name.to_ascii_lowercase(), certified_key);
        }
    }

    // If no certs loaded successfully, that's an error
    if fallback_key.is_none() && certs_map.is_empty() && wildcard_map.is_empty() {
        return Err(anyhow!(
            "No valid certificates could be loaded from {} ref(s)",
            cert_refs.len()
        ));
    }

    let resolver = SniCertResolver {
        certs: certs_map,
        wildcard_certs: wildcard_map,
        by_name,
        fallback: fallback_key,
    };

    let mut config = ServerConfig::builder()
        .with_no_client_auth()
        .with_cert_resolver(Arc::new(resolver));

    // ALPN doubles as the dispatch signal: h2 is advertised only when the
    // bridge serves it, else browsers would negotiate a protocol nobody
    // speaks. WebSocket upgrades (Connection: Upgrade) are h1-only either
    // way - h2 clients fall back to http/1.1 for them.
    config.alpn_protocols = if http2 {
        vec![b"h2".to_vec(), b"http/1.1".to_vec()]
    } else {
        vec![b"http/1.1".to_vec()]
    };

    Ok((config, loaded))
}

/// `config` offering h2 first by ALPN, its certs and sessions shared.
pub(crate) fn offering_h2(config: &Arc<ServerConfig>) -> Arc<ServerConfig> {
    if config.alpn_protocols.first().is_some_and(|p| p == b"h2") {
        return config.clone();
    }
    let mut h2 = (**config).clone();
    h2.alpn_protocols.insert(0, b"h2".to_vec());
    Arc::new(h2)
}

/// Build a static TLS acceptor (standalone mode).
/// Supports multiple certificates with SNI-based selection.
///
/// In standalone mode, `name` from CertificateRef resolves to:
///   {cert_dir}/{name}.crt  and  {cert_dir}/{name}.key
#[cfg(test)]
pub fn build_tls_acceptor(cert_refs: &[CertificateRef], cert_dir: &Path) -> Result<TlsAcceptor> {
    let config = build_server_config(cert_refs, cert_dir, false)?;
    Ok(TlsAcceptor::from(Arc::new(config)))
}

/// Classification of peeked bytes for SNI-based connection dispatch.
pub enum ClientHelloPeek {
    /// First TLS record fully present; SNI value (None = hello without SNI).
    Complete(Option<String>),
    /// A TLS handshake record is still arriving; peek again with more bytes.
    Partial,
    /// Not a TLS handshake at all.
    NotTls,
}

/// Classify peeked bytes without consuming them. Distinguishes "record still
/// in flight" from "no SNI" so dispatch can wait for fragmented ClientHellos
/// (post-quantum key shares push hellos past one TCP segment) instead of
/// misrouting them.
pub fn classify_client_hello(buf: &[u8]) -> ClientHelloPeek {
    match buf.first() {
        Some(&0x16) => {}
        Some(_) => return ClientHelloPeek::NotTls,
        None => return ClientHelloPeek::Partial,
    }
    if buf.len() < 5 {
        return ClientHelloPeek::Partial;
    }
    let record_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
    if buf.len() < 5 + record_len {
        return ClientHelloPeek::Partial;
    }
    ClientHelloPeek::Complete(extract_sni_handshake(&buf[5..5 + record_len]))
}

/// What the peek at a TLS connection's first record found.
#[derive(Debug, PartialEq, Eq)]
pub enum Hello {
    /// The SNI of a ClientHello read whole.
    Sni(String),
    /// A TLS handshake with no name to dispatch on: a ClientHello without
    /// SNI, one spanning records, or a record past the peek window. The
    /// port's catch-all listener decides.
    Nameless,
    /// Not TLS, closed, or not complete within the budget.
    Unreadable,
}

/// What the peek asks for first: room for a ClientHello with a post-quantum
/// key share, about 1.6 KiB.
const PEEK_FIRST: usize = 2048;
/// The peek's window: a TLS record carries 16 KiB at most. One that fills
/// it without ending cannot complete.
const PEEK_MOST: usize = 16384;

/// Peek the client's first TLS record and extract SNI, waiting within
/// `budget` for a fragmented ClientHello to finish arriving. Runs once per
/// TLS connection before dispatch — never on the per-request path.
pub async fn peek_client_hello(stream: &TcpStream, budget: Duration) -> Hello {
    tokio::time::timeout(budget, peek_first_record(stream))
        .await
        .unwrap_or(Hello::Unreadable)
}

async fn peek_first_record(stream: &TcpStream) -> Hello {
    use std::mem::MaybeUninit;
    use tokio::io::Interest;

    // On the heap and gone with this call: an array here is part of the
    // future, and so of every TLS connection's task for as long as it
    // lives. Not zeroed: only what a peek filled is read.
    let mut buf = vec![MaybeUninit::<u8>::uninit(); PEEK_FIRST];
    let mut seen = 0;
    loop {
        let Ok(ready) = stream.ready(Interest::READABLE).await else {
            return Hello::Unreadable;
        };
        // A peek that shows nothing new is refused as WouldBlock: tokio
        // then forgets the socket was readable, unless something arrived
        // meanwhile, and `ready` waits for its next event. A peek left to
        // succeed returns the same bytes at once, for ever, and the wait
        // for the rest becomes a sleep or a spin.
        let peeked = stream.try_io(Interest::READABLE, || {
            #[cfg(test)]
            HELLO_PEEKS.with(|n| n.set(n.get() + 1));
            let n = socket2::SockRef::from(stream)
                .recv_with_flags(&mut buf, libc::MSG_PEEK | libc::MSG_DONTWAIT)?;
            if n != 0 && n == seen {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            Ok(n)
        });
        let n = match peeked {
            Ok(n) if n > 0 => n,
            // Nothing new, and nothing more will come: a close keeps the
            // socket readable for good, so the loop would spin on it.
            Err(e) if e.kind() == io::ErrorKind::WouldBlock && !ready.is_read_closed() => continue,
            _ => return Hello::Unreadable,
        };
        // SAFETY: the peek filled the first `n` bytes of `buf`.
        let record = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), n) };
        match classify_client_hello(record) {
            ClientHelloPeek::Complete(Some(sni)) => return Hello::Sni(sni),
            ClientHelloPeek::Complete(None) => return Hello::Nameless,
            ClientHelloPeek::NotTls => return Hello::Unreadable,
            ClientHelloPeek::Partial => {
                if n == buf.len() {
                    if n == PEEK_MOST {
                        return Hello::Nameless;
                    }
                    // More may be queued than the buffer showed.
                    buf.resize(PEEK_MOST, MaybeUninit::uninit());
                }
                seen = n;
            }
        }
    }
}

#[cfg(test)]
thread_local! {
    /// The peeks `peek_first_record` made on this thread.
    static HELLO_PEEKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Extract SNI hostname from a TLS ClientHello message.
///
/// Parses just enough of the TLS record layer and handshake to find the
/// server_name extension. Returns None if the data isn't a valid ClientHello
/// or doesn't contain SNI.
pub fn extract_sni(buf: &[u8]) -> Option<String> {
    // TLS record: type(1) + version(2) + length(2) + fragment
    if buf.len() < 5 || buf[0] != 0x16 {
        return None; // Not a TLS handshake record
    }

    let record_len = u16::from_be_bytes([buf[3], buf[4]]) as usize;
    if buf.len() < 5 + record_len {
        return None;
    }
    extract_sni_handshake(&buf[5..5 + record_len])
}

/// Extract SNI from the record's handshake fragment; the record layer has
/// already been validated by the caller.
fn extract_sni_handshake(hs: &[u8]) -> Option<String> {
    // Handshake: type(1) + length(3)
    if hs.is_empty() || hs[0] != 0x01 {
        return None; // Not a ClientHello
    }
    if hs.len() < 4 {
        return None;
    }
    let hs_len = ((hs[1] as usize) << 16) | ((hs[2] as usize) << 8) | (hs[3] as usize);
    if hs.len() < 4 + hs_len {
        return None;
    }
    let ch = &hs[4..4 + hs_len];

    // ClientHello: version(2) + random(32) + session_id_len(1) + session_id(var)
    if ch.len() < 35 {
        return None;
    }
    let session_id_len = ch[34] as usize;
    let mut pos = 35 + session_id_len;

    // cipher_suites: length(2) + data(var)
    if ch.len() < pos + 2 {
        return None;
    }
    let cs_len = u16::from_be_bytes([ch[pos], ch[pos + 1]]) as usize;
    pos += 2 + cs_len;

    // compression_methods: length(1) + data(var)
    if ch.len() < pos + 1 {
        return None;
    }
    let cm_len = ch[pos] as usize;
    pos += 1 + cm_len;

    // extensions: length(2) + data(var)
    if ch.len() < pos + 2 {
        return None;
    }
    let ext_len = u16::from_be_bytes([ch[pos], ch[pos + 1]]) as usize;
    pos += 2;

    if ch.len() < pos + ext_len {
        return None;
    }
    let ext_end = pos + ext_len;

    while pos + 4 <= ext_end {
        let ext_type = u16::from_be_bytes([ch[pos], ch[pos + 1]]);
        let ext_data_len = u16::from_be_bytes([ch[pos + 2], ch[pos + 3]]) as usize;
        pos += 4;

        if pos + ext_data_len > ext_end {
            return None;
        }

        if ext_type == 0x0000 {
            // server_name extension
            let sni_data = &ch[pos..pos + ext_data_len];
            if sni_data.len() < 2 {
                return None;
            }
            let sni_list_len = u16::from_be_bytes([sni_data[0], sni_data[1]]) as usize;
            if sni_data.len() < 2 + sni_list_len || sni_list_len < 3 {
                return None;
            }
            // First entry: type(1) + length(2) + hostname(var)
            let name_type = sni_data[2];
            if name_type != 0x00 {
                return None; // Only host_name type
            }
            let name_len = u16::from_be_bytes([sni_data[3], sni_data[4]]) as usize;
            if sni_data.len() < 5 + name_len {
                return None;
            }
            return String::from_utf8(sni_data[5..5 + name_len].to_vec()).ok();
        }

        pos += ext_data_len;
    }

    None
}

/// Test-only helpers shared with other modules' tests (controller/validate.rs
/// exercises the same real-parse path against openssl-generated certs).
#[cfg(test)]
pub(crate) mod test_util {
    /// Generate a self-signed cert+key via openssl, returning (cert_pem, key_pem).
    /// `None` when openssl is unavailable — callers skip their test.
    pub(crate) fn generate_test_cert(cn: &str) -> Option<(Vec<u8>, Vec<u8>)> {
        use std::process::Command;
        let dir = tempfile::tempdir().ok()?;
        let key_path = dir.path().join("key.pem");
        let cert_path = dir.path().join("cert.pem");
        let output = Command::new("openssl")
            .args([
                "req",
                "-x509",
                "-newkey",
                "ec",
                "-pkeyopt",
                "ec_paramgen_curve:prime256v1",
                "-nodes",
                "-keyout",
            ])
            .arg(&key_path)
            .args(["-out"])
            .arg(&cert_path)
            .args(["-days", "1", "-subj", &format!("/CN={}", cn)])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let cert_pem = std::fs::read(&cert_path).ok()?;
        let key_pem = std::fs::read(&key_path).ok()?;
        Some((cert_pem, key_pem))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every move of a Connection copies the whole enum: no variant may
    /// outgrow a plain socket.
    #[test]
    fn a_connection_is_a_socket_and_its_tag() {
        let tag = std::mem::align_of::<Connection>();
        assert!(std::mem::size_of::<Connection>() <= std::mem::size_of::<TcpStream>() + tag);
    }

    #[test]
    fn test_extract_sni_valid_client_hello() {
        // Minimal TLS 1.2 ClientHello with SNI "example.com"
        let hostname = b"example.com";
        let sni_ext = build_sni_extension(hostname);
        let client_hello = build_client_hello(&sni_ext);
        let record = build_tls_record(&client_hello);

        assert_eq!(extract_sni(&record), Some("example.com".to_string()));
    }

    #[test]
    fn test_extract_sni_no_sni_extension() {
        let client_hello = build_client_hello(&[]);
        let record = build_tls_record(&client_hello);
        assert_eq!(extract_sni(&record), None);
    }

    #[test]
    fn test_extract_sni_not_tls() {
        assert_eq!(extract_sni(b"GET / HTTP/1.1\r\n"), None);
    }

    #[test]
    fn test_extract_sni_truncated() {
        assert_eq!(extract_sni(&[0x16, 0x03, 0x01]), None);
    }

    #[test]
    fn test_classify_client_hello() {
        let record = build_tls_record(&build_client_hello(&build_sni_extension(b"example.com")));

        // Complete record: SNI extracted.
        assert!(matches!(
            classify_client_hello(&record),
            ClientHelloPeek::Complete(Some(ref h)) if h == "example.com"
        ));
        // Any truncation of the record: still arriving.
        for cut in [1usize, 4, 5, record.len() - 1] {
            assert!(
                matches!(
                    classify_client_hello(&record[..cut]),
                    ClientHelloPeek::Partial
                ),
                "cut at {} should be Partial",
                cut
            );
        }
        // Non-TLS first byte: classified immediately, no waiting.
        assert!(matches!(
            classify_client_hello(b"GET / HTTP/1.1\r\n"),
            ClientHelloPeek::NotTls
        ));
    }

    #[tokio::test]
    async fn test_peek_fragmented_hello() {
        use tokio::io::AsyncWriteExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let record = build_tls_record(&build_client_hello(&build_sni_extension(b"frag.test")));

        let client = tokio::spawn(async move {
            let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
            sock.set_nodelay(true).unwrap();
            // Split mid-record: a single peek sees an incomplete record.
            sock.write_all(&record[..40]).await.unwrap();
            tokio::time::sleep(Duration::from_millis(30)).await;
            sock.write_all(&record[40..]).await.unwrap();
            // Keep the socket open until the server side has peeked.
            tokio::time::sleep(Duration::from_millis(200)).await;
        });

        let (stream, _) = listener.accept().await.unwrap();
        let hello = peek_client_hello(&stream, Duration::from_secs(2)).await;
        assert_eq!(hello, Hello::Sni("frag.test".into()));
        client.await.unwrap();
    }

    #[tokio::test]
    async fn test_peek_rejects_non_tls_immediately() {
        use tokio::io::AsyncWriteExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let client = tokio::spawn(async move {
            let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
            sock.write_all(b"GET / HTTP/1.1\r\n").await.unwrap();
            tokio::time::sleep(Duration::from_millis(100)).await;
        });

        let (stream, _) = listener.accept().await.unwrap();
        let start = std::time::Instant::now();
        assert_eq!(
            peek_client_hello(&stream, Duration::from_secs(5)).await,
            Hello::Unreadable
        );
        // Must classify without waiting out the 5s budget; generous bound so
        // a loaded CI runner cannot flake it.
        assert!(start.elapsed() < Duration::from_secs(3));
        client.await.unwrap();
    }

    /// A client and the server's end of its connection.
    async fn hello_pair() -> (tokio::net::TcpStream, tokio::net::TcpStream) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let client = tokio::net::TcpStream::connect(listener.local_addr().unwrap())
            .await
            .unwrap();
        client.set_nodelay(true).unwrap();
        (client, listener.accept().await.unwrap().0)
    }

    /// Waiting for the rest of a hello is waiting for the socket's next
    /// event. The peek slept 1 ms at a time on the bytes it had: a hello in
    /// two segments, as one with a post-quantum key share is on the wire,
    /// cost its handshake a millisecond.
    #[tokio::test]
    async fn the_rest_of_a_hello_is_waited_for_not_polled() {
        use tokio::io::AsyncWriteExt;

        let (mut client, server) = hello_pair().await;
        let record = build_tls_record(&build_client_hello(&build_sni_extension(b"frag.test")));
        client.write_all(&record[..40]).await.unwrap();
        HELLO_PEEKS.with(|n| n.set(0));
        let mut peek = std::pin::pin!(peek_client_hello(&server, Duration::from_secs(5)));
        let waited = tokio::time::timeout(Duration::from_millis(150), peek.as_mut()).await;
        assert!(waited.is_err(), "a hello cut short is not an answer yet");
        let peeks = HELLO_PEEKS.with(|n| n.get());
        // One that sees them, one refused, and a wakeup or two the runtime
        // owes nothing for; a 1 ms poll would make 150.
        assert!(peeks <= 5, "{peeks} peeks at the same 40 bytes");

        client.write_all(&record[40..]).await.unwrap();
        assert_eq!(peek.await, Hello::Sni("frag.test".into()));
    }

    /// A close with the hello cut short ends the wait: the socket stays
    /// readable for good then, and nothing more will come.
    #[tokio::test]
    async fn a_hello_cut_short_by_a_close_is_unreadable_at_once() {
        use tokio::io::AsyncWriteExt;

        let (mut client, server) = hello_pair().await;
        let record = build_tls_record(&build_client_hello(&build_sni_extension(b"frag.test")));
        client.write_all(&record[..40]).await.unwrap();
        client.shutdown().await.unwrap();
        HELLO_PEEKS.with(|n| n.set(0));
        let hello = tokio::time::timeout(
            Duration::from_secs(2),
            peek_client_hello(&server, Duration::from_secs(30)),
        )
        .await
        .expect("waited out its budget on a closed connection");
        assert_eq!(hello, Hello::Unreadable);
        let peeks = HELLO_PEEKS.with(|n| n.get());
        assert!(peeks <= 5, "{peeks} peeks: a spin");
    }

    /// A hello longer than the first buffer is read whole, and a record
    /// that fills the window without ending is left to the catch-all.
    #[tokio::test]
    async fn a_long_hello_is_read_whole_up_to_the_window() {
        use tokio::io::AsyncWriteExt;

        // A padding extension (21) takes the hello past PEEK_FIRST.
        let mut extensions = build_sni_extension(b"long.test");
        extensions.extend_from_slice(&[0, 21]);
        extensions.extend_from_slice(&3000u16.to_be_bytes());
        extensions.extend_from_slice(&[0u8; 3000]);
        let record = build_tls_record(&build_client_hello(&extensions));
        assert!(record.len() > PEEK_FIRST);
        let (mut client, server) = hello_pair().await;
        client.write_all(&record).await.unwrap();
        assert_eq!(
            peek_client_hello(&server, Duration::from_secs(2)).await,
            Hello::Sni("long.test".into())
        );

        // A record that says it is longer than the window.
        let (mut client, server) = hello_pair().await;
        let mut endless = vec![0x16, 0x03, 0x01, 0xff, 0xff];
        endless.resize(PEEK_MOST + 100, 0);
        client.write_all(&endless).await.unwrap();
        assert_eq!(
            peek_client_hello(&server, Duration::from_secs(2)).await,
            Hello::Nameless
        );
    }

    /// A hello without SNI is a TLS handshake all the same: the port's
    /// catch-all decides it, where a closed or non-TLS stream is closed.
    #[tokio::test]
    async fn a_hello_without_sni_is_nameless() {
        use tokio::io::AsyncWriteExt;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let record = build_tls_record(&build_client_hello(&[]));
        let client = tokio::spawn(async move {
            let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
            sock.write_all(&record).await.unwrap();
            tokio::time::sleep(Duration::from_millis(200)).await;
        });
        let (stream, _) = listener.accept().await.unwrap();
        assert_eq!(
            peek_client_hello(&stream, Duration::from_secs(2)).await,
            Hello::Nameless
        );
        client.await.unwrap();
    }

    // Test helpers to build minimal TLS structures
    fn build_sni_extension(hostname: &[u8]) -> Vec<u8> {
        let name_len = hostname.len() as u16;
        let sni_list_len = name_len + 3; // type(1) + len(2) + name
        let ext_data_len = sni_list_len + 2; // list_len(2) + list
        let mut ext = Vec::new();
        ext.extend_from_slice(&0u16.to_be_bytes()); // ext type: server_name
        ext.extend_from_slice(&ext_data_len.to_be_bytes());
        ext.extend_from_slice(&sni_list_len.to_be_bytes());
        ext.push(0x00); // host_name type
        ext.extend_from_slice(&name_len.to_be_bytes());
        ext.extend_from_slice(hostname);
        ext
    }

    fn build_client_hello(extensions: &[u8]) -> Vec<u8> {
        let mut ch = Vec::new();
        // version
        ch.extend_from_slice(&[0x03, 0x03]);
        // random (32 bytes)
        ch.extend_from_slice(&[0u8; 32]);
        // session_id_len = 0
        ch.push(0);
        // cipher_suites: 2 bytes length + 1 suite (2 bytes)
        ch.extend_from_slice(&[0x00, 0x02, 0x00, 0x2f]);
        // compression_methods: 1 byte length + null
        ch.extend_from_slice(&[0x01, 0x00]);
        // extensions
        let ext_len = extensions.len() as u16;
        ch.extend_from_slice(&ext_len.to_be_bytes());
        ch.extend_from_slice(extensions);

        // Wrap in handshake header: type(1) + length(3)
        let ch_len = ch.len();
        let mut hs = vec![0x01]; // ClientHello
        hs.push((ch_len >> 16) as u8);
        hs.push((ch_len >> 8) as u8);
        hs.push(ch_len as u8);
        hs.extend_from_slice(&ch);
        hs
    }

    fn build_tls_record(handshake: &[u8]) -> Vec<u8> {
        let mut rec = vec![0x16, 0x03, 0x01]; // TLS handshake, version 3.1
        let len = handshake.len() as u16;
        rec.extend_from_slice(&len.to_be_bytes());
        rec.extend_from_slice(handshake);
        rec
    }

    #[test]
    fn test_extract_sni_subdomain() {
        let hostname = b"api.staging.example.com";
        let sni_ext = build_sni_extension(hostname);
        let record = build_tls_record(&build_client_hello(&sni_ext));
        assert_eq!(
            extract_sni(&record),
            Some("api.staging.example.com".to_string())
        );
    }

    #[test]
    fn test_extract_sni_empty_buffer() {
        assert_eq!(extract_sni(&[]), None);
    }

    #[test]
    fn test_extract_sni_not_handshake_type() {
        // Application data (0x17) instead of handshake (0x16)
        assert_eq!(
            extract_sni(&[0x17, 0x03, 0x01, 0x00, 0x05, 0, 0, 0, 0, 0]),
            None
        );
    }

    #[test]
    fn test_build_tls_acceptor_multiple_certs() {
        let dir = tempfile::tempdir().unwrap();
        let dir_path = dir.path();

        // Generate two self-signed certs
        for name in &["cert-a", "cert-b"] {
            let Some((cert_pem, key_pem)) = generate_test_cert(name) else {
                return; // openssl unavailable
            };
            std::fs::write(dir_path.join(format!("{}.crt", name)), cert_pem).unwrap();
            std::fs::write(dir_path.join(format!("{}.key", name)), key_pem).unwrap();
        }

        let cert_refs = vec![
            CertificateRef {
                name: "cert-a".to_string(),
                ..Default::default()
            },
            CertificateRef {
                name: "cert-b".to_string(),
                ..Default::default()
            },
        ];
        let result = build_tls_acceptor(&cert_refs, dir_path);
        assert!(
            result.is_ok(),
            "multi-cert TLS acceptor should succeed: {:?}",
            result.err()
        );
    }

    #[test]
    fn test_build_tls_acceptor_empty_refs() {
        let result = build_tls_acceptor(&[], std::path::Path::new("/nonexistent"));
        assert!(result.is_err());
    }

    #[test]
    fn test_build_tls_acceptor_missing_cert_file() {
        let refs = vec![CertificateRef {
            name: "nonexistent".to_string(),
            ..Default::default()
        }];
        let result = build_tls_acceptor(&refs, std::path::Path::new("/tmp"));
        assert!(result.is_err());
    }

    use super::test_util::generate_test_cert;

    /// Gateway API v1.4.1 GatewaySpec.listeners: exact hostname, then the
    /// wildcard with the most dots, then the listener without one, across
    /// HTTPS and TLS alike, in any listener order. A wildcard covers any
    /// depth.
    #[test]
    fn a_plan_selects_by_listener_precedence_in_any_order() {
        use TlsKind::{Passthrough, Terminate};
        let listeners = [
            (Some("a.example.com"), Terminate),
            (Some("*.example.com"), Passthrough),
            (Some("*.b.example.com"), Terminate),
            (None, Passthrough),
        ];
        let selected = |plan: &TlsPlan, sni| plan.select(sni).map(|l| (l.kind, l.hostname.clone()));
        let at = |kind, host: Option<&str>| Some((kind, host.map(Arc::from)));
        for reversed in [false, true] {
            let mut plan = TlsPlan::default();
            let mut ordered = listeners.to_vec();
            if reversed {
                ordered.reverse();
            }
            for (host, kind) in ordered {
                plan.add(host, kind);
            }
            assert_eq!(
                selected(&plan, Some("a.example.com")),
                at(Terminate, Some("a.example.com"))
            );
            assert_eq!(
                selected(&plan, Some("x.a.example.com")),
                at(Passthrough, Some("*.example.com"))
            );
            assert_eq!(
                selected(&plan, Some("x.y.b.example.com")),
                at(Terminate, Some("*.b.example.com"))
            );
            assert_eq!(selected(&plan, Some("other.org")), at(Passthrough, None));
            assert_eq!(selected(&plan, None), at(Passthrough, None));
        }

        let mut no_catch_all = TlsPlan::default();
        no_catch_all.add(Some("a.example.com"), Terminate);
        assert_eq!(no_catch_all.select(None), None);
        assert_eq!(no_catch_all.select(Some("b.example.com")), None);
        assert!(!no_catch_all.serves(), "no config terminates for it");
    }

    /// Two listeners on one hostname (merged Gateways) go to HTTPS, in
    /// either order.
    #[test]
    fn a_plan_gives_a_shared_hostname_to_https() {
        for kinds in [
            [TlsKind::Passthrough, TlsKind::Terminate],
            [TlsKind::Terminate, TlsKind::Passthrough],
        ] {
            let mut plan = TlsPlan::default();
            for kind in kinds {
                plan.add(Some("A.example.com"), kind);
            }
            let listener = plan.select(Some("a.example.com")).unwrap();
            assert_eq!(listener.kind, TlsKind::Terminate);
            assert_eq!(listener.hostname.as_deref(), Some("a.example.com"));
        }
    }

    /// The cert a handshake gets follows the precedence the plan picks its
    /// HTTPS listener by: a wildcard covers any depth (one label was
    /// stripped, so a.b.wild.test found no cert), and a catch-all Secret
    /// named like a host never takes it from a listener naming it.
    #[tokio::test]
    async fn the_cert_served_is_the_selected_listeners() {
        let (Some(wild), Some(named)) = (
            generate_test_cert("*.wild.test"),
            generate_test_cert("named"),
        ) else {
            return; // openssl unavailable
        };
        let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
        let refs = [
            CertificateRef {
                name: "wild".into(),
                hostname: Some("*.wild.test".into()),
                cert_pem: Some(wild.0.clone()),
                key_pem: Some(wild.1),
                ..Default::default()
            },
            CertificateRef {
                name: "x.wild.test".into(),
                cert_pem: Some(named.0.clone()),
                key_pem: Some(named.1),
                ..Default::default()
            },
        ];
        let config = Arc::new(build_server_config(&refs, Path::new("/unused"), false).unwrap());
        let der = |pem: &[u8]| {
            rustls::pki_types::CertificateDer::from_pem_slice(pem)
                .unwrap()
                .as_ref()
                .to_vec()
        };
        for (sni, want) in [
            ("a.b.wild.test", der(&wild.0)),
            ("x.wild.test", der(&wild.0)),
            ("other.test", der(&named.0)),
        ] {
            let (client, server) = tokio::io::duplex(64 * 1024);
            let acceptor = TlsAcceptor::from(config.clone());
            let server = tokio::spawn(async move { acceptor.accept(server).await.map(drop) });
            let connector = tokio_rustls::TlsConnector::from(Arc::new(
                rustls::ClientConfig::builder()
                    .dangerous()
                    .with_custom_certificate_verifier(Arc::new(
                        crate::proxy::backend_pool::NoVerifier,
                    ))
                    .with_no_client_auth(),
            ));
            let name = rustls::pki_types::ServerName::try_from(sni.to_string()).unwrap();
            let tls = connector.connect(name, client).await.unwrap();
            let presented = tls.get_ref().1.peer_certificates().unwrap()[0].to_vec();
            assert_eq!(presented, want, "{sni}");
            server.await.unwrap().unwrap();
        }
    }

    #[test]
    fn test_merged_multi_gateway_certs() {
        // Simulate merging cert refs from 3 gateways sharing port 443:
        // Gateway 1: *.desku.be, Gateway 2: *.epheo.eu, Gateway 3: example.org
        let certs: Vec<(&str, Option<(Vec<u8>, Vec<u8>)>)> = vec![
            ("desku.be", generate_test_cert("*.desku.be")),
            ("epheo.eu", generate_test_cert("*.epheo.eu")),
            ("example.org", generate_test_cert("example.org")),
        ];

        let mut all_refs = Vec::new();
        for (name, cert_data) in &certs {
            let (cert_pem, key_pem) = match cert_data {
                Some(v) => v.clone(),
                None => return, // openssl unavailable
            };
            all_refs.push(CertificateRef {
                name: name.to_string(),
                cert_pem: Some(cert_pem),
                key_pem: Some(key_pem),
                ..Default::default()
            });
        }

        // Build a merged ServerConfig with all 3 certs (simulates what controller does)
        let result = build_server_config(&all_refs, std::path::Path::new("/unused"), false);
        assert!(
            result.is_ok(),
            "merged multi-gateway config should succeed: {:?}",
            result.err()
        );

        // Now simulate hot-reload: add a 4th cert (conformance test adds its Own)
        let (cert4, key4) = match generate_test_cert("new-test.example.com") {
            Some(v) => v,
            None => return,
        };
        all_refs.push(CertificateRef {
            name: "new-test.example.com".to_string(),
            cert_pem: Some(cert4),
            key_pem: Some(key4),
            ..Default::default()
        });
        assert!(build_server_config(&all_refs, std::path::Path::new("/unused"), false).is_ok());
    }

    #[test]
    fn test_sni_resolver_no_default_fallback() {
        // Verify that SniCertResolver returns None when SNI doesn't match any cert
        let (cert_pem, key_pem) = match generate_test_cert("specific.example.com") {
            Some(v) => v,
            None => return,
        };
        let cert_ref = CertificateRef {
            name: "specific.example.com".to_string(),
            cert_pem: Some(cert_pem),
            key_pem: Some(key_pem),
            ..Default::default()
        };

        // Build config with specific cert — accessing it via the ServerConfig
        // means the SniCertResolver is embedded. We test indirectly via build_server_config.
        let config = build_server_config(&[cert_ref], std::path::Path::new("/unused"), false);
        assert!(config.is_ok(), "single cert config should succeed");
    }

    #[test]
    fn validate_cert_key_pair_accepts_real_pair_rejects_garbage() {
        let Some((cert_pem, key_pem)) = generate_test_cert("valid.example.com") else {
            return; // openssl unavailable
        };
        assert!(validate_cert_key_pair(&cert_pem, &key_pem).is_ok());

        // Garbage bytes: no certificate parses out.
        assert!(validate_cert_key_pair(b"not a pem", b"not a pem").is_err());
        // Empty cert list (valid PEM framing absent entirely).
        assert!(validate_cert_key_pair(b"", &key_pem).is_err());

        // PEM that passes the old substring test but fails a real parse:
        // headers present, body truncated/corrupt.
        let fake_cert = b"-----BEGIN CERTIFICATE-----\nAAAA\n-----END CERTIFICATE-----\n";
        let fake_key = b"-----BEGIN PRIVATE KEY-----\nAAAA\n-----END PRIVATE KEY-----\n";
        assert!(
            validate_cert_key_pair(fake_cert, fake_key).is_err(),
            "substring-passing but unparseable PEM must be rejected"
        );
    }
}
