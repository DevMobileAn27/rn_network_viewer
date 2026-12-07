//! React Native SDK push transport. Socket I/O stays off the renderer thread.
use crate::capture::CaptureStore;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Receiver, SyncSender, TrySendError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use tungstenite::{
    Message,
    error::Error,
    handshake::server::{ErrorResponse, Request, Response},
    protocol::WebSocketConfig,
};

pub const DEFAULT_TOKEN: &str = "rnv_default_pairing_token_for_local_dev_001";
pub const DEFAULT_PORT: u16 = 38940;
const MAX_CLIENTS: usize = 8;
const MAX_MESSAGE: usize = 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct ServerConfig {
    pub bind_address: String,
    pub port: u16,
    pub token: String,
    pub lan_cidr: String,
    pub limit_capture: bool,
    pub redact_sensitive_data: bool,
    /// PEM certificate chain and unencrypted PKCS#8 private key, both optional.
    pub tls_certificate: String,
    pub tls_private_key: String,
}
impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_address: "127.0.0.1".into(),
            port: DEFAULT_PORT,
            token: DEFAULT_TOKEN.into(),
            lan_cidr: String::new(),
            limit_capture: true,
            redact_sensitive_data: true,
            tls_certificate: String::new(),
            tls_private_key: String::new(),
        }
    }
}
fn private(ip: Ipv4Addr) -> bool {
    ip.is_private()
}
fn subnet(cidr: &str) -> Option<(u32, u32)> {
    let (ip, prefix) = cidr.trim().split_once('/')?;
    let ip = ip.parse::<Ipv4Addr>().ok()?;
    let prefix = prefix
        .parse::<u32>()
        .ok()
        .filter(|p| (8..=32).contains(p))?;
    let mask = u32::MAX << (32 - prefix);
    let network = u32::from(ip) & mask;
    (private(ip) && private(Ipv4Addr::from(network)) && private(Ipv4Addr::from(network | !mask)))
        .then_some((network, mask))
}
impl ServerConfig {
    pub fn url(&self) -> String {
        format!(
            "{}://{}:{}/rnv/network",
            if self.tls_certificate.is_empty() {
                "ws"
            } else {
                "wss"
            },
            self.bind_address,
            self.port
        )
    }
    pub fn validate(&self) -> Result<SocketAddr, String> {
        if self.token.len() != 43
            || !self
                .token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(
                "Pairing token must contain 43 letters, digits, underscores or hyphens.".into(),
            );
        }
        let ip = self
            .bind_address
            .parse::<Ipv4Addr>()
            .map_err(|_| "Enter an IPv4 address assigned to this computer.")?;
        if !ip.is_loopback() {
            let (network, mask) = subnet(&self.lan_cidr)
                .ok_or("Enter an explicit private IPv4 subnet, e.g. 192.168.1.0/24.")?;
            if !private(ip) || u32::from(ip) & mask != network {
                return Err("LAN address must belong to the selected private subnet.".into());
            }
        }
        if self.tls_certificate.is_empty() != self.tls_private_key.is_empty() {
            return Err("TLS requires both a PEM certificate and a PKCS#8 private key.".into());
        }
        Ok(SocketAddr::new(IpAddr::V4(ip), self.port))
    }
    fn allows(&self, peer: IpAddr) -> bool {
        let IpAddr::V4(peer) = peer else { return false };
        if self
            .bind_address
            .parse::<Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback())
        {
            return peer.is_loopback();
        }
        subnet(&self.lan_cidr)
            .is_some_and(|(network, mask)| private(peer) && u32::from(peer) & mask == network)
    }
    pub fn with_url(&self, uri: &str) -> Result<Self, String> {
        let normalized = normalize_uri(uri)?;
        let url = url::Url::parse(&normalized).map_err(|_| "Invalid Viewer URL")?;
        let mut config = self.clone();
        config.bind_address = url.host_str().ok_or("Missing listener address")?.into();
        config.port = url.port_or_known_default().ok_or("Missing listener port")?;
        config.validate()?;
        if (url.scheme() == "wss") == config.tls_certificate.is_empty() {
            return Err("The URL scheme must match the configured TLS certificate and key.".into());
        }
        Ok(config)
    }
    pub fn setup_code(&self) -> String {
        format!(
            "if (__DEV__) {{\n  const {{bootRNNetworkDebugger}} = require('@quocandev27/rn_network_debugger');\n  bootRNNetworkDebugger({{\n    VIEWER_URL: {},\n    VIEWER_TOKEN: {},\n    REDACT_SENSITIVE_DATA: {},\n    LIMIT_CAPTURE: {},\n  }});\n}}",
            serde_json::to_string(&self.url()).unwrap(),
            serde_json::to_string(&self.token).unwrap(),
            self.redact_sensitive_data,
            self.limit_capture
        )
    }
}
pub fn normalize_uri(uri: &str) -> Result<String, String> {
    let url = url::Url::parse(uri).map_err(|_| "Invalid Viewer URL")?;
    if !matches!(url.scheme(), "ws" | "wss")
        || url
            .host_str()
            .and_then(|v| v.parse::<Ipv4Addr>().ok())
            .is_none()
        || url.port_or_known_default().is_none()
        || url.path() != "/rnv/network"
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Use ws://<local IPv4>:38940/rnv/network (or wss with TLS configured).".into());
    }
    Ok(url.to_string())
}

