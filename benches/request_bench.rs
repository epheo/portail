//! What one whole proxied request costs portail, in user-space instructions:
//! the micro benches miss what lies between the functions they call.
//!
//! The proxy is a process of its own, with one worker thread. The client and
//! the backends share this one's only thread, one request in flight, and both
//! processes one CPU, so that the reads and wakeups the proxy sees hardly vary
//! from run to run.
//!
//! Prints the bencher lines `scripts/bench-gate.sh` compares.
//!
//! Environment:
//!   - `PORTAIL_BIN`: the portail to measure, as `cargo build --release` makes
//!     it. The one `cargo bench` builds has the tests' tokio features, some
//!     500 instructions more a request.
//!   - `RB_ONLY`: comma-separated cases, all by default

#[path = "common/counter.rs"]
mod counter;

use std::ffi::OsStr;
use std::net::SocketAddr;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use bytes::Bytes;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, ServerName};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpSocket, TcpStream};

const RUNS: usize = 5;
const WARMUP: usize = 100;
/// Some thirty times what all cases take.
const STALLED: Duration = Duration::from_secs(180);
/// A body that spans many reads.
const BULK: usize = 256 * 1024;
const TLS_NAME: &str = "tls.test";
const GRPC_MESSAGE: &[u8] = b"\0\0\0\0\x05hello";

trait Io: AsyncRead + AsyncWrite + Unpin + Send {}
impl<T: AsyncRead + AsyncWrite + Unpin + Send> Io for T {}
type Conn = Box<dyn Io>;

fn main() {
    // `cargo bench` without a filter runs it too.
    let Some(portail) = std::env::var_os("PORTAIL_BIN") else {
        eprintln!("request_bench: skipped, no PORTAIL_BIN");
        return;
    };
    share_one_cpu();
    // rustls picks no provider on its own while the tree links two.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            let run = tokio::time::timeout(STALLED, run(&portail));
            run.await.expect("a request without an answer");
        });
}

/// Keeps this process, and the proxy it starts, on the CPU it is on. On two,
/// they race: new connections moved 6% from run to run, uploads 18%.
fn share_one_cpu() {
    // SAFETY: the set is initialised, and outlives the call.
    let kept = unsafe {
        let mut one: libc::cpu_set_t = std::mem::zeroed();
        libc::CPU_SET(libc::sched_getcpu() as usize, &mut one);
        libc::sched_setaffinity(0, std::mem::size_of_val(&one), &one)
    };
    assert_eq!(kept, 0, "{}", std::io::Error::last_os_error());
}

async fn run(portail: &OsStr) {
    let bench = Bench::start(portail).await;
    let get = |host: &str| request("GET", host, "/", 0);

    bench
        .http("request/get", 5000, &get("plain.test"), false)
        .await;
    bench
        .http("request/get_filters", 5000, &get("filter.test"), false)
        .await;
    bench
        .http("request/get_weighted", 5000, &get("weight.test"), false)
        .await;
    bench
        .http("request/get_tls_client", 5000, &get(TLS_NAME), true)
        .await;
    bench
        .http(
            "request/get_tls_backend",
            5000,
            &get("tlsbackend.test"),
            false,
        )
        .await;
    let post = request("POST", "plain.test", "/", 1024);
    bench.http("request/post_1k", 5000, &post, false).await;
    bench
        .connections("request/get_new_connection", 500, &get("plain.test"))
        .await;
    bench.h2("request/get_h2_client", 5000).await;
    bench.grpc("request/grpc_unary", 5000).await;
    bench.tcp("request/tcp_echo_128b", 5000).await;

    let upload = |host: &str| request("POST", host, "/", BULK);
    let download = |host: &str| request("GET", host, "/bulk", 0);
    bench
        .http(
            "request_bulk/upload_256k",
            500,
            &upload("plain.test"),
            false,
        )
        .await;
    bench
        .http(
            "request_bulk/upload_256k_tls_backend",
            500,
            &upload("tlsbackend.test"),
            false,
        )
        .await;
    bench
        .http(
            "request_bulk/download_256k",
            500,
            &download("plain.test"),
            false,
        )
        .await;
    bench
        .http(
            "request_bulk/download_256k_tls_client",
            500,
            &download(TLS_NAME),
            true,
        )
        .await;
}

