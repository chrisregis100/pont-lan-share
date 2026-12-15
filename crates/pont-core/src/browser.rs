//! Page web sans installation, servie en HTTP clair.
//!
//! Les navigateurs refusent le certificat auto-signé de Pont. Cette page reste
//! donc en HTTP, sur le réseau local uniquement, et l'URL contient un jeton
//! court. On peut y télécharger les fichiers proposés et en déposer d'autres.

use std::net::Ipv4Addr;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio_util::io::ReaderStream;

use crate::error::Result;
use crate::models::{FileProgress, IncomingRequest, TransferSnapshot};
use crate::state::{Decision, NodeInner, SharedDiskFile};
use crate::util::{
    allocate_dest, content_disposition, file_kind, guess_mime, partial_path, random_id,
    sanitize_filename, STREAM_CHUNK_SIZE,
};

const SHARE_PAGE: &str = include_str!("../../../packages/web-share/index.html");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    alias: String,
    trust_code: String,
    ask_confirmation: bool,
    files: Vec<crate::models::SharedFileInfo>,
}

pub async fn start(node: &Arc<NodeInner>, paths: Vec<std::path::PathBuf>) -> Result<crate::models::BrowserSessionInfo> {
    stop(node);
    let mut files = Vec::new();
    for path in paths {
        let meta = tokio::fs::metadata(&path).await?;
        if !meta.is_file() {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("fichier");
        files.push(SharedDiskFile {
            id: random_id(),
            file_name: sanitize_filename(file_name),
            size: meta.len(),
            file_type: guess_mime(file_name),
            path,
        });
    }
    let token = crate::util::short_code(8);
    let session_id = random_id();
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).await?;
    let port = listener.local_addr()?.port();
    // L'écoute est sur toutes les cartes. L'URL annoncée doit être le Wi-Fi
    // ou Ethernet, pas WSL / Hyper-V / un VPN quand une vraie carte existe.
    let choice = crate::util::select_lan_ipv4();
    let lan_warning = crate::util::lan_warning(choice.as_ref());
    if let Some(choice) = &choice {
        *node.local_ip.write().unwrap_or_else(|error| error.into_inner()) = Some(choice.ip);
    }
    let ip = choice
        .as_ref()
        .map(|choice| choice.ip.to_string())
        .unwrap_or_else(|| "127.0.0.1".into());
    let url = format!("http://{ip}:{port}/s/{token}");
    let cancel = node.cancel.child_token();
    let runtime = crate::state::BrowserRuntime {
        token,
        session_id,
        port,
        url,
        files,
        lan_warning,
        cancel: cancel.clone(),
    };
    let info = runtime.info();
    *node.browser.lock().unwrap_or_else(|error| error.into_inner()) = Some(runtime);
    let app = router(node.clone());
    let task_cancel = cancel.clone();
    tokio::spawn(async move {
        tokio::select! {
            result = axum::serve(listener, app) => {
                if let Err(error) = result {
                    tracing::warn!("partage navigateur arrêté : {error}");
                }
            }
            _ = task_cancel.cancelled() => {}
        }
    });
    node.emit(crate::models::AppEvent::Browser(Some(info.clone())));
    Ok(info)
}

pub fn stop(node: &NodeInner) {
    if let Some(runtime) = node
        .browser
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()
    {
        runtime.cancel.cancel();
    }
    node.emit(crate::models::AppEvent::Browser(None));
}

fn router(node: Arc<NodeInner>) -> Router {
    Router::new()
        .route("/s/:token", get(page))
        .route("/s/:token/", get(page))
        .route("/s/:token/api/manifest", get(manifest))
        .route("/s/:token/api/files/:file_id", get(download))
        .route(
            "/s/:token/api/upload",
            post(upload).layer(DefaultBodyLimit::disable()),
        )
        .with_state(node)
}

