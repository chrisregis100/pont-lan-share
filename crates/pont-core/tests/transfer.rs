//! Deux nœuds sur localhost : ajout par adresse, acceptation, flux, SHA-256.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pont_core::{hash_bytes, Node, NodeConfig, PontError};

fn config(root: &std::path::Path, alias: &str, confirm: bool) -> NodeConfig {
    let mut config = NodeConfig::new(root.join("data"), root.join("recus"));
    config.alias = alias.into();
    config.force_alias = Some(alias.into());
    config.ask_confirmation = confirm;
    config.visible = true;
    config.enable_multicast = false;
    config.https_port = 0;
    config
}

async fn wait_pending(node: &Node) -> pont_core::IncomingRequest {
    for _ in 0..100 {
        if let Some(request) = node.pending_requests().into_iter().next() {
            return request;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("aucune demande de réception");
}

#[tokio::test]
async fn two_nodes_accept_stream_and_match_sha256() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("video-demo.bin");
    let mut bytes = b"PONT".to_vec();
    bytes.extend(std::iter::repeat(0x5A_u8).take(200_000));
    std::fs::write(&source, &bytes).unwrap();
    let expected = hash_bytes(&bytes);

    let noted: Arc<Mutex<Vec<(PathBuf, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let mut receiver_config = config(&root.path().join("recv"), "Pixel de Régis", true);
    let noted_hook = noted.clone();
    receiver_config.on_file_saved = Some(Arc::new(move |path, mime| {
        noted_hook
            .lock()
            .unwrap()
            .push((path.to_path_buf(), mime.to_string()));
    }));
    let receiver = Node::start(receiver_config).await.unwrap();
    let sender = Node::start(config(&root.path().join("send"), "PC de Régis", true))
        .await
        .unwrap();

    let peer = sender
        .add_by_address("127.0.0.1".parse().unwrap(), receiver.https_port(), None)
        .await
        .unwrap();
    assert_eq!(peer.trust_code, receiver.trust_code());
    assert_eq!(peer.fingerprint, receiver.fingerprint());

    let sender_task = sender.clone();
    let fingerprint = peer.fingerprint.clone();
    let path = source.clone();
    let sending = tokio::spawn(async move { sender_task.send_paths(&fingerprint, vec![path]).await });

    let request = wait_pending(&receiver).await;
    assert_eq!(request.alias, "PC de Régis");
    assert_eq!(request.files.len(), 1);
    assert_eq!(request.files[0].sha256.as_deref(), Some(expected.as_str()));
    receiver.decide(&request.id, true).unwrap();

    let snapshot = sending.await.unwrap().unwrap();
    assert_eq!(snapshot.status, "done");
    assert_eq!(snapshot.bytes_done, bytes.len() as u64);

    let saved = root.path().join("recv").join("recus").join("video-demo.bin");
    let on_disk = std::fs::read(&saved).unwrap();
    assert_eq!(hash_bytes(&on_disk), expected);
    assert_eq!(on_disk, bytes);

    let history = receiver.history().unwrap();
    assert!(history.iter().any(|entry| {
        entry.file_name == "video-demo.bin" && entry.status == "done" && entry.direction == "in"
    }));
    let notes = noted.lock().unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].0, saved);
    assert!(!notes[0].1.is_empty());
    drop(notes);
    receiver.shutdown();
    sender.shutdown();
}

#[tokio::test]
async fn refused_transfer_does_not_write_the_file() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("notes.txt");
    std::fs::write(&source, b"secret").unwrap();
    let receiver = Node::start(config(&root.path().join("recv"), "Pixel de Régis", true))
        .await
        .unwrap();
    let sender = Node::start(config(&root.path().join("send"), "PC de Régis", true))
        .await
        .unwrap();
    let peer = sender
        .add_by_address("127.0.0.1".parse().unwrap(), receiver.https_port(), None)
        .await
        .unwrap();
    let sender_task = sender.clone();
    let fingerprint = peer.fingerprint.clone();
    let sending = tokio::spawn(async move {
        sender_task
            .send_paths(&fingerprint, vec![source])
            .await
    });
    let request = wait_pending(&receiver).await;
    receiver.decide(&request.id, false).unwrap();
    let error = sending.await.unwrap().unwrap_err();
    assert!(matches!(error, PontError::Rejected));
    assert!(!root
        .path()
        .join("recv/recus/notes.txt")
        .exists());
    receiver.shutdown();
    sender.shutdown();
}

#[tokio::test]
async fn bad_sha256_is_rejected_with_422() {
    let root = tempfile::tempdir().unwrap();
    let receiver = Node::start(config(&root.path().join("recv"), "Pixel de Régis", true))
        .await
        .unwrap();
    let body = b"contenu reel".to_vec();
    let client = pont_core::pinned_client(&receiver.fingerprint()).unwrap();
    let url = format!(
        "https://127.0.0.1:{}/api/localsend/v2/prepare-upload",
        receiver.https_port()
    );
    let payload = serde_json::json!({
        "info": {
            "alias": "PC de Régis",
            "version": "2.0",
            "deviceModel": "Linux",
            "deviceType": "desktop",
            "fingerprint": "ab".repeat(32),
            "port": 9,
            "protocol": "https",
            "download": false
        },
        "files": {
            "f1": {
                "id": "f1",
                "fileName": "note.txt",
                "size": body.len(),
                "fileType": "text/plain",
                "sha256": "deadbeef".repeat(8)
            }
        }
    });
    let sending = client.post(url).json(&payload).send();
    let sending = tokio::spawn(sending);
    let request = wait_pending(&receiver).await;
    receiver.decide(&request.id, true).unwrap();
    let response = sending.await.unwrap().unwrap();
    assert!(response.status().is_success(), "{}", response.status());
    let prepared: serde_json::Value = response.json().await.unwrap();
    let session_id = prepared["sessionId"].as_str().unwrap();
    let token = prepared["files"]["f1"].as_str().unwrap();
    let upload = format!(
        "https://127.0.0.1:{}/api/localsend/v2/upload?sessionId={session_id}&fileId=f1&token={token}",
        receiver.https_port()
    );
    let uploaded = client
        .post(upload)
        .header("content-length", body.len())
        .body(body)
        .send()
        .await
        .unwrap();
    assert_eq!(uploaded.status(), reqwest::StatusCode::UNPROCESSABLE_ENTITY);
    assert!(!root.path().join("recv/recus/note.txt").exists());
    receiver.shutdown();
}

