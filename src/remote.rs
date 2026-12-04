//! Authenticated local HTTPS control, sharing the desktop's playback state and commands.
mod credentials;
mod pairing;

use anyhow::{Context, Result, ensure};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{Request, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::{Deserialize, Serialize};
use std::{
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    sync::{
        Arc, Mutex, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use subtle::ConstantTimeEq;
use tokio::sync::{mpsc, oneshot};

pub const PORT: u16 = 42876;

#[derive(Clone, Default, Serialize)]
pub struct Snapshot {
    pub ready: bool,
    pub busy: bool,
    pub scanning: bool,
    pub message: String,
    pub error: bool,
    pub films: Vec<Film>,
    pub readers: Vec<Reader>,
    pub playing: Option<Playing>,
}

#[derive(Clone, Serialize)]
pub struct Film {
    pub torrent_id: usize,
    pub file_index: usize,
    /// File name only; `folder` holds its relative parent folder, possibly empty.
    pub title: String,
    pub folder: String,
    pub size: u64,
}

impl Film {
    pub fn new(torrent_id: usize, file_index: usize, path: &str, size: u64) -> Self {
        let path = Path::new(path);
        Self {
            torrent_id,
            file_index,
            title: path
                .file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned(),
            folder: path
                .parent()
                .map(|folder| folder.to_string_lossy().into_owned())
                .unwrap_or_default(),
            size,
        }
    }
}
#[derive(Clone, Serialize)]
pub struct Reader {
    pub id: String,
    pub name: String,
}
#[derive(Clone, Serialize)]
pub struct Playing {
    pub title: String,
    pub reader: String,
    /// `None` while the reader has not reported its state.
    pub paused: Option<bool>,
}

#[derive(Deserialize)]
pub struct Play {
    pub torrent_id: usize,
    pub file_index: usize,
    pub reader_id: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Control {
    Pause,
    Resume,
    Stop,
}
pub enum Command {
    Play(Play),
    Control(Control),
    Scan,
}
pub struct RemoteRequest {
    pub command: Command,
    pub active: Arc<AtomicBool>,
    pub reply: oneshot::Sender<Result<(), &'static str>>,
}

struct Shared {
    active: Arc<AtomicBool>,
    token: String,
    snapshot: Arc<RwLock<Snapshot>>,
    polled: Arc<Mutex<Option<Instant>>>,
    commands: mpsc::Sender<RemoteRequest>,
    pairing: String,
    local_ip: Ipv4Addr,
    netmask: u32,
}

pub struct RemoteServer {
    pub pairing: String,
    pub address: SocketAddr,
    snapshot: Arc<RwLock<Snapshot>>,
    polled: Arc<Mutex<Option<Instant>>>,
    active: Arc<AtomicBool>,
    handle: axum_server::Handle<SocketAddr>,
    task: tokio::task::JoinHandle<()>,
    discovery: Option<tokio::task::JoinHandle<()>>,
}

impl RemoteServer {
    pub async fn start(
        ip: Ipv4Addr,
        port: u16,
        state_dir: &Path,
        reset: bool,
        commands: mpsc::Sender<RemoteRequest>,
    ) -> Result<Self> {
        ensure!(
            ip.is_private() || ip.is_loopback(),
            "Choisissez une adresse du réseau local"
        );
        let _ = rustls::crypto::ring::default_provider().install_default();
        let credentials = credentials::load_or_create(state_dir, ip, reset)?;
        let tls = axum_server::tls_rustls::RustlsConfig::from_der(
            vec![credentials.cert.clone()],
            credentials.key,
        )
        .await?;
        let listener = std::net::TcpListener::bind((ip, port))
            .context("Impossible d’ouvrir la télécommande sur cette adresse ou ce port")?;
        listener.set_nonblocking(true)?;
        let address = listener.local_addr()?;
        let pairing = serde_json::json!({"version": 1, "url": format!("https://{address}"), "certificate": STANDARD.encode(&credentials.cert), "token": &credentials.token}).to_string();
        let snapshot = Arc::new(RwLock::new(Snapshot::default()));
        let polled = Arc::default();
        let active = Arc::new(AtomicBool::new(true));
        let descriptor = serde_json::json!({"version":1,"url":format!("https://{address}"),"certificate":STANDARD.encode(&credentials.cert),"name":"Torrent Box"}).to_string();
        let discovery = if ip.is_private() && port == PORT {
            Some(
                pairing::discover(ip, descriptor)
                    .await
                    .context("La découverte Android ne peut pas ouvrir le port UDP 42877")?,
            )
        } else {
            None
        };
        let state = Arc::new(Shared {
            active: active.clone(),
            token: credentials.token,
            snapshot: snapshot.clone(),
            polled: Arc::clone(&polled),
            commands,
            pairing: pairing.clone(),
            local_ip: ip,
            netmask: pairing::netmask(ip)?,
        });
        let app = Router::new()
            .route("/v1/state", get(state_handler))
            .route("/v1/play", post(play_handler))
            .route("/v1/control", post(control_handler))
            .route("/v1/scan", post(scan_handler))
            .route_layer(middleware::from_fn_with_state(state.clone(), authenticate))
            .route("/v1/pair/request", post(pairing::request))
            .layer(DefaultBodyLimit::max(4096))
            .with_state(state);
        let handle = axum_server::Handle::new();
        let server = axum_server::from_tcp_rustls(listener, tls)?.handle(handle.clone());
        let task = tokio::spawn(async move {
            let _ = server
                .serve(app.into_make_service_with_connect_info::<SocketAddr>())
                .await;
        });
        Ok(Self {
            pairing,
            address,
            snapshot,
            polled,
            active,
            handle,
            task,
            discovery,
        })
    }

    pub fn publish(&self, snapshot: Snapshot) {
        if let Ok(mut value) = self.snapshot.write() {
            *value = snapshot;
        }
    }

    pub fn is_running(&self) -> bool {
        !self.task.is_finished()
    }

    /// True while a paired phone is open on the video list.
    pub fn in_use(&self) -> bool {
        self.polled
            .lock()
            .is_ok_and(|at| at.is_some_and(|at| at.elapsed() < Duration::from_secs(30)))
    }
}

impl Drop for RemoteServer {
    fn drop(&mut self) {
        self.active.store(false, Ordering::SeqCst);
        self.handle.shutdown();
        self.task.abort();
        if let Some(task) = &self.discovery {
            task.abort();
        }
    }
}

async fn authenticate(
    State(state): State<Arc<Shared>>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let valid = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|token| bool::from(token.as_bytes().ct_eq(state.token.as_bytes())));
    let local = request
        .extensions()
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .is_some_and(|peer| pairing::local_peer(peer.0.ip(), state.local_ip, state.netmask));
    let mut response = if !local
        || !state.active.load(Ordering::SeqCst)
        || !valid
        || request.headers().contains_key(header::ORIGIN)
    {
        StatusCode::UNAUTHORIZED.into_response()
    } else {
        next.run(request).await
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "no-store".parse().expect("static header"),
    );
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        "nosniff".parse().expect("static header"),
    );
    response
}

async fn state_handler(State(state): State<Arc<Shared>>) -> Response {
    if let Ok(mut polled) = state.polled.lock() {
        *polled = Some(Instant::now());
    }
    match state.snapshot.read() {
        Ok(snapshot) => Json(snapshot.clone()).into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
async fn play_handler(State(state): State<Arc<Shared>>, Json(play): Json<Play>) -> Response {
    command(&state, Command::Play(play)).await
}
async fn control_handler(
    State(state): State<Arc<Shared>>,
    Json(control): Json<Control>,
) -> Response {
    command(&state, Command::Control(control)).await
}
async fn scan_handler(State(state): State<Arc<Shared>>) -> Response {
    command(&state, Command::Scan).await
}

async fn command(state: &Shared, command: Command) -> Response {
    let (reply, receive) = oneshot::channel();
    if state
        .commands
        .try_send(RemoteRequest {
            command,
            reply,
            active: state.active.clone(),
        })
        .is_err()
    {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    match tokio::time::timeout(Duration::from_secs(5), receive).await {
        Ok(Ok(Ok(()))) => StatusCode::ACCEPTED.into_response(),
        Ok(Ok(Err(message))) => (
            StatusCode::CONFLICT,
            Json(serde_json::json!({"message":message})),
        )
            .into_response(),
        _ => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}

pub fn local_addresses() -> Vec<Ipv4Addr> {
    let mut addresses: Vec<_> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|interface| match interface.ip() {
            std::net::IpAddr::V4(ip) if ip.is_private() => Some(ip),
            _ => None,
        })
        .collect();
    addresses.sort();
    addresses.dedup();
    addresses
}

pub fn preferred_address() -> Option<Ipv4Addr> {
    let addresses = local_addresses();
    let routed = std::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
        .ok()
        .and_then(|socket| {
            // UDP connect only asks the OS for a route; no datagram is sent.
            socket.connect((Ipv4Addr::new(1, 1, 1, 1), 80)).ok()?;
            match socket.local_addr().ok()?.ip() {
                std::net::IpAddr::V4(ip) if addresses.contains(&ip) => Some(ip),
                _ => None,
            }
        });
    routed.or_else(|| addresses.first().copied())
}

pub fn reader_id(reader: &crate::dlna::Renderer) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hash = DefaultHasher::new();
    reader.control_url.as_str().hash(&mut hash);
    format!("{:016x}", hash.finish())
}