async fn page(Path(token): Path<String>, State(node): State<Arc<NodeInner>>) -> Response {
    if !token_ok(&node, &token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    (
        [
            (header::CONTENT_TYPE, "text/html; charset=utf-8"),
            (header::CACHE_CONTROL, "no-store"),
        ],
        Html(SHARE_PAGE),
    )
        .into_response()
}

async fn manifest(Path(token): Path<String>, State(node): State<Arc<NodeInner>>) -> Response {
    let browser = node.browser.lock().unwrap_or_else(|error| error.into_inner());
    let Some(browser) = browser.as_ref() else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if browser.token != token {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let settings = node.settings_snapshot();
    Json(Manifest {
        alias: settings.alias,
        trust_code: node.identity.trust_code.clone(),
        ask_confirmation: settings.ask_confirmation,
        files: browser.info().files,
    })
    .into_response()
}

async fn download(
    Path((token, file_id)): Path<(String, String)>,
    State(node): State<Arc<NodeInner>>,
) -> Response {
    // Le bloc rend le MutexGuard avant l'attente disque : il n'est pas Send.
    let (path, file_type, file_name, size) = {
        let browser = node.browser.lock().unwrap_or_else(|error| error.into_inner());
        let Some(browser) = browser.as_ref() else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if browser.token != token {
            return StatusCode::UNAUTHORIZED.into_response();
        }
        let Some(file) = browser.files.iter().find(|file| file.id == file_id) else {
            return StatusCode::NOT_FOUND.into_response();
        };
        (
            file.path.clone(),
            file.file_type.clone(),
            file.file_name.clone(),
            file.size,
        )
    };
    let Ok(disk) = tokio::fs::File::open(&path).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let body = Body::from_stream(ReaderStream::with_capacity(disk, STREAM_CHUNK_SIZE));
    Response::builder()
        .header(header::CONTENT_TYPE, file_type)
        .header(header::CONTENT_DISPOSITION, content_disposition(&file_name))
        .header(header::CONTENT_LENGTH, size)
        .header(header::CACHE_CONTROL, "no-store")
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn upload(
    Path(token): Path<String>,
    State(node): State<Arc<NodeInner>>,
    mut multipart: Multipart,
) -> Response {
    if !token_ok(&node, &token) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let temp_dir = node.data_dir.join("browser-incoming");
    if tokio::fs::create_dir_all(&temp_dir).await.is_err() {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    let mut received = Vec::new();
    loop {
        let field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(error) => {
                cleanup_temps(&received).await;
                return (
                    StatusCode::BAD_REQUEST,
                    Json(serde_json::json!({ "error": error.to_string() })),
                )
                    .into_response();
            }
        };
        let file_name = sanitize_filename(field.file_name().unwrap_or("fichier"));
        let file_type = field
            .content_type()
            .unwrap_or("application/octet-stream")
            .to_string();
        let partial = temp_dir.join(format!("{}.pontpart", random_id()));
        let mut disk = match tokio::fs::File::create(&partial).await {
            Ok(file) => file,
            Err(_) => {
                cleanup_temps(&received).await;
                return StatusCode::INTERNAL_SERVER_ERROR.into_response();
            }
        };
        let mut hasher = Sha256::new();
        let mut size = 0_u64;
        let mut failed = false;
        let mut field = field;
        loop {
            match field.chunk().await {
                Ok(Some(chunk)) => {
                    hasher.update(&chunk);
                    if disk.write_all(&chunk).await.is_err() {
                        failed = true;
                        break;
                    }
                    size += chunk.len() as u64;
                }
                Ok(None) => break,
                Err(_) => {
                    failed = true;
                    break;
                }
            }
        }
        if disk.flush().await.is_err() {
            failed = true;
        }
        if failed {
            let _ = tokio::fs::remove_file(&partial).await;
            cleanup_temps(&received).await;
            return StatusCode::BAD_REQUEST.into_response();
        }
        received.push(TempUpload {
            file_name,
            file_type,
            size,
            partial,
            sha256: hex::encode(hasher.finalize()),
        });
    }
    if received.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "error": "aucun fichier" })),
        )
            .into_response();
    }

    let alias = node.settings_snapshot().alias;
    let request = IncomingRequest {
        id: random_id(),
        alias: "Navigateur".into(),
        fingerprint: node.identity.fingerprint.clone(),
        trust_code: node.identity.trust_code.clone(),
        device_model: "Navigateur".into(),
        device_type: "web".into(),
        total_size: received.iter().map(|file| file.size).sum(),
        from_browser: true,
        files: received
            .iter()
            .map(|file| crate::protocol::FileDto {
                id: random_id(),
                file_name: file.file_name.clone(),
                size: file.size,
                file_type: file.file_type.clone(),
                sha256: Some(file.sha256.clone()),
                preview: None,
            })
            .collect(),
    };

    if !node.try_acquire_receiver() {
        cleanup_temps(&received).await;
        return (
            StatusCode::CONFLICT,
            Json(serde_json::json!({ "error": "occupé" })),
        )
            .into_response();
    }
    let accepted = matches!(node.confirm(request.clone()).await, Decision::Accepted);
    if !accepted {
        node.release_receiver();
        for file in &received {
            node.remember(
                "in",
                "Navigateur",
                &node.identity.fingerprint,
                &file.file_name,
                file.size,
                "refused",
                &file_kind(&file.file_type),
            );
        }
        cleanup_temps(&received).await;
        return (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "status": "refused" })),
        )
            .into_response();
    }

    let download_dir = node.download_dir();
    let _ = std::fs::create_dir_all(&download_dir);
    let transfer_id = random_id();
    let mut saved = Vec::new();
    for file in &received {
        let dest = allocate_dest(&download_dir, &file.file_name);
        if tokio::fs::rename(&file.partial, &dest).await.is_err() {
            let _ = tokio::fs::remove_file(&file.partial).await;
            continue;
        }
        node.note_saved_file(&dest, &file.file_type);
        node.remember(
            "in",
            "Navigateur",
            &node.identity.fingerprint,
            &file.file_name,
            file.size,
            "done",
            &file_kind(&file.file_type),
        );
        saved.push(file.file_name.clone());
    }
    node.open_transfer(
        TransferSnapshot {
            id: transfer_id.clone(),
            session_id: None,
            direction: "in".into(),
            peer_alias: "Navigateur".into(),
            peer_fingerprint: node.identity.fingerprint.clone(),
            status: "done".into(),
            files: received
                .iter()
                .map(|file| FileProgress {
                    id: random_id(),
                    file_name: file.file_name.clone(),
                    size: file.size,
                    transferred: file.size,
                    status: "done".into(),
                })
                .collect(),
            bytes_done: received.iter().map(|file| file.size).sum(),
            bytes_total: received.iter().map(|file| file.size).sum(),
            speed_bps: 0.0,
            eta_seconds: None,
            error: None,
        },
        CancellationToken::new(),
    );
    node.finish_transfer(&transfer_id, "done", None);
    node.release_receiver();
    let _ = alias;
    Json(serde_json::json!({ "status": "accepted", "files": saved })).into_response()
}

struct TempUpload {
    file_name: String,
    file_type: String,
    size: u64,
    partial: std::path::PathBuf,
    sha256: String,
}

async fn cleanup_temps(files: &[TempUpload]) {
    for file in files {
        let _ = tokio::fs::remove_file(&file.partial).await;
    }
}

fn token_ok(node: &NodeInner, token: &str) -> bool {
    node.browser
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .as_ref()
        .map(|runtime| runtime.token == token)
        .unwrap_or(false)
}

/// Le chemin partiel n'est pas utilisé ici, mais la fonction reste le même
/// contrat que les transferts HTTPS (fichier `.pontpart` puis renommage).
#[allow(dead_code)]
fn browser_partial(dest: &std::path::Path) -> std::path::PathBuf {
    partial_path(dest)
}

use tokio_util::sync::CancellationToken;
