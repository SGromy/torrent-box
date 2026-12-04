#![cfg(windows)]

use base64::{Engine, engine::general_purpose::STANDARD};
use std::{net::Ipv4Addr, sync::atomic::Ordering, time::Duration};
use torrent_box::remote::{Command, RemoteServer, Snapshot};

fn connection(server: &RemoteServer) -> (reqwest::Client, String, String) {
    let pairing: serde_json::Value = serde_json::from_str(&server.pairing).unwrap();
    let cert = STANDARD
        .decode(pairing["certificate"].as_str().unwrap())
        .unwrap();
    let client = reqwest::Client::builder()
        .no_proxy()
        .tls_built_in_root_certs(false)
        .add_root_certificate(reqwest::Certificate::from_der(&cert).unwrap())
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    (
        client,
        pairing["url"].as_str().unwrap().into(),
        pairing["token"].as_str().unwrap().into(),
    )
}

#[tokio::test]
async fn https_requires_paired_certificate_token_and_no_browser_origin() {
    let folder = tempfile::tempdir().unwrap();
    let (tx, _rx) = tokio::sync::mpsc::channel(8);
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), false, tx)
        .await
        .unwrap();
    server.publish(Snapshot {
        ready: true,
        ..Default::default()
    });
    let (client, url, token) = connection(&server);
    assert!(
        reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()
            .unwrap()
            .get(format!("{url}/v1/state"))
            .send()
            .await
            .is_err()
    );
    for supplied in [None, Some("incorrect")] {
        let mut request = client.get(format!("{url}/v1/state"));
        if let Some(value) = supplied {
            request = request.bearer_auth(value);
        }
        let response = request.send().await.unwrap();
        assert_eq!(response.status(), 401);
        assert_eq!(response.headers()["cache-control"], "no-store");
    }
    let response = client
        .get(format!("{url}/v1/state"))
        .bearer_auth(&token)
        .header("Origin", "https://example.test")
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 401);
    let response = client
        .get(format!("{url}/v1/state"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    let state: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
    assert_eq!(state["ready"], true);
    assert!(state.get("token").is_none());
    let sealed = std::fs::read(folder.path().join("remote-credentials.dpapi")).unwrap();
    assert!(
        !sealed
            .windows(token.len())
            .any(|bytes| bytes == token.as_bytes())
    );
}

#[tokio::test]
async fn commands_wait_for_desktop_validation_and_limit_payloads() {
    let folder = tempfile::tempdir().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), false, tx)
        .await
        .unwrap();
    let (client, url, token) = connection(&server);
    let receiver = tokio::spawn(async move {
        let request = rx.recv().await.unwrap();
        assert!(
            matches!(request.command, Command::Play(ref p) if p.torrent_id == 1 && p.file_index == 2 && p.reader_id == "reader")
        );
        request.reply.send(Err("Vidéo indisponible")).unwrap();
        let request = rx.recv().await.unwrap();
        assert!(matches!(request.command, Command::Scan));
        request.reply.send(Ok(())).unwrap();
    });
    let response = client
        .post(format!("{url}/v1/play"))
        .bearer_auth(&token)
        .header("Content-Type", "application/json")
        .body(r#"{"torrent_id":1,"file_index":2,"reader_id":"reader"}"#)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 409);
    assert!(
        response
            .text()
            .await
            .unwrap()
            .contains("Vidéo indisponible")
    );
    assert_eq!(
        client
            .post(format!("{url}/v1/scan"))
            .bearer_auth(&token)
            .send()
            .await
            .unwrap()
            .status(),
        202
    );
    receiver.await.unwrap();
    assert_eq!(
        client
            .post(format!("{url}/v1/play"))
            .bearer_auth(&token)
            .header("Content-Type", "application/json")
            .body("x".repeat(4097))
            .send()
            .await
            .unwrap()
            .status(),
        413
    );
    assert_eq!(
        client
            .post(format!("{url}/v1/control"))
            .bearer_auth(&token)
            .header("Content-Type", "application/json")
            .body("\"delete\"")
            .send()
            .await
            .unwrap()
            .status(),
        422
    );
}

#[tokio::test]
async fn revoke_rejects_old_identity_and_marks_queued_commands_inactive() {
    let folder = tempfile::tempdir().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::channel(8);
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), false, tx.clone())
        .await
        .unwrap();
    let (client, url, token) = connection(&server);
    let request = client
        .post(format!("{url}/v1/scan"))
        .bearer_auth(&token)
        .build()
        .unwrap();
    let pending = tokio::spawn(async move { client.execute(request).await });
    let queued = tokio::time::timeout(Duration::from_secs(3), rx.recv())
        .await
        .unwrap()
        .unwrap();
    drop(server);
    assert!(!queued.active.load(Ordering::SeqCst));
    drop(queued);
    let _ = pending.await;
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), false, tx.clone())
        .await
        .unwrap();
    let (_, _, reused_token) = connection(&server);
    assert!(token == reused_token, "ordinary restart keeps pairing");
    drop(server);
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), true, tx)
        .await
        .unwrap();
    let (new_client, new_url, new_token) = connection(&server);
    assert!(token != new_token, "reset rotates pairing");
    assert_eq!(
        new_client
            .get(format!("{new_url}/v1/state"))
            .bearer_auth(token)
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
}

#[tokio::test]
async fn home_network_pairing_is_immediate_without_desktop_confirmation() {
    let folder = tempfile::tempdir().unwrap();
    let (tx, _rx) = tokio::sync::mpsc::channel(8);
    let server = RemoteServer::start(Ipv4Addr::LOCALHOST, 0, folder.path(), false, tx)
        .await
        .unwrap();
    let (client, url, token) = connection(&server);
    let body =
        serde_json::json!({"id":"a".repeat(64),"name":"Telephone de demonstration"}).to_string();
    let response = client
        .post(format!("{url}/v1/pair/request"))
        .header("Content-Type", "application/json")
        .body(body.clone())
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-store");
    let pairing: serde_json::Value = serde_json::from_str(&response.text().await.unwrap()).unwrap();
    assert!(pairing["token"].as_str() == Some(token.as_str()));
    assert_eq!(
        client
            .post(format!("{url}/v1/pair/request"))
            .header("Content-Type", "application/json")
            .header("Origin", "https://example.test")
            .body(body)
            .send()
            .await
            .unwrap()
            .status(),
        403
    );
    assert_eq!(
        client
            .post(format!("{url}/v1/pair/request"))
            .header("Content-Type", "application/json")
            .body(r#"{"id":"bad","name":"x"}"#)
            .send()
            .await
            .unwrap()
            .status(),
        400
    );
}
