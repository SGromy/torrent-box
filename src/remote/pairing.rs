//! Trusted-home-network onboarding, deliberately authorizing local devices automatically.
use super::Shared;
use axum::{
    Json,
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
    time::{Duration, Instant},
};

pub(super) fn netmask(ip: Ipv4Addr) -> anyhow::Result<u32> {
    Ok(if_addrs::get_if_addrs()?
        .into_iter()
        .find_map(|iface| match iface.addr {
            if_addrs::IfAddr::V4(addr) if addr.ip == ip => Some(u32::from(addr.netmask)),
            _ => None,
        })
        .unwrap_or(u32::MAX))
}
pub(super) fn local_peer(peer: IpAddr, local: Ipv4Addr, mask: u32) -> bool {
    matches!(peer, IpAddr::V4(ip) if ((ip.is_private() && local.is_private()) || (ip.is_loopback() && local.is_loopback())) && u32::from(ip) & mask == u32::from(local) & mask)
}
#[derive(Deserialize)]
pub(super) struct PairInput {
    id: String,
    name: String,
}
pub(super) async fn request(
    State(state): State<Arc<Shared>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(input): Json<PairInput>,
) -> Response {
    let mut response = if !state.active.load(std::sync::atomic::Ordering::SeqCst)
        || headers.contains_key(header::ORIGIN)
        || !local_peer(peer.ip(), state.local_ip, state.netmask)
    {
        StatusCode::FORBIDDEN.into_response()
    } else if input.id.len() != 64
        || !input.id.bytes().all(|c| c.is_ascii_hexdigit())
        || input.name.is_empty()
        || input.name.chars().count() > 60
        || input.name.chars().any(char::is_control)
    {
        StatusCode::BAD_REQUEST.into_response()
    } else {
        // The home network is the authorization boundary explicitly selected by the user.
        (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "application/json")],
            state.pairing.clone(),
        )
            .into_response()
    };
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        "no-store".parse().expect("static header"),
    );
    response
}
pub(super) async fn discover(
    ip: Ipv4Addr,
    descriptor: String,
) -> anyhow::Result<tokio::task::JoinHandle<()>> {
    let socket = tokio::net::UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 42877)).await?;
    let mask = netmask(ip)?;
    Ok(tokio::spawn(async move {
        let mut buffer = [0_u8; 128];
        let mut last = Instant::now() - Duration::from_secs(1);
        while let Ok((size, peer)) = socket.recv_from(&mut buffer).await {
            if !local_peer(peer.ip(), ip, mask) || last.elapsed() < Duration::from_millis(100) {
                continue;
            }
            let Ok(request) = std::str::from_utf8(&buffer[..size]) else {
                continue;
            };
            let Some(nonce) = request.strip_prefix("TORRENTBOX_DISCOVER_V1:") else {
                continue;
            };
            if nonce.len() != 32 || !nonce.bytes().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            // Tokens are delivered via HTTPS only, never in UDP advertisements.
            let response = serde_json::json!({"nonce":nonce,"server":serde_json::from_str::<serde_json::Value>(&descriptor).unwrap_or_default()}).to_string();
            let _ = socket.send_to(response.as_bytes(), peer).await;
            last = Instant::now();
        }
    }))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_selected_private_subnet_is_trusted() {
        let local = Ipv4Addr::new(192, 168, 1, 97);
        let mask = u32::from(Ipv4Addr::new(255, 255, 255, 0));
        assert!(local_peer("192.168.1.77".parse().unwrap(), local, mask));
        for peer in ["192.168.2.77", "10.0.0.1", "8.8.8.8", "127.0.0.1", "::1"] {
            assert!(!local_peer(peer.parse().unwrap(), local, mask));
        }
        assert!(!local_peer(
            "8.8.8.8".parse().unwrap(),
            Ipv4Addr::new(8, 8, 8, 8),
            u32::MAX
        ));
    }
}