struct Bench {
    proxy: Proxy,
    http: u16,
    https: u16,
    grpc: u16,
    tcp: u16,
    certificate: CertificateDer<'static>,
}

impl Bench {
    async fn start(portail: &OsStr) -> Self {
        let rcgen::CertifiedKey { cert, signing_key } =
            rcgen::generate_simple_self_signed(vec![TLS_NAME.to_owned()]).unwrap();
        let certs = tempfile::tempdir().unwrap();
        std::fs::write(certs.path().join("bench.crt"), cert.pem()).unwrap();
        std::fs::write(certs.path().join("bench.key"), signing_key.serialize_pem()).unwrap();
        let key = PrivateKeyDer::try_from(signing_key.serialize_der()).unwrap();
        let tls = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], key)
            .unwrap();
        let tls = tokio_rustls::TlsAcceptor::from(Arc::new(tls));

        let backend = |port: u16| json!({"name": "127.0.0.1", "port": port});
        let plain = backend(http_backend(None).await);
        let mut secure = backend(http_backend(Some(tls)).await);
        secure["app_protocol"] = json!("https");
        let (calls, echo) = (backend(grpc_backend().await), backend(echo_backend().await));
        let (mut first, mut second) = (plain.clone(), plain.clone());
        first["weight"] = json!(3);
        second["weight"] = json!(2);

        let [http, https, grpc, tcp] = free_ports();
        let route = |listener: &str, host: &str, rule: serde_json::Value| {
            json!({"parentRefs": [{"name": "bench", "sectionName": listener}],
                   "hostnames": [host], "rules": [rule]})
        };
        let filters = json!([
            {"type": "RequestHeaderModifier", "requestHeaderModifier": {
                "set": [{"name": "X-A", "value": "a"}], "add": [{"name": "X-B", "value": "b"}]}},
            {"type": "ResponseHeaderModifier", "responseHeaderModifier": {
                "set": [{"name": "X-C", "value": "c"}]}}
        ]);
        let config = json!({
            "gateway": {"name": "bench", "listeners": [
                {"name": "http", "protocol": "HTTP", "port": http},
                {"name": "https", "protocol": "HTTPS", "port": https, "tls": {
                    "mode": "Terminate", "certificateRefs": [{"name": "bench"}]}},
                {"name": "grpc", "protocol": "HTTP", "port": grpc},
                {"name": "tcp", "protocol": "TCP", "port": tcp},
            ]},
            "httpRoutes": [
                route("http", "plain.test", json!({"backendRefs": [plain]})),
                route("http", "filter.test", json!({"filters": filters, "backendRefs": [plain]})),
                route("http", "weight.test", json!({"backendRefs": [first, second]})),
                route("http", "tlsbackend.test", json!({"backendRefs": [secure]})),
                route("https", TLS_NAME, json!({"backendRefs": [plain]})),
            ],
            "grpcRoutes": [route("grpc", "grpc.test", json!({"backendRefs": [calls]}))],
            "tcpRoutes": [{"parentRefs": [{"name": "bench", "sectionName": "tcp"}],
                           "rules": [{"backendRefs": [echo]}]}],
            "observability": {"logging": {"level": "error", "format": "pretty", "output": "stderr"}},
        });
        Self {
            proxy: Proxy::spawn(portail, &config, certs, &[http, https, grpc, tcp]).await,
            http,
            https,
            grpc,
            tcp,
            certificate: cert.der().clone(),
        }
    }

    /// `each` keep-alive requests a run, on a connection of its own.
    async fn http(&self, name: &str, each: usize, request: &[u8], tls: bool) {
        if !selected(name) {
            return;
        }
        let mut buf = Vec::with_capacity(2 * BULK);
        let mut runs = Vec::with_capacity(RUNS);
        for _ in 0..RUNS {
            let mut conn = match tls {
                true => self.tls(b"http/1.1").await,
                false => Box::new(connect(self.http).await),
            };
            for _ in 0..WARMUP {
                exchange(&mut conn, request, &mut buf).await;
            }
            let count = self.proxy.count();
            for _ in 0..each {
                exchange(&mut conn, request, &mut buf).await;
            }
            runs.push(count.per(each));
        }
        report(name, runs);
    }

    /// `each` connections a run, of one request. Each leaves two sockets in
    /// TIME_WAIT for a minute: repeated runs of more fill conntrack, and
    /// connects then time out.
    async fn connections(&self, name: &str, each: usize, request: &[u8]) {
        if !selected(name) {
            return;
        }
        let mut buf = Vec::new();
        let mut runs = Vec::with_capacity(RUNS + 1);
        for _ in 0..=RUNS {
            let count = self.proxy.count();
            for _ in 0..each {
                exchange(&mut connect(self.http).await, request, &mut buf).await;
            }
            runs.push(count.per(each));
        }
        report(name, runs.split_off(1));
    }

    async fn h2(&self, name: &str, each: usize) {
        if !selected(name) {
            return;
        }
        let request = || {
            let uri = format!("https://{TLS_NAME}/");
            http::Request::get(uri).body(()).unwrap()
        };
        self.calls(name, each, self.tls(b"h2").await, request, None, b"ok")
            .await;
    }

    async fn grpc(&self, name: &str, each: usize) {
        if !selected(name) {
            return;
        }
        let request = || {
            http::Request::post("http://grpc.test/bench.Echo/Say")
                .header("content-type", "application/grpc")
                .header("te", "trailers")
                .body(())
                .unwrap()
        };
        let conn = Box::new(connect(self.grpc).await);
        self.calls(name, each, conn, request, Some(GRPC_MESSAGE), GRPC_MESSAGE)
            .await;
    }

    /// `each` h2 streams a run, one at a time on `conn`.
    async fn calls(
        &self,
        name: &str,
        each: usize,
        conn: Conn,
        request: impl Fn() -> http::Request<()>,
        body: Option<&'static [u8]>,
        answer: &[u8],
    ) {
        let (mut send, connection) = h2::client::handshake(conn).await.unwrap();
        tokio::spawn(connection);
        let mut runs = Vec::with_capacity(RUNS + 1);
        for run in 0..=RUNS {
            let each = if run == 0 { WARMUP } else { each };
            let count = self.proxy.count();
            for _ in 0..each {
                send = send.ready().await.unwrap();
                let (response, mut stream) = send.send_request(request(), body.is_none()).unwrap();
                if let Some(body) = body {
                    stream.send_data(Bytes::from_static(body), true).unwrap();
                }
                let response = response.await.unwrap();
                assert_eq!(response.status(), 200, "{name}");
                let (mut got, mut body) = (Vec::new(), response.into_body());
                while let Some(chunk) = body.data().await {
                    let chunk = chunk.unwrap();
                    got.extend_from_slice(&chunk);
                    body.flow_control().release_capacity(chunk.len()).unwrap();
                }
                assert_eq!(got, answer, "{name}");
                body.trailers().await.unwrap();
            }
            runs.push(count.per(each));
        }
        report(name, runs.split_off(1));
    }

    async fn tcp(&self, name: &str, each: usize) {
        if !selected(name) {
            return;
        }
        let mut conn = connect(self.tcp).await;
        let mut message = [0x5a; 128];
        let mut runs = Vec::with_capacity(RUNS + 1);
        for _ in 0..=RUNS {
            let count = self.proxy.count();
            for _ in 0..each {
                conn.write_all(&message).await.unwrap();
                conn.read_exact(&mut message).await.unwrap();
            }
            runs.push(count.per(each));
        }
        report(name, runs.split_off(1));
    }

    async fn tls(&self, alpn: &[u8]) -> Conn {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(self.certificate.clone()).unwrap();
        let mut config = rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth();
        config.alpn_protocols = vec![alpn.to_vec()];
        let name = ServerName::try_from(TLS_NAME).unwrap();
        let conn = connect(self.https).await;
        let client = tokio_rustls::TlsConnector::from(Arc::new(config));
        Box::new(client.connect(name, conn).await.unwrap())
    }
}