#[derive(Debug)]
enum Event {
    Envelope(usize, Value),
    Rejected,
    Disconnected(usize),
}
struct Worker {
    stop: Arc<AtomicBool>,
    sockets: Arc<Mutex<HashMap<usize, TcpStream>>>,
    clients: Arc<AtomicUsize>,
    receiver: Receiver<Event>,
    handle: JoinHandle<()>,
}
pub struct ViewerServer {
    store: CaptureStore,
    worker: Option<Worker>,
    sessions: HashMap<usize, String>,
    config: ServerConfig,
    error: Option<String>,
    pub invalid_messages: u64,
}
impl Default for ViewerServer {
    fn default() -> Self {
        Self::new()
    }
}
impl ViewerServer {
    pub fn new() -> Self {
        Self {
            store: CaptureStore::default(),
            worker: None,
            sessions: HashMap::new(),
            config: ServerConfig::default(),
            error: None,
            invalid_messages: 0,
        }
    }
    pub fn store(&self) -> &CaptureStore {
        &self.store
    }
    pub fn config(&self) -> &ServerConfig {
        &self.config
    }
    pub fn endpoint(&self) -> Option<String> {
        self.running().then(|| self.config.url())
    }
    pub fn running(&self) -> bool {
        self.worker.is_some()
    }
    pub fn searching(&self) -> bool {
        self.running()
    }
    pub fn busy(&self) -> bool {
        false
    }
    pub fn last_error(&self) -> Option<&String> {
        self.error.as_ref()
    }
    pub fn connections(&self) -> usize {
        self.worker
            .as_ref()
            .map_or(0, |w| w.clients.load(Ordering::Acquire))
    }
    pub fn is_online(&self, id: &str) -> bool {
        self.sessions.values().any(|s| s == id)
    }
    pub fn start(&mut self, config: ServerConfig) -> Result<(), String> {
        // Validate and bind before disturbing a running listener whenever possible.
        let result = self.start_inner(config);
        self.error = result.as_ref().err().cloned();
        result
    }
    fn start_inner(&mut self, mut config: ServerConfig) -> Result<(), String> {
        let address = config.validate()?;
        let tls = if !config.tls_certificate.is_empty() {
            let cert = std::fs::read(&config.tls_certificate)
                .map_err(|_| "Could not read TLS certificate.")?;
            let key = std::fs::read(&config.tls_private_key)
                .map_err(|_| "Could not read TLS private key.")?;
            let identity = native_tls::Identity::from_pkcs8(&cert, &key)
                .map_err(|_| "Invalid TLS certificate or PKCS#8 key.")?;
            Some(native_tls::TlsAcceptor::new(identity).map_err(|_| "Could not configure TLS.")?)
        } else {
            None
        };
        if self.running() && config == self.config {
            return Ok(());
        }
        // Rebinding the same address requires releasing the previous listener.
        if self.running()
            && config.bind_address == self.config.bind_address
            && config.port == self.config.port
        {
            self.stop();
        }
        let listener =
            TcpListener::bind(address).map_err(|e| format!("Cannot listen on {address}: {e}"))?;
        config.port = listener.local_addr().map_err(|e| e.to_string())?.port();
        listener.set_nonblocking(true).map_err(|e| e.to_string())?;
        self.stop();
        self.store.set_limit_capture(config.limit_capture);
        let stop = Arc::new(AtomicBool::new(false));
        let clients = Arc::new(AtomicUsize::new(0));
        let sockets = Arc::new(Mutex::new(HashMap::new()));
        let (sender, receiver) = mpsc::sync_channel(64);
        let flag = stop.clone();
        let count = clients.clone();
        let connections = sockets.clone();
        let settings = config.clone();
        let handle = thread::spawn(move || {
            let mut workers: Vec<JoinHandle<()>> = vec![];
            let mut next = 0;
            while !flag.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((mut socket, peer)) => {
                        if !settings.allows(peer.ip())
                            || count.load(Ordering::Acquire) >= MAX_CLIENTS
                        {
                            let _ = socket.set_write_timeout(Some(Duration::from_millis(100)));
                            let _ = socket.write_all(
                                b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n",
                            );
                            continue;
                        }
                        let id = next;
                        next += 1;
                        let Ok(clone) = socket.try_clone() else {
                            continue;
                        };
                        connections.lock().unwrap().insert(id, clone);
                        count.fetch_add(1, Ordering::AcqRel);
                        let tx = sender.clone();
                        let cancelled = flag.clone();
                        let active = count.clone();
                        let registry = connections.clone();
                        let cfg = settings.clone();
                        let tls = tls.clone();
                        workers.push(thread::spawn(move || {
                            // macOS inherits O_NONBLOCK from the listener. Complete both TLS
                            // and WebSocket handshakes on this bounded worker before polling.
                            if socket.set_nonblocking(false).is_err() {
                                registry.lock().unwrap().remove(&id);
                                active.fetch_sub(1, Ordering::AcqRel);
                                return;
                            }
                            let _ = socket.set_read_timeout(Some(Duration::from_millis(500)));
                            let _ = socket.set_write_timeout(Some(Duration::from_millis(500)));
                            let _ = socket.set_nodelay(true);
                            if let Some(tls) = tls {
                                if let Ok(stream) = tls.accept(socket) {
                                    serve(stream, id, &cfg, &tx, &cancelled);
                                }
                            } else {
                                serve(socket, id, &cfg, &tx, &cancelled);
                            }
                            registry.lock().unwrap().remove(&id);
                            active.fetch_sub(1, Ordering::AcqRel);
                            send(&tx, Event::Disconnected(id), &cancelled);
                        }));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10))
                    }
                    Err(_) => break,
                }
                let mut i = 0;
                while i < workers.len() {
                    if workers[i].is_finished() {
                        let _ = workers.swap_remove(i).join();
                    } else {
                        i += 1;
                    }
                }
            }
            for socket in connections.lock().unwrap().values() {
                let _ = socket.shutdown(Shutdown::Both);
            }
            for worker in workers {
                let _ = worker.join();
            }
        });
        self.config = config;
        self.worker = Some(Worker {
            stop,
            sockets,
            clients,
            receiver,
            handle,
        });
        Ok(())
    }
    pub fn tick(&mut self, _now: u64) {
        if let Some(worker) = &self.worker {
            // Frame budget: a flood cannot starve rendering or MCP.
            for _ in 0..128 {
                let Ok(event) = worker.receiver.try_recv() else {
                    break;
                };
                match event {
                    Event::Envelope(id, value) => match self.store.ingest(&value) {
                        Ok(session) => {
                            self.sessions.insert(id, session);
                        }
                        Err(_) => self.invalid_messages += 1,
                    },
                    Event::Rejected => self.invalid_messages += 1,
                    Event::Disconnected(id) => {
                        self.sessions.remove(&id);
                    }
                }
            }
        }
    }
    pub fn set_paused(&mut self, paused: bool) {
        self.tick(0);
        self.store.paused = paused;
    }
    pub fn clear(&mut self, _now: u64) {
        self.tick(0);
        self.store.clear();
    }
    pub fn stop(&mut self) {
        if let Some(worker) = self.worker.take() {
            worker.stop.store(true, Ordering::Release);
            for socket in worker.sockets.lock().unwrap().values() {
                let _ = socket.shutdown(Shutdown::Both);
            }
            let _ = worker.handle.join();
        }
        self.sessions.clear();
    }
}
impl Drop for ViewerServer {
    fn drop(&mut self) {
        self.stop();
    }
}
fn send(tx: &SyncSender<Event>, mut event: Event, stop: &AtomicBool) {
    while !stop.load(Ordering::Acquire) {
        match tx.try_send(event) {
            Ok(()) | Err(TrySendError::Disconnected(_)) => return,
            Err(TrySendError::Full(value)) => {
                event = value;
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
fn rejection(status: u16) -> ErrorResponse {
    tungstenite::http::Response::builder()
        .status(status)
        .body(Some("Connection rejected".into()))
        .unwrap()
}
// tungstenite fixes the callback error to an HTTP response by value.
#[allow(clippy::result_large_err)]
fn serve<S: Read + Write>(
    stream: S,
    id: usize,
    cfg: &ServerConfig,
    tx: &SyncSender<Event>,
    stop: &AtomicBool,
) {
    let callback = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        let host = request
            .headers()
            .get("host")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("");
        let expected = format!("{}:{}", cfg.bind_address, cfg.port);
        let loopback = cfg
            .bind_address
            .parse::<Ipv4Addr>()
            .is_ok_and(|ip| ip.is_loopback());
        let allowed = host == expected
            || (loopback
                && [
                    format!("localhost:{}", cfg.port),
                    format!("10.0.2.2:{}", cfg.port),
                ]
                .contains(&host.to_owned()));
        if !allowed || request.headers().contains_key("origin") {
            return Err(rejection(403));
        }
        let expected = format!("Bearer {}", cfg.token);
        let actual = request
            .headers()
            .get("authorization")
            .map(|h| h.as_bytes())
            .unwrap_or_default();
        let same = actual.len() == expected.len()
            && actual
                .iter()
                .zip(expected.bytes())
                .fold(0u8, |diff, (a, b)| diff | (a ^ b))
                == 0;
        if !same {
            return Err(rejection(401));
        }
        if request.uri().path() != "/rnv/network" {
            return Err(rejection(404));
        }
        Ok(response)
    };
    let options = WebSocketConfig::default()
        .max_message_size(cfg.limit_capture.then_some(MAX_MESSAGE))
        .max_frame_size(cfg.limit_capture.then_some(MAX_MESSAGE));
    let Ok(mut socket) = tungstenite::accept_hdr_with_config(stream, callback, Some(options))
    else {
        return;
    };
    let mut session: Option<String> = None;
    let mut rejected = 0;
    let mut window = Instant::now();
    let mut messages = 0;
    let mut bytes = 0;
    while !stop.load(Ordering::Acquire) {
        match socket.read() {
            Ok(Message::Text(text)) => {
                if window.elapsed() >= Duration::from_secs(1) {
                    window = Instant::now();
                    messages = 0;
                    bytes = 0;
                }
                messages += 1;
                bytes += text.len();
                if cfg.limit_capture
                    && (messages > 30 || bytes > 4 * MAX_MESSAGE || text.len() > MAX_MESSAGE)
                {
                    break;
                }
                let payload = serde_json::from_str::<Value>(text.as_str())
                    .ok()
                    .filter(|value| valid_envelope(value, cfg.limit_capture));
                if let Some(value) = payload {
                    let incoming = value["session"]["id"].as_str().unwrap();
                    if session.as_deref().is_some_and(|old| old != incoming) {
                        break;
                    }
                    session = Some(incoming.into());
                    send(tx, Event::Envelope(id, value), stop);
                } else {
                    rejected += 1;
                    send(tx, Event::Rejected, stop);
                    if rejected >= 3 {
                        break;
                    }
                }
            }
            Ok(Message::Ping(_)) => {
                if socket.flush().is_err() {
                    break;
                }
            }
            Ok(Message::Close(_)) => {
                let _ = socket.flush();
                break;
            }
            Ok(Message::Pong(_)) => {}
            Ok(_) => {
                rejected += 1;
                send(tx, Event::Rejected, stop);
                if rejected >= 3 {
                    break;
                }
            }
            Err(Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => break,
        }
    }
    let _ = socket.close(None);
}
fn valid_envelope(value: &Value, limited: bool) -> bool {
    let Some(id) = value["session"]["id"].as_str().filter(|id| !id.is_empty()) else {
        return false;
    };
    let Some(events) = value["events"].as_array() else {
        return false;
    };
    if value["sdk"]["schemaVersion"].as_f64() != Some(1.0) {
        return false;
    }
    if !limited {
        return true;
    }
    if id.len() > 128
        || events.len() > 100
        || value["session"].to_string().len() > 16384
        || value["sdk"].to_string().len() > 4096
    {
        return false;
    }
    let mut pending = vec![(value, 0)];
    let mut nodes = 0;
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        if nodes > 20000 || depth > 32 {
            return false;
        }
        match value {
            Value::Array(values) => pending.extend(values.iter().map(|v| (v, depth + 1))),
            Value::Object(values) => pending.extend(values.values().map(|v| (v, depth + 1))),
            _ => {}
        }
    }
    true
}
