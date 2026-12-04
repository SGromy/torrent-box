//! Isolated HTTPS fixture for the Android UI; never accesses torrents or real DLNA devices.
use torrent_box::remote::{Command, Control, Film, Playing, Reader, RemoteServer, Snapshot};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let lan = std::env::var("TORRENT_BOX_FIXTURE_LAN").is_ok_and(|value| value == "1");
    let folder = std::env::current_dir()?
        .join(".remote-fixture")
        .join(if lan { "lan" } else { "loopback" });
    let ip = if lan {
        torrent_box::remote::preferred_address()
            .ok_or_else(|| anyhow::anyhow!("No local interface"))?
    } else {
        std::net::Ipv4Addr::LOCALHOST
    };
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    let server = RemoteServer::start(ip, 42876, &folder, false, tx).await?;
    std::fs::write(folder.join("pairing.json"), &server.pairing)?;
    let mut state = Snapshot {
        ready: true,
        films: vec![
            Film::new(1, 0, "Big Buck Bunny — Démonstration", 926_000_000),
            Film::new(2, 0, "Sintel — Démonstration", 1_423_000_000),
        ],
        readers: vec![Reader {
            id: "fixture-tv".into(),
            name: "Box du salon (démo)".into(),
        }],
        ..Default::default()
    };
    server.publish(state.clone());
    while let Some(request) = rx.recv().await {
        if request.reply.is_closed() {
            continue;
        }
        let result = match request.command {
            Command::Play(play) => match state
                .films
                .iter()
                .find(|f| f.torrent_id == play.torrent_id && f.file_index == play.file_index)
            {
                // Like the desktop, a new video replaces the current one.
                Some(film) if play.reader_id == "fixture-tv" => {
                    state.playing = Some(Playing {
                        title: film.title.clone(),
                        reader: "Box du salon (démo)".into(),
                        paused: Some(false),
                    });
                    state.message = "Lecture de démonstration lancée".into();
                    Ok(())
                }
                _ => Err("Lecture indisponible"),
            },
            Command::Control(Control::Stop) => {
                state.playing = None;
                state.message = "Démonstration arrêtée".into();
                Ok(())
            }
            Command::Control(control @ (Control::Pause | Control::Resume)) => {
                let paused = matches!(control, Control::Pause);
                if let Some(playing) = &mut state.playing {
                    playing.paused = Some(paused);
                }
                state.message = if paused {
                    "Démonstration en pause"
                } else {
                    "Démonstration reprise"
                }
                .into();
                Ok(())
            }
            Command::Scan => Ok(()),
        };
        // Record only synthetic action state, never credentials.
        std::fs::write(folder.join("state.json"), serde_json::to_vec(&state)?)?;
        server.publish(state.clone());
        let _ = request.reply.send(result);
    }
    Ok(())
}
