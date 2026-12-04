//! PeerID-style diagnostics of this client, without reading another process or session files.
use librqbit::{ManagedTorrent, Session, TorrentStatsState};
use librqbit_tracker_comms::TrackerIdentity;
use std::fmt::Write;

#[derive(Default)]
pub struct Identity {
    pub info_hash: String,
    pub peer_text: String,
    pub peer_hex: String,
    pub peer_url: String,
    pub tracker: Option<TrackerIdentity>,
    pub listen_port: Option<u16>,
    pub tracker_hosts: Vec<String>,
}

impl Identity {
    pub fn from_bytes(info_hash: &[u8; 20], peer_id: &[u8; 20]) -> Self {
        let mut peer_text = String::new();
        for &byte in peer_id {
            match byte {
                b'\\' => peer_text.push_str("\\\\"),
                32..=126 => peer_text.push(byte as char),
                _ => {
                    let _ = write!(peer_text, "\\x{byte:02x}");
                }
            }
        }
        Self {
            info_hash: hex(info_hash),
            peer_text,
            peer_hex: hex(peer_id),
            peer_url: urlencoding::encode_binary(peer_id).into_owned(),
            ..Default::default()
        }
    }

    pub fn read(session: &Session, torrent: &ManagedTorrent, state: TorrentStatsState) -> Self {
        let shared = torrent.shared();
        let mut identity = Self::from_bytes(&shared.info_hash.0, &shared.peer_id.0);
        if matches!(state, TorrentStatsState::Live) {
            identity.tracker =
                librqbit_tracker_comms::tracker_identity(&shared.info_hash.0, &shared.peer_id.0);
        }
        identity.listen_port = session.listen_addr().map(|addr| addr.port());
        // Paths, query strings and credentials can contain private tracker passkeys.
        identity.tracker_hosts = shared.trackers.iter().filter_map(tracker_origin).collect();
        identity.tracker_hosts.sort();
        identity.tracker_hosts.dedup();
        identity
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn tracker_origin(url: &url::Url) -> Option<String> {
    if !matches!(url.scheme(), "http" | "https" | "udp") {
        return None;
    }
    let host = url.host()?;
    Some(match url.port() {
        Some(port) => format!("{}://{host}:{port}", url.scheme()),
        None => format!("{}://{host}", url.scheme()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binary_peer_id_round_trips_without_utf8_loss() {
        let peer = [
            0, 255, 128, 32, b'+', b'%', b'&', b'\\', b'/', b'-', 1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
        ];
        let info = Identity::from_bytes(&[0; 20], &peer);
        assert_eq!(info.peer_hex.len(), 40);
        assert_eq!(
            urlencoding::decode_binary(info.peer_url.as_bytes()).as_ref(),
            peer
        );
        assert!(info.peer_text.starts_with("\\x00\\xff\\x80 +%&\\\\/"));
        assert!(!info.peer_text.contains('\n'));
    }

    #[test]
    fn tracker_display_excludes_credentials_paths_queries_and_fragments() {
        let url = url::Url::parse("https://user:synthetic-password@tracker.example:8443/private-token/announce?passkey=synthetic#secret").unwrap();
        assert_eq!(
            tracker_origin(&url).as_deref(),
            Some("https://tracker.example:8443")
        );
    }
}
