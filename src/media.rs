use anyhow::{Context, Result, ensure};
use axum::{
    Router,
    body::Body,
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use futures_util::StreamExt;
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::{net::TcpListener, task::JoinHandle};
use tokio_util::sync::CancellationToken;
use tower::ServiceExt;
use tower_http::services::ServeFile;
use uuid::Uuid;

/// One explicitly selected file, one renderer, one ephemeral URL. No directory listing.
pub struct MediaServer {
    pub url: String,
    task: JoinHandle<()>,
    cancellation: CancellationToken,
}

impl Drop for MediaServer {
    fn drop(&mut self) {
        self.cancellation.cancel();
        self.task.abort();
    }
}

#[derive(Clone)]
struct SharedFile {
    path: PathBuf,
    root: PathBuf,
    renderer: IpAddr,
    cancellation: CancellationToken,
}

pub fn media_type(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "mp4" | "m4v" => Some("video/mp4"),
        "mkv" => Some("video/x-matroska"),
        "avi" => Some("video/x-msvideo"),
        "ts" | "m2ts" => Some("video/mp2t"),
        "mpg" | "mpeg" => Some("video/mpeg"),
        "mov" => Some("video/quicktime"),
        "webm" => Some("video/webm"),
        "mp3" => Some("audio/mpeg"),
        "flac" => Some("audio/flac"),
        "wav" => Some("audio/wav"),
        "m4a" => Some("audio/mp4"),
        _ => None,
    }
}

pub fn is_video(path: &Path) -> bool {
    media_type(path).is_some_and(|mime| mime.starts_with("video/"))
}

pub async fn checked_path(root: &Path, path: &Path) -> Result<PathBuf> {
    let root = tokio::fs::canonicalize(root)
        .await
        .context("Dossier de téléchargement introuvable")?;
    let path = tokio::fs::canonicalize(path)
        .await
        .context("Fichier introuvable")?;
    ensure!(
        path.starts_with(root),
        "Le fichier est situé hors du dossier autorisé"
    );
    ensure!(
        tokio::fs::metadata(&path).await?.is_file(),
        "Ce chemin n'est pas un fichier"
    );
    Ok(path)
}

impl MediaServer {
    pub async fn start(
        local: Ipv4Addr,
        renderer: IpAddr,
        root: &Path,
        path: &Path,
    ) -> Result<Self> {
        let path = checked_path(root, path).await?;
        ensure!(media_type(&path).is_some(), "Format multimédia non reconnu");
        let listener = TcpListener::bind((local, 0))
            .await
            .context("Impossible d'ouvrir le serveur de lecture")?;
        let address = listener.local_addr()?;
        let route = format!(
            "/media/{}/file.{}",
            Uuid::new_v4(),
            path.extension().and_then(|s| s.to_str()).unwrap_or("bin")
        );
        let cancellation = CancellationToken::new();
        let app = Router::new()
            .route(&route, get(serve))
            .with_state(Arc::new(SharedFile {
                root: tokio::fs::canonicalize(root).await?,
                path,
                renderer,
                cancellation: cancellation.clone(),
            }));
        let task = tokio::spawn(async move {
            // No control API is exposed. Dropping MediaServer revokes the URL.
            if let Err(error) = axum::serve(
                listener,
                app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .await
            {
                eprintln!("Arrêt du serveur de lecture : {error}");
            }
        });
        Ok(Self {
            url: format!("http://{address}{route}"),
            task,
            cancellation,
        })
    }
}

async fn serve(
    State(file): State<Arc<SharedFile>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
) -> Response {
    if peer.ip() != file.renderer || file.cancellation.is_cancelled() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(path) = checked_path(&file.root, &file.path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = media_type(&path).unwrap_or("application/octet-stream");
    let service = ServeFile::new_with_mime(path, &mime.parse().expect("static MIME type"));
    match service.oneshot(request).await {
        Ok(response) => {
            let mut response = response.map(|body| {
                let stream = Body::new(body)
                    .into_data_stream()
                    .take_until(file.cancellation.clone().cancelled_owned());
                Body::from_stream(stream)
            });
            let headers = response.headers_mut();
            headers.insert(
                "transferMode.dlna.org",
                "Streaming".parse().expect("static header"),
            );
            headers.insert(
                "contentFeatures.dlna.org",
                "DLNA.ORG_OP=01;DLNA.ORG_CI=0"
                    .parse()
                    .expect("static header"),
            );
            headers.insert("cache-control", "no-store".parse().expect("static header"));
            response
        }
        Err(error) => match error {},
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn streams_ranges_head_and_rejects_unknown_paths() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("video.mp4");
        tokio::fs::write(&path, b"0123456789").await.unwrap();
        let server = MediaServer::start(
            Ipv4Addr::LOCALHOST,
            IpAddr::V4(Ipv4Addr::LOCALHOST),
            temp.path(),
            &path,
        )
        .await
        .unwrap();
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        let response = client
            .get(&server.url)
            .header("Range", "bytes=2-5")
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 206);
        assert_eq!(response.headers()["content-range"], "bytes 2-5/10");
        assert_eq!(response.bytes().await.unwrap().as_ref(), b"2345");
        let head = client.head(&server.url).send().await.unwrap();
        assert_eq!(head.status(), 200);
        assert_eq!(head.headers()["content-length"], "10");
        assert_eq!(
            client
                .get(&server.url)
                .header("Range", "bytes=100-200")
                .send()
                .await
                .unwrap()
                .status(),
            416
        );
        let unknown = format!("{}/private", server.url);
        assert_eq!(client.get(unknown).send().await.unwrap().status(), 404);
        assert_eq!(client.post(&server.url).send().await.unwrap().status(), 405);
        let address = url::Url::parse(&server.url).unwrap();
        let socket = address.socket_addrs(|| None).unwrap()[0];
        let revoked_url = server.url.clone();
        drop(server);
        tokio::task::yield_now().await;
        assert!(tokio::net::TcpStream::connect(socket).await.is_err());
        // A pooled keep-alive connection must not bypass revocation either.
        if let Ok(response) = client.get(revoked_url).send().await {
            assert_eq!(response.status(), 403);
        }
    }
    #[tokio::test]
    async fn rejects_other_clients_and_paths_outside_root() {
        let temp = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let path = outside.path().join("private.mp4");
        tokio::fs::write(&path, b"private").await.unwrap();
        assert!(checked_path(temp.path(), &path).await.is_err());
        let path = temp.path().join("video.mp4");
        tokio::fs::write(&path, b"public").await.unwrap();
        let server = MediaServer::start(
            Ipv4Addr::LOCALHOST,
            "192.168.1.42".parse().unwrap(),
            temp.path(),
            &path,
        )
        .await
        .unwrap();
        let client = reqwest::Client::builder().no_proxy().build().unwrap();
        assert_eq!(client.get(&server.url).send().await.unwrap().status(), 403);
    }
}
