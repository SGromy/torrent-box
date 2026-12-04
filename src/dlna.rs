use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, Response};
use roxmltree::{Document, Node};
use std::{
    collections::HashSet,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    time::Duration,
};
use tokio::{
    net::UdpSocket,
    time::{Instant, timeout},
};
use url::Url;

const AV_TRANSPORT: &str = "urn:schemas-upnp-org:service:AVTransport:";
const MAX_XML: usize = 256 * 1024;

#[derive(Clone, Debug)]
pub struct Renderer {
    pub name: String,
    pub ip: Ipv4Addr,
    pub local_ip: Ipv4Addr,
    pub control_url: Url,
    pub service_type: String,
}

pub struct Discovery {
    pub devices: Vec<Renderer>,
    pub warnings: Vec<String>,
}

fn client() -> Result<Client> {
    Ok(Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(3))
        .timeout(Duration::from_secs(8))
        .build()?)
}

fn child_text<'a>(node: Node<'a, 'a>, tag: &str) -> Option<&'a str> {
    node.children().find(|n| n.has_tag_name(tag))?.text()
}

/// SSDP input must never turn into an arbitrary HTTP request or a DNS lookup.
fn checked_url(url: Url, expected: Ipv4Addr) -> Result<Url> {
    ensure!(url.scheme() == "http", "Adresse UPnP non HTTP");
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "Identifiants UPnP interdits"
    );
    ensure!(
        url.host_str()
            .and_then(|host| host.parse::<Ipv4Addr>().ok())
            == Some(expected),
        "Adresse UPnP étrangère au lecteur"
    );
    ensure!(url.fragment().is_none(), "Fragment UPnP interdit");
    Ok(url)
}

fn location(packet: &str, sender: Ipv4Addr) -> Result<Url> {
    ensure!(
        packet
            .lines()
            .next()
            .is_some_and(|s| s.starts_with("HTTP/1.1 200")),
        "Réponse SSDP invalide"
    );
    let value = packet
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case("location"))
        .map(|(_, value)| value.trim())
        .context("Adresse du lecteur absente")?;
    checked_url(Url::parse(value)?, sender)
}

fn parse_renderer(
    xml: &str,
    description: &Url,
    ip: Ipv4Addr,
    local_ip: Ipv4Addr,
) -> Result<Option<Renderer>> {
    ensure!(xml.len() <= MAX_XML, "Description UPnP trop volumineuse");
    let doc = Document::parse(xml).context("Description UPnP illisible")?;
    let base = match doc
        .descendants()
        .find(|n| n.has_tag_name("URLBase"))
        .and_then(|n| n.text())
    {
        Some(text) if !text.trim().is_empty() => checked_url(Url::parse(text.trim())?, ip)?,
        _ => description.clone(),
    };
    for device in doc.descendants().filter(|n| n.has_tag_name("device")) {
        let Some(list) = device.children().find(|n| n.has_tag_name("serviceList")) else {
            continue;
        };
        for service in list.children().filter(|n| n.has_tag_name("service")) {
            let service_type = child_text(service, "serviceType").unwrap_or("").trim();
            if !matches!(
                service_type.strip_prefix(AV_TRANSPORT),
                Some("1" | "2" | "3")
            ) {
                continue;
            }
            let control =
                child_text(service, "controlURL").context("Adresse de commande absente")?;
            return Ok(Some(Renderer {
                name: child_text(device, "friendlyName")
                    .unwrap_or("Lecteur réseau")
                    .trim()
                    .chars()
                    .take(120)
                    .collect(),
                ip,
                local_ip,
                control_url: checked_url(base.join(control.trim())?, ip)?,
                service_type: service_type.into(),
            }));
        }
    }
    Ok(None)
}

async fn bounded_text(mut response: Response) -> Result<String> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        ensure!(
            bytes.len() + chunk.len() <= MAX_XML,
            "Réponse UPnP trop volumineuse"
        );
        bytes.extend_from_slice(&chunk);
    }
    String::from_utf8(bytes).context("Réponse UPnP non UTF-8")
}