fn selected(name: &str) -> bool {
    std::env::var("RB_ONLY").map_or(true, |only| only.split(',').any(|case| case == name))
}

/// A bencher line: the lowest run, as whatever disturbs one adds to it, and
/// how far apart the runs were.
fn report(name: &str, mut runs: Vec<u64>) {
    runs.sort_unstable();
    let spread = runs[runs.len() - 1] - runs[0];
    println!(
        "test {name} ... bench: {} inst/iter (+/- {spread})",
        runs[0]
    );
}

struct Proxy {
    child: Child,
    _certs: tempfile::TempDir,
    _config: tempfile::NamedTempFile,
}

impl Proxy {
    async fn spawn(
        portail: &OsStr,
        config: &serde_json::Value,
        certs: tempfile::TempDir,
        ports: &[u16],
    ) -> Self {
        let file = tempfile::Builder::new().suffix(".json").tempfile().unwrap();
        std::fs::write(file.path(), config.to_string()).unwrap();
        let mut command = Command::new(portail);
        command
            .arg("--config")
            .arg(file.path())
            .arg("--cert-dir")
            .arg(certs.path())
            .arg("--http2")
            .env("PORTAIL_WORKER_THREADS", "1")
            .stdout(Stdio::null());
        // SAFETY: prctl is async-signal-safe.
        unsafe {
            command.pre_exec(|| {
                // A signal to the bench would leave it running.
                libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                Ok(())
            })
        };
        let mut proxy = Self {
            child: command
                .spawn()
                .unwrap_or_else(|e| panic!("{portail:?}: {e}")),
            _certs: certs,
            _config: file,
        };
        let deadline = Instant::now() + Duration::from_secs(10);
        for &port in ports {
            while TcpStream::connect(("127.0.0.1", port)).await.is_err() {
                let left = proxy.child.try_wait().unwrap();
                assert!(left.is_none(), "portail left before listening: {left:?}");
                assert!(Instant::now() < deadline, "port {port} is not listening");
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }
        proxy
    }

    /// Counts every thread of the proxy from now on.
    fn count(&self) -> Count {
        let tasks = std::fs::read_dir(format!("/proc/{}/task", self.child.id())).unwrap();
        Count(
            tasks
                .map(|task| task.unwrap().file_name().into_string().unwrap())
                .map(|tid| counter::Counter::open(tid.parse().unwrap()))
                .collect(),
        )
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Count(Vec<counter::Counter>);

impl Count {
    fn per(self, each: usize) -> u64 {
        let count: u64 = self.0.iter().map(|thread| thread.read()).sum();
        assert!(count > 0, "nothing counted: is PORTAIL_BIN a wrapper?");
        count / each as u64
    }
}

fn free_ports<const N: usize>() -> [u16; N] {
    let any: SocketAddr = ([127, 0, 0, 1], 0).into();
    let held = [(); N].map(|()| std::net::TcpListener::bind(any).unwrap());
    held.map(|listener| listener.local_addr().unwrap().port())
}

/// Its send buffer fixed: left to grow, it settles on one of two sizes, and
/// so do the reads of a bulk body.
fn socket() -> TcpSocket {
    let socket = TcpSocket::new_v4().unwrap();
    socket.set_send_buffer_size(64 * 1024).unwrap();
    socket
}

async fn connect(port: u16) -> TcpStream {
    let conn = socket().connect(([127, 0, 0, 1], port).into()).await;
    let conn = conn.unwrap();
    conn.set_nodelay(true).unwrap();
    conn
}

fn request(method: &str, host: &str, path: &str, body: usize) -> Vec<u8> {
    let length = match body {
        0 => String::new(),
        _ => format!("Content-Length: {body}\r\n"),
    };
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: bench/1.0\r\nAccept: */*\r\n{length}\r\n"
    )
    .into_bytes();
    request.resize(request.len() + body, b'x');
    request
}

async fn exchange(conn: &mut (impl Io + ?Sized), request: &[u8], buf: &mut Vec<u8>) {
    conn.write_all(request).await.unwrap();
    conn.flush().await.unwrap();
    let head = read_message(conn, buf).await.expect("an answer");
    assert!(
        buf.starts_with(b"HTTP/1.1 200 "),
        "{}",
        String::from_utf8_lossy(&buf[..head])
    );
}

/// Reads one head and its Content-Length body into `buf`; the head's length,
/// `None` once the peer has closed.
async fn read_message(conn: &mut (impl Io + ?Sized), buf: &mut Vec<u8>) -> Option<usize> {
    buf.clear();
    let mut whole = None;
    loop {
        if whole.is_none() {
            if let Some(end) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                let head = std::str::from_utf8(&buf[..end]).unwrap();
                let length = head.lines().find_map(|line| {
                    let (name, value) = line.split_once(':')?;
                    name.eq_ignore_ascii_case("content-length")
                        .then(|| value.trim().parse::<usize>().unwrap())
                });
                whole = Some((end + 4, end + 4 + length.unwrap_or(0)));
            }
        }
        if let Some((head, _)) = whole.filter(|&(_, whole)| buf.len() >= whole) {
            return Some(head);
        }
        if conn.read_buf(buf).await.ok()? == 0 {
            return None;
        }
    }
}

/// Serves each connection of a new listener with `serve`; its port.
async fn backend<F>(serve: impl Fn(TcpStream) -> F + Send + 'static) -> u16
where
    F: std::future::Future<Output = ()> + Send + 'static,
{
    let socket = socket();
    socket.bind(([127, 0, 0, 1], 0).into()).unwrap();
    let listener = socket.listen(1024).unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let (conn, _) = listener.accept().await.unwrap();
            conn.set_nodelay(true).unwrap();
            tokio::spawn(serve(conn));
        }
    });
    port
}

async fn http_backend(tls: Option<tokio_rustls::TlsAcceptor>) -> u16 {
    async fn serve(mut conn: Conn) {
        let small = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok".to_vec();
        let mut bulk = format!("HTTP/1.1 200 OK\r\nContent-Length: {BULK}\r\n\r\n").into_bytes();
        bulk.resize(bulk.len() + BULK, b'x');
        let mut buf = Vec::with_capacity(2 * BULK);
        while read_message(&mut conn, &mut buf).await.is_some() {
            let answer = match buf.starts_with(b"GET /bulk ") {
                true => &bulk,
                false => &small,
            };
            if conn.write_all(answer).await.is_err() || conn.flush().await.is_err() {
                return;
            }
        }
    }
    backend(move |conn| {
        let tls = tls.clone();
        async move {
            match tls {
                None => serve(Box::new(conn)).await,
                Some(tls) => {
                    if let Ok(conn) = tls.accept(conn).await {
                        serve(Box::new(conn)).await;
                    }
                }
            }
        }
    })
    .await
}

async fn echo_backend() -> u16 {
    backend(|mut conn| async move {
        let mut message = [0; 128];
        while conn.read_exact(&mut message).await.is_ok() {
            if conn.write_all(&message).await.is_err() {
                return;
            }
        }
    })
    .await
}

async fn grpc_backend() -> u16 {
    async fn answer(
        request: http::Request<h2::RecvStream>,
        mut respond: h2::server::SendResponse<Bytes>,
    ) -> Result<(), h2::Error> {
        let mut body = request.into_body();
        while let Some(chunk) = body.data().await {
            body.flow_control().release_capacity(chunk?.len())?;
        }
        let response = http::Response::builder()
            .header("content-type", "application/grpc")
            .body(())
            .unwrap();
        let mut send = respond.send_response(response, false)?;
        send.send_data(Bytes::from_static(GRPC_MESSAGE), false)?;
        let mut trailers = http::HeaderMap::new();
        trailers.insert("grpc-status", http::HeaderValue::from_static("0"));
        send.send_trailers(trailers)
    }
    backend(|conn| async move {
        let Ok(mut h2) = h2::server::handshake(conn).await else {
            return;
        };
        while let Some(Ok((request, respond))) = h2.accept().await {
            tokio::spawn(answer(request, respond));
        }
    })
    .await
}
