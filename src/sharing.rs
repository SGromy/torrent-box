//! Incoming peer connections: a fixed listening port, optionally opened on the router by UPnP.
use crate::App;
use std::path::Path;

/// Same port across restarts, so a manual redirection on the router keeps working.
pub fn saved_port(state: &Path) -> u16 {
    let path = state.join("listen-port");
    if let Some(port) = std::fs::read_to_string(&path)
        .ok()
        .and_then(|text| text.trim().parse::<u16>().ok())
        .filter(|port| *port >= 1024)
    {
        return port;
    }
    // Dynamic range, away from the 6881-6889 BitTorrent defaults that some ISPs throttle.
    let port = 49152 + (uuid::Uuid::new_v4().as_u128() % 16000) as u16;
    // Unsaved, the next start just picks another one: incoming connections still work.
    let _ = std::fs::write(&path, port.to_string());
    port
}

impl App {
    pub(crate) fn listen_port(&self) -> Option<u16> {
        self.session
            .as_ref()
            .and_then(|session| session.listen_addr())
            .map(|address| address.port())
    }

    pub(crate) fn set_upnp(&mut self, enabled: bool) {
        let path = self.paths.state.join("upnp");
        let saved = if enabled {
            std::fs::write(path, "on")
        } else {
            std::fs::remove_file(path).or_else(|error| match error.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(error),
            })
        };
        self.upnp_enabled = enabled;
        self.apply_upnp();
        self.error = saved.is_err();
        self.message = match (enabled, saved) {
            (_, Err(_)) => "Réglage appliqué, mais impossible de le mémoriser.",
            (true, Ok(())) => {
                "UPnP activé : la box est priée d’ouvrir le port d’écoute, demande renouvelée toutes les 30 secondes."
            }
            (false, Ok(())) => {
                "UPnP désactivé : l’ouverture du port sur la box expire d’ici une minute."
            }
        }
        .into();
    }

    /// Starts or stops the router mapping to match the setting, once the port is known.
    pub(crate) fn apply_upnp(&mut self) {
        if let Some(task) = self.upnp.take() {
            task.abort();
        }
        let (true, Some(port)) = (self.upnp_enabled, self.listen_port()) else {
            return;
        };
        self.upnp = Some(self.runtime.spawn(async move {
            // Renews a 60-second lease every 30 seconds; aborting lets the mapping expire.
            if let Ok(forwarder) = librqbit_upnp::UpnpPortForwarder::new(vec![port], None, None) {
                forwarder.run_forever().await;
            }
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_is_chosen_once_then_kept() {
        let state = tempfile::tempdir().unwrap();
        let port = saved_port(state.path());
        assert!((49152..65152).contains(&port));
        assert_eq!(
            saved_port(state.path()),
            port,
            "same port at the next start"
        );
        std::fs::write(state.path().join("listen-port"), "80").unwrap();
        assert_ne!(saved_port(state.path()), 80, "privileged ports are refused");
    }
}