#[tokio::test]
async fn browser_share_downloads_and_accepts_an_upload() {
    let root = tempfile::tempdir().unwrap();
    let offered = root.path().join("offre.txt");
    std::fs::write(&offered, b"fichier propose").unwrap();
    let host = Node::start(config(&root.path().join("host"), "PC de Régis", true))
        .await
        .unwrap();
    let session = host
        .start_browser_share(vec![offered])
        .await
        .unwrap();
    let client = reqwest::Client::new();
    let wrong = client
        .get(format!(
            "http://127.0.0.1:{}/s/mauvais/api/manifest",
            session.port
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), reqwest::StatusCode::UNAUTHORIZED);

    let manifest: serde_json::Value = client
        .get(format!(
            "http://127.0.0.1:{}/s/{}/api/manifest",
            session.port, session.token
        ))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(manifest["alias"], "PC de Régis");
    assert_eq!(manifest["trustCode"], host.trust_code());
    let file_id = manifest["files"][0]["id"].as_str().unwrap();
    let downloaded = client
        .get(format!(
            "http://127.0.0.1:{}/s/{}/api/files/{file_id}",
            session.port, session.token
        ))
        .send()
        .await
        .unwrap()
        .bytes()
        .await
        .unwrap();
    assert_eq!(downloaded.as_ref(), b"fichier propose");

    let page = client
        .get(format!(
            "http://127.0.0.1:{}/s/{}",
            session.port, session.token
        ))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(page.contains("Sans installation"));
    assert!(page.contains("Photos et vidéos"));
    assert!(page.contains("Même Wi-Fi"));
    assert!(page.contains("réseau invité"));

    let form = reqwest::multipart::Form::new().part(
        "files",
        reqwest::multipart::Part::bytes(b"depuis le navigateur".to_vec())
            .file_name("depuis-le-web.txt")
            .mime_str("text/plain")
            .unwrap(),
    );
    let uploading = client
        .post(format!(
            "http://127.0.0.1:{}/s/{}/api/upload",
            session.port, session.token
        ))
        .multipart(form)
        .send();
    let uploading = tokio::spawn(uploading);
    let request = wait_pending(&host).await;
    assert!(request.from_browser);
    host.decide(&request.id, true).unwrap();
    let uploaded = uploading.await.unwrap().unwrap();
    assert!(uploaded.status().is_success(), "{}", uploaded.status());
    let saved = std::fs::read(root.path().join("host/recus/depuis-le-web.txt")).unwrap();
    assert_eq!(saved, b"depuis le navigateur");
    assert_eq!(hash_bytes(&saved), hash_bytes(b"depuis le navigateur"));
    host.shutdown();
}

#[tokio::test]
async fn text_message_is_stored_and_visible_in_history() {
    let root = tempfile::tempdir().unwrap();
    let receiver = Node::start(config(&root.path().join("recv"), "iPhone de Awa", false))
        .await
        .unwrap();
    let sender = Node::start(config(&root.path().join("send"), "PC de Régis", false))
        .await
        .unwrap();
    let peer = sender
        .add_by_address("127.0.0.1".parse().unwrap(), receiver.https_port(), None)
        .await
        .unwrap();
    let snapshot = sender
        .send_text(&peer.fingerprint, "Lien du dépôt GitHub")
        .await
        .unwrap();
    assert_eq!(snapshot.status, "done");
    let history = receiver.history().unwrap();
    assert!(history.iter().any(|entry| entry.kind == "text" && entry.status == "done"));
    let saved = std::fs::read_dir(root.path().join("recv/recus")).unwrap();
    let names: Vec<PathBuf> = saved.map(|entry| entry.unwrap().path()).collect();
    assert_eq!(names.len(), 1);
    assert_eq!(
        std::fs::read_to_string(&names[0]).unwrap(),
        "Lien du dépôt GitHub"
    );
    receiver.shutdown();
    sender.shutdown();
}

#[tokio::test]
async fn multicast_discovers_the_other_node() {
    let root = tempfile::tempdir().unwrap();
    let mut left = config(&root.path().join("a"), "PC de Régis", false);
    let mut right = config(&root.path().join("b"), "Pixel de Régis", false);
    left.enable_multicast = true;
    right.enable_multicast = true;
    left.multicast_port = 54545;
    right.multicast_port = 54545;
    let left = Node::start(left).await.unwrap();
    let right = Node::start(right).await.unwrap();
    let mut found = false;
    for _ in 0..40 {
        if right
            .peers()
            .iter()
            .any(|peer| peer.fingerprint == left.fingerprint())
            && left
                .peers()
                .iter()
                .any(|peer| peer.fingerprint == right.fingerprint())
        {
            found = true;
            break;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert!(found, "les deux nœuds ne se sont pas vus en multicast");
    left.shutdown();
    right.shutdown();
}
