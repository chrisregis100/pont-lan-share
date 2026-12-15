//! Serveur HTTPS du receveur.
//!
//! L'expéditeur envoie d'abord les métadonnées (`prepare-upload`). Pont attend
//! l'acceptation, puis écrit chaque fichier sur le disque par blocs de 64 Kio.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::extract::rejection::JsonRejection;
use axum::extract::{ConnectInfo, DefaultBodyLimit, Query, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures::StreamExt;
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use sha2::{Digest, Sha256};
use socket2::{Domain, Protocol, Socket, Type};
use tokio::io::AsyncWriteExt;
use tokio_rustls::TlsAcceptor;
use tokio_util::io::ReaderStream;
use tower_layer::Layer;

use crate::error::{PontError, Result};
use crate::models::{FileProgress, TransferSnapshot};
use crate::protocol::{
    DeviceAnnouncement, DownloadQuery, FileDto, PrepareUploadRequest, PrepareUploadResponse,
    UploadQuery, CancelQuery,
};
use crate::security::server_config;
use crate::state::{Decision, NodeInner, Session, SessionFile};
use crate::util::{
    allocate_dest, content_disposition, file_kind, normalize_ip, partial_path, random_id,
    random_token, sanitize_filename, STREAM_CHUNK_SIZE,
};

pub async fn spawn(node: Arc<NodeInner>, preferred: u16) -> Result<u16> {
    // axum::serve ne parle que TCP clair. On accepte nous-mêmes en TLS, puis on
    // glisse l'adresse du pair dans la requête : l'extracteur ConnectInfo s'en sert
    // pour refuser un upload qui ne vient pas de l'IP de la préparation.
    let std_listener = bind_listener(preferred)?;
    let port = std_listener.local_addr()?.port();
    node.https_port.store(port, Ordering::SeqCst);
    let listener = tokio::net::TcpListener::from_std(std_listener)?;
    let tls = TlsAcceptor::from(Arc::new(server_config(&node.identity)?));
    let token = node.cancel.clone();
    let app = router(node);
    tokio::spawn(async move {
        loop {
            tokio::select! {
                _ = token.cancelled() => break,
                accepted = listener.accept() => {
                    let (tcp, address) = match accepted {
                        Ok(value) => value,
                        Err(error) => {
                            if token.is_cancelled() {
                                break;
                            }
                            tracing::warn!("connexion entrante refusée : {error}");
                            tokio::time::sleep(Duration::from_millis(20)).await;
                            continue;
                        }
                    };
                    let tls = tls.clone();
                    let app = app.clone();
                    tokio::spawn(async move {
                        let stream = match tls.accept(tcp).await {
                            Ok(stream) => stream,
                            Err(error) => {
                                tracing::debug!("poignée TLS refusée : {error}");
                                return;
                            }
                        };
                        let service = TowerToHyperService::new(
                            axum::Extension(ConnectInfo(address)).layer(app),
                        );
                        let io = TokioIo::new(stream);
                        if let Err(error) = hyper::server::conn::http1::Builder::new()
                            .serve_connection(io, service)
                            .await
                        {
                            tracing::debug!("connexion https : {error}");
                        }
                    });
                }
            }
        }
    });
    Ok(port)
}

fn router(node: Arc<NodeInner>) -> Router {
    Router::new()
        .route("/api/localsend/v2/info", get(info))
        .route("/api/localsend/v2/register", post(register))
        .route("/api/localsend/v2/prepare-upload", post(prepare_upload))
        .route(
            "/api/localsend/v2/upload",
            post(upload).layer(DefaultBodyLimit::disable()),
        )
        .route("/api/localsend/v2/cancel", post(cancel))
        .route("/api/localsend/v2/prepare-download", post(prepare_download))
        .route("/api/localsend/v2/download", get(download_file))
        .with_state(node)
}

fn bind_listener(preferred: u16) -> Result<std::net::TcpListener> {
    let mut ports = Vec::new();
    if preferred == 0 {
        ports.push(0);
    } else {
        ports.push(preferred);
        for offset in 1..20 {
            ports.push(preferred.saturating_add(offset));
        }
        ports.push(0);
    }
    let mut last_error = None;
    for port in ports {
        match bind_port(port) {
            Ok(listener) => return Ok(listener),
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error.unwrap_or_else(|| PontError::Message("port indisponible".into())))
}

fn bind_port(port: u16) -> Result<std::net::TcpListener> {
    let socket = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    let address: SocketAddr = (Ipv4Addr::UNSPECIFIED, port).into();
    let sock_addr = socket2::SockAddr::from(address);
    socket.bind(&sock_addr)?;
    socket.listen(128)?;
    Ok(socket.into())
}

async fn info(State(node): State<Arc<NodeInner>>) -> Json<DeviceAnnouncement> {
    Json(node.info_dto())
}

async fn register(
    State(node): State<Arc<NodeInner>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    payload: std::result::Result<Json<DeviceAnnouncement>, JsonRejection>,
) -> Response {
    if !node.is_visible() {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Json(body) = match payload {
        Ok(value) => value,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    if body.fingerprint != node.identity.fingerprint && !body.fingerprint.is_empty() {
        let peer = crate::models::Peer {
            alias: if body.alias.trim().is_empty() {
                "Appareil".into()
            } else {
                body.alias
            },
            fingerprint: body.fingerprint.clone(),
            trust_code: crate::util::trust_code_from(&body.fingerprint),
            port: if body.port == 0 { 53317 } else { body.port },
            protocol: if body.protocol.is_empty() {
                "https".into()
            } else {
                body.protocol
            },
            device_model: body.device_model,
            device_type: if body.device_type.is_empty() {
                "desktop".into()
            } else {
                body.device_type
            },
            ip: normalize_ip(addr.ip()).to_string(),
            last_seen_ms: crate::util::now_ms(),
            manual: false,
            verified: true,
        };
        node.upsert_peer(peer);
    }
    Json(node.info_dto()).into_response()
}

async fn prepare_upload(
    State(node): State<Arc<NodeInner>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    payload: std::result::Result<Json<PrepareUploadRequest>, JsonRejection>,
) -> Response {
    let Json(mut request) = match payload {
        Ok(value) => value,
        Err(_) => return StatusCode::BAD_REQUEST.into_response(),
    };
    if request.files.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    for file in request.files.values_mut() {
        file.file_name = sanitize_filename(&file.file_name);
    }

    let Some(mut busy) = BusyGuard::acquire(&node) else {
        return StatusCode::CONFLICT.into_response();
    };

    let incoming = incoming_from(&request, false);
    let total = incoming.total_size;
    if !matches!(node.confirm(incoming.clone()).await, Decision::Accepted) {
        for file in request.files.values() {
            node.remember(
                "in",
                &request.info.alias,
                &request.info.fingerprint,
                &file.file_name,
                file.size,
                "refused",
                &file_kind(&file.file_type),
            );
        }
        return StatusCode::FORBIDDEN.into_response();
    }

    let session = match build_session(&node, &request, normalize_ip(addr.ip())) {
        Ok(session) => session,
        Err(error) => {
            tracing::warn!("session impossible : {error}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let response = PrepareUploadResponse {
        session_id: session.id.clone(),
        files: session
            .files
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .iter()
            .map(|(id, file)| (id.clone(), file.token.clone()))
            .collect(),
    };
    let progress = session
        .files
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .values()
        .map(|file| FileProgress {
            id: file.meta.id.clone(),
            file_name: file.meta.file_name.clone(),
            size: file.meta.size,
            transferred: 0,
            status: "waiting".into(),
        })
        .collect();
    node.open_transfer(
        TransferSnapshot {
            id: session.transfer_id.clone(),
            session_id: Some(session.id.clone()),
            direction: "in".into(),
            peer_alias: session.peer_alias.clone(),
            peer_fingerprint: session.peer_fingerprint.clone(),
            status: "transferring".into(),
            files: progress,
            bytes_done: 0,
            bytes_total: total,
            speed_bps: 0.0,
            eta_seconds: None,
            error: None,
        },
        session.cancel.clone(),
    );
    let session_id = session.id.clone();
    let watchdog = session.cancel.clone();
    node.insert_session(session);
    busy.disarm();
    let watched = node.clone();
    tokio::spawn(async move {
        tokio::select! {
            _ = watchdog.cancelled() => {}
            _ = tokio::time::sleep(Duration::from_secs(600)) => {
                watched.close_session(&session_id, "cancelled");
            }
        }
    });
    Json(response).into_response()
}

fn incoming_from(request: &PrepareUploadRequest, from_browser: bool) -> crate::models::IncomingRequest {
    let files: Vec<FileDto> = request.files.values().cloned().collect();
    let total_size = files.iter().map(|file| file.size).sum();
    crate::models::IncomingRequest {
        id: random_id(),
        alias: if request.info.alias.trim().is_empty() {
            "Appareil".into()
        } else {
            request.info.alias.clone()
        },
        fingerprint: request.info.fingerprint.clone(),
        trust_code: crate::util::trust_code_from(&request.info.fingerprint),
        device_model: request.info.device_model.clone(),
        device_type: request.info.device_type.clone(),
        files,
        total_size,
        from_browser,
    }
}

fn build_session(
    node: &NodeInner,
    request: &PrepareUploadRequest,
    peer_ip: std::net::IpAddr,
) -> Result<Arc<Session>> {
    let dir = node.download_dir();
    std::fs::create_dir_all(&dir)?;
    let mut files = BTreeMap::new();
    for (id, meta) in &request.files {
        let mut stored = meta.clone();
        stored.id = id.clone();
        stored.file_name = sanitize_filename(&stored.file_name);
        let dest = allocate_dest(&dir, &stored.file_name);
        let partial = partial_path(&dest);
        files.insert(
            id.clone(),
            SessionFile {
                kind: file_kind(&stored.file_type),
                token: random_token(16),
                dest,
                partial,
                status: "waiting".into(),
                meta: stored,
            },
        );
    }
    let id = random_id();
    Ok(Arc::new(Session {
        transfer_id: id.clone(),
        id,
        peer_alias: request.info.alias.clone(),
        peer_fingerprint: request.info.fingerprint.clone(),
        peer_ip,
        files: std::sync::Mutex::new(files),
        cancel: node.cancel.child_token(),
    }))
}

async fn upload(
    State(node): State<Arc<NodeInner>>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    Query(query): Query<UploadQuery>,
    body: Body,
) -> Response {
    let Some(session) = node.session(&query.session_id) else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if normalize_ip(addr.ip()) != normalize_ip(session.peer_ip) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let prepared = {
        let files = session.files.lock().unwrap_or_else(|error| error.into_inner());
        let Some(file) = files.get(&query.file_id) else {
            return StatusCode::BAD_REQUEST.into_response();
        };
        if !tokens_match(&file.token, &query.token) {
            return StatusCode::FORBIDDEN.into_response();
        }
        file.meta.clone()
    };
    let partial = {
        session
            .files
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .get(&query.file_id)
            .map(|file| file.partial.clone())
    };
    let Some(partial) = partial else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if let Some(parent) = partial.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut disk = match tokio::fs::File::create(&partial).await {
        Ok(file) => file,
        Err(error) => {
            tracing::warn!("création du fichier impossible : {error}");
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    let mut hasher = Sha256::new();
    let mut received = 0_u64;
    let mut stream = body.into_data_stream();
    loop {
        tokio::select! {
            _ = session.cancel.cancelled() => {
                let _ = tokio::fs::remove_file(&partial).await;
                return StatusCode::BAD_REQUEST.into_response();
            }
            next = stream.next() => {
                match next {
                    Some(Ok(chunk)) => {
                        if !node.chunk_delay.is_zero() {
                            tokio::select! {
                                _ = session.cancel.cancelled() => {
                                    let _ = tokio::fs::remove_file(&partial).await;
                                    return StatusCode::BAD_REQUEST.into_response();
                                }
                                _ = tokio::time::sleep(node.chunk_delay) => {}
                            }
                        }
                        if received.saturating_add(chunk.len() as u64) > prepared.size.saturating_add(STREAM_CHUNK_SIZE as u64) {
                            let _ = tokio::fs::remove_file(&partial).await;
                            return StatusCode::BAD_REQUEST.into_response();
                        }
                        hasher.update(&chunk);
                        if disk.write_all(&chunk).await.is_err() {
                            let _ = tokio::fs::remove_file(&partial).await;
                            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                        }
                        let count = chunk.len() as u64;
                        received += count;
                        node.add_bytes(&session.transfer_id, &query.file_id, count);
                    }
                    Some(Err(_)) => {
                        let _ = tokio::fs::remove_file(&partial).await;
                        if session.cancel.is_cancelled() {
                            return StatusCode::BAD_REQUEST.into_response();
                        }
                        return StatusCode::BAD_REQUEST.into_response();
                    }
                    None => break,
                }
            }
        }
    }
    if disk.flush().await.is_err() {
        let _ = tokio::fs::remove_file(&partial).await;
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    drop(disk);
    if received != prepared.size {
        let _ = tokio::fs::remove_file(&partial).await;
        return StatusCode::BAD_REQUEST.into_response();
    }
    let digest = hex::encode(hasher.finalize());
    if let Some(expected) = &prepared.sha256 {
        if !expected.eq_ignore_ascii_case(&digest) {
            let _ = tokio::fs::remove_file(&partial).await;
            mark_status(&session, &query.file_id, "error");
            node.close_session(&session.id, "error");
            return StatusCode::UNPROCESSABLE_ENTITY.into_response();
        }
    }
    let dest = {
        session
            .files
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .get(&query.file_id)
            .map(|file| file.dest.clone())
    };
    let Some(dest) = dest else {
        return StatusCode::BAD_REQUEST.into_response();
    };
    if tokio::fs::rename(&partial, &dest).await.is_err() {
        let _ = tokio::fs::remove_file(&partial).await;
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }
    node.note_saved_file(&dest, &prepared.file_type);
    mark_status(&session, &query.file_id, "done");
    node.mark_file(&session.transfer_id, &query.file_id, "done");
    node.remember(
        "in",
        &session.peer_alias,
        &session.peer_fingerprint,
        &prepared.file_name,
        prepared.size,
        "done",
        &file_kind(&prepared.file_type),
    );
    if all_done(&session) {
        node.close_session(&session.id, "done");
    }
    StatusCode::OK.into_response()
}

fn mark_status(session: &Session, file_id: &str, status: &str) {
    if let Some(file) = session
        .files
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .get_mut(file_id)
    {
        file.status = status.to_string();
    }
}

fn all_done(session: &Session) -> bool {
    session
        .files
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .values()
        .all(|file| file.status == "done")
}

async fn cancel(
    State(node): State<Arc<NodeInner>>,
    Query(query): Query<CancelQuery>,
) -> StatusCode {
    node.cancel_local(&query.session_id);
    node.close_session(&query.session_id, "cancelled");
    StatusCode::OK
}

async fn prepare_download(State(node): State<Arc<NodeInner>>) -> Response {
    let browser = node.browser.lock().unwrap_or_else(|error| error.into_inner());
    let Some(browser) = browser.as_ref() else {
        return StatusCode::FORBIDDEN.into_response();
    };
    let mut files = BTreeMap::new();
    for file in &browser.files {
        files.insert(
            file.id.clone(),
            FileDto {
                id: file.id.clone(),
                file_name: file.file_name.clone(),
                size: file.size,
                file_type: file.file_type.clone(),
                sha256: None,
                preview: None,
            },
        );
    }
    Json(serde_json::json!({
        "info": node.info_dto(),
        "sessionId": browser.session_id,
        "files": files,
    }))
    .into_response()
}

async fn download_file(
    State(node): State<Arc<NodeInner>>,
    Query(query): Query<DownloadQuery>,
) -> Response {
    // Le bloc rend le MutexGuard avant l'attente disque : il n'est pas Send.
    let (path, file_type, file_name, size) = {
        let browser = node.browser.lock().unwrap_or_else(|error| error.into_inner());
        let Some(browser) = browser.as_ref() else {
            return StatusCode::NOT_FOUND.into_response();
        };
        if browser.session_id != query.session_id {
            return StatusCode::FORBIDDEN.into_response();
        }
        let Some(file) = browser.files.iter().find(|file| file.id == query.file_id) else {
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
    let stream = ReaderStream::with_capacity(disk, STREAM_CHUNK_SIZE);
    let body = Body::from_stream(stream);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, file_type)
        .header(header::CONTENT_DISPOSITION, content_disposition(&file_name))
        .header(header::CONTENT_LENGTH, size)
        .body(body)
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn tokens_match(left: &str, right: &str) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (left_byte, right_byte) in left.bytes().zip(right.bytes()) {
        diff |= left_byte ^ right_byte;
    }
    diff == 0
}

struct BusyGuard {
    node: Arc<NodeInner>,
    armed: bool,
}

impl BusyGuard {
    fn acquire(node: &Arc<NodeInner>) -> Option<Self> {
        if node.try_acquire_receiver() {
            Some(Self {
                node: node.clone(),
                armed: true,
            })
        } else {
            None
        }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for BusyGuard {
    fn drop(&mut self) {
        if self.armed {
            self.node.release_receiver();
        }
    }
}