async fn discover_interface(ip: Ipv4Addr, mask: Ipv4Addr) -> Result<Discovery> {
    let socket = socket2::Socket::new(
        socket2::Domain::IPV4,
        socket2::Type::DGRAM,
        Some(socket2::Protocol::UDP),
    )?;
    socket.bind(&SocketAddr::from((ip, 0)).into())?;
    socket.set_multicast_if_v4(&ip)?;
    socket.set_multicast_ttl_v4(2)?;
    socket.set_nonblocking(true)?;
    let socket = UdpSocket::from_std(socket.into())?;
    for target in [
        "urn:schemas-upnp-org:device:MediaRenderer:1",
        "urn:schemas-upnp-org:service:AVTransport:1",
    ] {
        let request = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 2\r\nST: {target}\r\n\r\n"
        );
        socket
            .send_to(request.as_bytes(), "239.255.255.250:1900")
            .await?;
    }
    let deadline = Instant::now() + Duration::from_secs(4);
    let mut buffer = [0; 8192];
    let mut descriptions = Vec::new();
    let mut seen = HashSet::new();
    while Instant::now() < deadline && descriptions.len() < 32 {
        let Ok(received) = timeout(
            deadline.saturating_duration_since(Instant::now()),
            socket.recv_from(&mut buffer),
        )
        .await
        else {
            break;
        };
        let (count, peer) = received?;
        let IpAddr::V4(peer) = peer.ip() else {
            continue;
        };
        if peer == ip || (u32::from(peer) & u32::from(mask)) != (u32::from(ip) & u32::from(mask)) {
            continue;
        }
        if let Ok(url) = location(&String::from_utf8_lossy(&buffer[..count]), peer)
            && seen.insert(url.to_string())
        {
            descriptions.push((url, peer));
        }
    }
    let client = client()?;
    let mut jobs = tokio::task::JoinSet::new();
    for (url, peer) in descriptions {
        let client = client.clone();
        jobs.spawn(async move {
            let response = client.get(url.clone()).send().await?.error_for_status()?;
            let xml = bounded_text(response).await?;
            parse_renderer(&xml, &url, peer, ip)
        });
    }
    let mut discovery = Discovery {
        devices: Vec::new(),
        warnings: Vec::new(),
    };
    while let Some(result) = jobs.join_next().await {
        match result {
            Ok(Ok(Some(renderer))) => discovery.devices.push(renderer),
            Ok(Ok(None)) => {}
            Ok(Err(_)) => discovery
                .warnings
                .push("Un appareil a envoyé une description inutilisable ou ne répond pas.".into()),
            Err(_) => discovery
                .warnings
                .push("Une recherche de lecteur a été interrompue.".into()),
        }
    }
    Ok(discovery)
}

pub async fn discover() -> Result<Discovery> {
    let mut jobs = tokio::task::JoinSet::new();
    for interface in if_addrs::get_if_addrs()? {
        if let if_addrs::IfAddr::V4(addr) = interface.addr
            && !addr.ip.is_loopback()
            && (addr.ip.is_private() || addr.ip.is_link_local())
        {
            jobs.spawn(discover_interface(addr.ip, addr.netmask));
        }
    }
    ensure!(
        !jobs.is_empty(),
        "Aucune connexion IPv4 au réseau local détectée"
    );
    let mut output = Discovery {
        devices: Vec::new(),
        warnings: Vec::new(),
    };
    while let Some(result) = jobs.join_next().await {
        match result {
            Ok(Ok(result)) => {
                output.devices.extend(result.devices);
                output.warnings.extend(result.warnings);
            }
            _ => output
                .warnings
                .push("La recherche a échoué sur une interface réseau.".into()),
        }
    }
    output
        .devices
        .sort_by(|a, b| a.control_url.as_str().cmp(b.control_url.as_str()));
    output
        .devices
        .dedup_by(|a, b| a.control_url == b.control_url);
    Ok(output)
}

pub fn xml_escape(value: &str) -> String {
    value
        .chars()
        .filter(|c| *c >= ' ' || matches!(c, '\n' | '\r' | '\t'))
        .fold(String::new(), |mut text, c| {
            match c {
                '&' => text.push_str("&amp;"),
                '<' => text.push_str("&lt;"),
                '>' => text.push_str("&gt;"),
                '"' => text.push_str("&quot;"),
                '\'' => text.push_str("&apos;"),
                _ => text.push(c),
            }
            text
        })
}

impl Renderer {
    /// Returns the validated SOAP response body.
    async fn action(&self, name: &str, fields: &str) -> Result<String> {
        checked_url(self.control_url.clone(), self.ip)?;
        ensure!(
            matches!(
                self.service_type.strip_prefix(AV_TRANSPORT),
                Some("1" | "2" | "3")
            ),
            "Service UPnP invalide"
        );
        let body = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{name} xmlns:u=\"{}\"><InstanceID>0</InstanceID>{fields}</u:{name}></s:Body></s:Envelope>",
            self.service_type
        );
        let response = client()?
            .post(self.control_url.clone())
            .header("Content-Type", "text/xml; charset=\"utf-8\"")
            .header("SOAPAction", format!("\"{}#{name}\"", self.service_type))
            .body(body)
            .send()
            .await
            .context("Le lecteur ne répond pas")?;
        let status = response.status();
        let text = bounded_text(response).await?;
        let doc = Document::parse(&text).context("Réponse de commande UPnP invalide")?;
        if let Some(fault) = doc.descendants().find(|n| n.has_tag_name("Fault")) {
            let code = fault
                .descendants()
                .find(|n| n.has_tag_name("errorCode"))
                .and_then(|n| n.text())
                .unwrap_or("inconnu");
            bail!("Commande {name} refusée par le lecteur (code UPnP {code})");
        }
        ensure!(
            status.is_success(),
            "Commande {name} refusée (HTTP {status})"
        );
        ensure!(
            doc.descendants()
                .any(|n| n.tag_name().name() == format!("{name}Response")),
            "Le lecteur n'a pas confirmé la commande {name}"
        );
        Ok(text)
    }

    /// AVTransport state, e.g. PLAYING, PAUSED_PLAYBACK, STOPPED or NO_MEDIA_PRESENT.
    pub async fn transport_state(&self) -> Result<String> {
        let text = self.action("GetTransportInfo", "").await?;
        let doc = Document::parse(&text)?;
        let state = doc
            .descendants()
            .find(|n| n.has_tag_name("CurrentTransportState"))
            .and_then(|n| n.text())
            .context("État de lecture absent")?;
        Ok(state.trim().to_owned())
    }

    pub async fn play(&self, url: &str, title: &str, mime: &str, size: u64) -> Result<()> {
        let class = if mime.starts_with("audio/") {
            "object.item.audioItem.musicTrack"
        } else {
            "object.item.videoItem"
        };
        let metadata = format!(
            "<DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\"><item id=\"0\" parentID=\"-1\" restricted=\"1\"><dc:title>{}</dc:title><upnp:class>{class}</upnp:class><res protocolInfo=\"http-get:*:{}:DLNA.ORG_OP=01;DLNA.ORG_CI=0\" size=\"{size}\">{}</res></item></DIDL-Lite>",
            xml_escape(title),
            xml_escape(mime),
            xml_escape(url)
        );
        let fields = format!(
            "<CurrentURI>{}</CurrentURI><CurrentURIMetaData>{}</CurrentURIMetaData>",
            xml_escape(url),
            xml_escape(&metadata)
        );
        self.action("SetAVTransportURI", &fields).await?;
        self.resume().await
    }
    pub async fn pause(&self) -> Result<()> {
        self.action("Pause", "").await.map(drop)
    }
    pub async fn resume(&self) -> Result<()> {
        self.action("Play", "<Speed>1</Speed>").await.map(drop)
    }
    pub async fn stop(&self) -> Result<()> {
        self.action("Stop", "").await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Router,
        extract::State,
        http::{HeaderMap, StatusCode},
        routing::post,
    };
    use std::sync::Arc;
    use tokio::sync::Mutex;

    type RecordedActions = Arc<Mutex<Vec<(String, String)>>>;

    async fn mock_action(
        State(recorded): State<RecordedActions>,
        headers: HeaderMap,
        body: String,
    ) -> (StatusCode, String) {
        let action = headers["soapaction"]
            .to_str()
            .unwrap()
            .split('#')
            .nth(1)
            .unwrap()
            .trim_end_matches('"')
            .to_owned();
        Document::parse(&body).expect("valid SOAP XML");
        recorded.lock().await.push((action.clone(), body));
        let fields = if action == "GetTransportInfo" {
            "<CurrentTransportState>PAUSED_PLAYBACK</CurrentTransportState>"
        } else {
            ""
        };
        (
            StatusCode::OK,
            format!(
                "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body><u:{action}Response xmlns:u=\"urn:schemas-upnp-org:service:AVTransport:1\">{fields}</u:{action}Response></s:Body></s:Envelope>"
            ),
        )
    }

    #[tokio::test]
    async fn soap_play_pause_resume_stop_and_metadata() {
        let recorded: RecordedActions = Arc::default();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let router = Router::new()
            .route("/control", post(mock_action))
            .with_state(recorded.clone());
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        let renderer = Renderer {
            name: "Test".into(),
            ip: Ipv4Addr::LOCALHOST,
            local_ip: Ipv4Addr::LOCALHOST,
            control_url: Url::parse(&format!("http://{address}/control")).unwrap(),
            service_type: format!("{AV_TRANSPORT}1"),
        };
        renderer
            .play(
                "http://127.0.0.1:1234/film?a=1&b=2",
                "Film <été> & amis",
                "video/mp4",
                100,
            )
            .await
            .unwrap();
        renderer.pause().await.unwrap();
        assert_eq!(renderer.transport_state().await.unwrap(), "PAUSED_PLAYBACK");
        renderer.resume().await.unwrap();
        renderer.stop().await.unwrap();
        let calls = recorded.lock().await;
        assert_eq!(
            calls.iter().map(|c| c.0.as_str()).collect::<Vec<_>>(),
            [
                "SetAVTransportURI",
                "Play",
                "Pause",
                "GetTransportInfo",
                "Play",
                "Stop"
            ]
        );
        let soap = Document::parse(&calls[0].1).unwrap();
        let metadata = soap
            .descendants()
            .find(|n| n.has_tag_name("CurrentURIMetaData"))
            .unwrap()
            .text()
            .unwrap();
        let didl = Document::parse(metadata).unwrap();
        assert_eq!(
            didl.descendants()
                .find(|n| n.tag_name().name() == "title")
                .unwrap()
                .text(),
            Some("Film <été> & amis")
        );
        assert_eq!(
            didl.descendants()
                .find(|n| n.tag_name().name() == "res")
                .unwrap()
                .text(),
            Some("http://127.0.0.1:1234/film?a=1&b=2")
        );
        task.abort();
    }

    #[tokio::test]
    async fn soap_fault_is_reported_even_with_http_success() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let router = Router::new().route("/control", post(|| async { "<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\"><s:Body><s:Fault><detail><UPnPError><errorCode>714</errorCode></UPnPError></detail></s:Fault></s:Body></s:Envelope>" }));
        let task = tokio::spawn(async move {
            axum::serve(listener, router).await.unwrap();
        });
        let renderer = Renderer {
            name: "Test".into(),
            ip: Ipv4Addr::LOCALHOST,
            local_ip: Ipv4Addr::LOCALHOST,
            control_url: Url::parse(&format!("http://{address}/control")).unwrap(),
            service_type: format!("{AV_TRANSPORT}1"),
        };
        let error = renderer.resume().await.unwrap_err().to_string();
        assert!(error.contains("714"));
        task.abort();
    }
    #[test]
    fn refuses_ssrf_and_foreign_control_addresses() {
        let ip = "192.168.1.2".parse().unwrap();
        for target in [
            "http://127.0.0.1/x",
            "http://example.com/x",
            "http://169.254.169.254/x",
            "http://192.168.1.3/x",
            "file:///secret",
            "http://user:password@192.168.1.2/x",
        ] {
            assert!(checked_url(Url::parse(target).unwrap(), ip).is_err());
        }
        let desc = Url::parse("http://192.168.1.2:1234/root/desc.xml").unwrap();
        let xml = "<root><device><friendlyName>Box &amp; TV</friendlyName><serviceList><service><serviceType>urn:schemas-upnp-org:service:AVTransport:1</serviceType><controlURL>../control</controlURL></service></serviceList></device></root>";
        let renderer = parse_renderer(xml, &desc, ip, "192.168.1.4".parse().unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(renderer.name, "Box & TV");
        assert_eq!(
            renderer.control_url.as_str(),
            "http://192.168.1.2:1234/control"
        );
        assert!(
            parse_renderer(
                &xml.replace("../control", "http://127.0.0.1/secret"),
                &desc,
                ip,
                ip
            )
            .is_err()
        );
    }
    #[test]
    fn escaping_and_ssdp_headers() {
        assert_eq!(xml_escape("<&\"'\u{0}"), "&lt;&amp;&quot;&apos;");
        let ip = "192.168.1.2".parse().unwrap();
        assert!(
            location(
                "HTTP/1.1 200 OK\r\nLOCATION: http://192.168.1.2:9000/desc.xml\r\n",
                ip
            )
            .is_ok()
        );
        assert!(
            location(
                "NOTIFY * HTTP/1.1\r\nLOCATION: http://192.168.1.2/x\r\n",
                ip
            )
            .is_err()
        );
    }
}
