//! Client HTTPS : sonde un pair, prépare l'envoi, puis pousse les octets.
//!
//! Le corps de la requête est un flux lu depuis le disque. Le fichier n'est
//! pas mis en mémoire.

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;
use bytes::Bytes;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

use crate::error::{PontError, Result};
use crate::models::{FileProgress, OutgoingFile, Peer, TransferSnapshot};
use crate::protocol::{FileDto, PrepareUploadRequest, PrepareUploadResponse};
use crate::security::{captured_fingerprint, pinned_client, probing_client};
use crate::state::NodeInner;
use crate::util::{file_kind, hash_file, http_host, now_ms, random_id, trust_code_from, STREAM_CHUNK_SIZE};

pub async fn send_files(
    node: Arc<NodeInner>,
    peer: Peer,
    files: Vec<OutgoingFile>,
) -> Result<TransferSnapshot> {
    if files.is_empty() {
        return Err(PontError::Message("Aucun fichier à envoyer.".into()));
    }
    let transfer_id = random_id();
    let cancel = node.cancel.child_token();
    let mut staged = Vec::new();
    let mut progress = Vec::new();
    let mut total = 0_u64;
    for file in files {
        let size = tokio::fs::metadata(&file.path).await?.len();
        let sha256 = hash_file(&file.path).await?;
        let id = random_id();
        total += size;
        progress.push(FileProgress {
            id: id.clone(),
            file_name: file.file_name.clone(),
            size,
            transferred: 0,
            status: "waiting".into(),
        });
        staged.push(StagedFile {
            id,
            size,
            sha256,
            file,
        });
    }
    node.open_transfer(
        TransferSnapshot {
            id: transfer_id.clone(),
            session_id: None,
            direction: "out".into(),
            peer_alias: peer.alias.clone(),
            peer_fingerprint: peer.fingerprint.clone(),
            status: "preparing".into(),
            files: progress,
            bytes_done: 0,
            bytes_total: total,
            speed_bps: 0.0,
            eta_seconds: None,
            error: None,
        },
        cancel.clone(),
    );

    let client = pinned_client(&peer.fingerprint)?;
    let prepare_url = format!(
        "https://{}/api/localsend/v2/prepare-upload",
        http_host(&peer.ip, peer.port)
    );
    let mut file_map = std::collections::BTreeMap::new();
    for staged_file in &staged {
        file_map.insert(
            staged_file.id.clone(),
            FileDto {
                id: staged_file.id.clone(),
                file_name: staged_file.file.file_name.clone(),
                size: staged_file.size,
                file_type: staged_file.file.file_type.clone(),
                sha256: Some(staged_file.sha256.clone()),
                preview: staged_file.file.preview.clone(),
            },
        );
    }
    let response = client
        .post(prepare_url)
        .json(&PrepareUploadRequest {
            info: node.info_dto(),
            files: file_map,
        })
        .timeout(Duration::from_secs(150))
        .send()
        .await;
    let response = match response {
        Ok(response) => response,
        Err(error) => {
            let status = if cancel.is_cancelled() {
                "cancelled"
            } else {
                "error"
            };
            node.finish_transfer(
                &transfer_id,
                status,
                if status == "error" {
                    Some(error.to_string())
                } else {
                    None
                },
            );
            return if cancel.is_cancelled() {
                Err(PontError::Cancelled)
            } else {
                Err(error.into())
            };
        }
    };

    if response.status() == StatusCode::FORBIDDEN {
        for staged_file in &staged {
            node.remember(
                "out",
                &peer.alias,
                &peer.fingerprint,
                &staged_file.file.file_name,
                staged_file.size,
                "refused",
                &staged_file.file.kind,
            );
        }
        node.finish_transfer(&transfer_id, "refused", None);
        return Err(PontError::Rejected);
    }
    if response.status() == StatusCode::CONFLICT {
        node.finish_transfer(&transfer_id, "error", Some("occupé".into()));
        return Err(PontError::Busy);
    }
    if !response.status().is_success() {
        let status = response.status();
        node.finish_transfer(&transfer_id, "error", Some(status.to_string()));
        return Err(PontError::Message(format!(
            "préparation refusée ({status})"
        )));
    }
    let prepared: PrepareUploadResponse = response.json().await?;
    node.set_session_id(&transfer_id, &prepared.session_id);

    for staged_file in &staged {
        if cancel.is_cancelled() {
            post_cancel(&client, &peer, &prepared.session_id).await;
            node.finish_transfer(&transfer_id, "cancelled", None);
            return Err(PontError::Cancelled);
        }
        let Some(token) = prepared.files.get(&staged_file.id) else {
            node.finish_transfer(&transfer_id, "error", Some("jeton manquant".into()));
            return Err(PontError::InvalidToken);
        };
        let url = format!(
            "https://{}/api/localsend/v2/upload?sessionId={}&fileId={}&token={}",
            http_host(&peer.ip, peer.port),
            urlencoding::encode(&prepared.session_id),
            urlencoding::encode(&staged_file.id),
            urlencoding::encode(token),
        );
        let body = file_body(
            staged_file.file.path.clone(),
            cancel.clone(),
            node.chunk_delay,
            {
                let node = node.clone();
                let transfer_id = transfer_id.clone();
                let file_id = staged_file.id.clone();
                move |count| node.add_bytes(&transfer_id, &file_id, count)
            },
        );
        let sent = client
            .post(url)
            .header(axum::http::header::CONTENT_LENGTH, staged_file.size)
            .body(body)
            .send()
            .await;
        let sent = match sent {
            Ok(response) => response,
            Err(error) => {
                if cancel.is_cancelled() {
                    post_cancel(&client, &peer, &prepared.session_id).await;
                    node.finish_transfer(&transfer_id, "cancelled", None);
                    return Err(PontError::Cancelled);
                }
                node.finish_transfer(&transfer_id, "error", Some(error.to_string()));
                return Err(error.into());
            }
        };
        if sent.status() == StatusCode::UNPROCESSABLE_ENTITY {
            node.finish_transfer(&transfer_id, "error", Some("SHA-256".into()));
            return Err(PontError::ChecksumMismatch);
        }
        if !sent.status().is_success() {
            if cancel.is_cancelled() {
                node.finish_transfer(&transfer_id, "cancelled", None);
                return Err(PontError::Cancelled);
            }
            let status = sent.status();
            node.finish_transfer(&transfer_id, "error", Some(status.to_string()));
            return Err(PontError::Message(format!("envoi interrompu ({status})")));
        }
        node.mark_file(&transfer_id, &staged_file.id, "done");
        node.remember(
            "out",
            &peer.alias,
            &peer.fingerprint,
            &staged_file.file.file_name,
            staged_file.size,
            "done",
            &file_kind(&staged_file.file.file_type),
        );
    }

    node.finish_transfer(&transfer_id, "done", None);
    node.transfer(&transfer_id)
        .ok_or_else(|| PontError::Message("transfert introuvable".into()))
}

struct StagedFile {
    id: String,
    size: u64,
    sha256: String,
    file: OutgoingFile,
}

fn file_body(
    path: PathBuf,
    cancel: CancellationToken,
    delay: Duration,
    on_chunk: impl Fn(u64) + Send + Sync + 'static,
) -> reqwest::Body {
    // L'erreur du flux doit être un type concret : `?` laisserait reqwest
    // hésiter entre plusieurs conversions.
    type StreamError = Box<dyn std::error::Error + Send + Sync>;
    let stream = async_stream::stream! {
        let mut file = match tokio::fs::File::open(&path).await {
            Ok(file) => file,
            Err(error) => {
                yield Err(Box::new(error) as StreamError);
                return;
            }
        };
        let mut buffer = vec![0_u8; STREAM_CHUNK_SIZE];
        loop {
            if cancel.is_cancelled() {
                let error = std::io::Error::new(std::io::ErrorKind::Interrupted, "annulé");
                yield Err(Box::new(error) as StreamError);
                return;
            }
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            let read = match file.read(&mut buffer).await {
                Ok(read) => read,
                Err(error) => {
                    yield Err(Box::new(error) as StreamError);
                    return;
                }
            };
            if read == 0 {
                break;
            }
            on_chunk(read as u64);
            yield Ok(Bytes::copy_from_slice(&buffer[..read]));
        }
    };
    reqwest::Body::wrap_stream(stream)
}

async fn post_cancel(client: &reqwest::Client, peer: &Peer, session_id: &str) {
    let url = format!(
        "https://{}/api/localsend/v2/cancel?sessionId={}",
        http_host(&peer.ip, peer.port),
        urlencoding::encode(session_id)
    );
    let _ = client
        .post(url)
        .timeout(Duration::from_secs(3))
        .send()
        .await;
}

/// Contacte un appareil et construit un `Peer` à partir de son certificat.
pub async fn probe_peer(
    node: &Arc<NodeInner>,
    ip: IpAddr,
    port: u16,
    expected_fingerprint: Option<&str>,
    register: bool,
) -> Result<Peer> {
    let (client, capture) = if let Some(fingerprint) = expected_fingerprint {
        (pinned_client(fingerprint)?, None)
    } else {
        let (client, capture) = probing_client()?;
        (client, Some(capture))
    };
    let host = http_host(&ip.to_string(), port);
    let url = if register {
        format!("https://{host}/api/localsend/v2/register")
    } else {
        format!("https://{host}/api/localsend/v2/info")
    };
    let request = if register {
        client
            .post(url)
            .json(&node.info_dto())
            .timeout(Duration::from_millis(900))
    } else {
        client.get(url).timeout(Duration::from_millis(900))
    };
    let response = request.send().await?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err(PontError::Message("appareil masqué".into()));
    }
    if !response.status().is_success() {
        return Err(PontError::Message(format!("sonde {}", response.status())));
    }
    let info: crate::protocol::DeviceAnnouncement = response.json().await?;
    let fingerprint = if let Some(capture) = &capture {
        captured_fingerprint(capture)?
    } else {
        expected_fingerprint
            .unwrap_or("")
            .to_string()
    };
    if is_sha256(&info.fingerprint) && !info.fingerprint.eq_ignore_ascii_case(&fingerprint) {
        return Err(PontError::FingerprintMismatch);
    }
    Ok(Peer {
        alias: if info.alias.trim().is_empty() {
            "Appareil".into()
        } else {
            info.alias
        },
        trust_code: trust_code_from(&fingerprint),
        fingerprint,
        port,
        protocol: "https".into(),
        device_model: if info.device_model.is_empty() {
            "Inconnu".into()
        } else {
            info.device_model
        },
        device_type: if info.device_type.is_empty() {
            "desktop".into()
        } else {
            info.device_type
        },
        ip: ip.to_string(),
        last_seen_ms: now_ms(),
        manual: false,
        verified: true,
    })
}

fn is_sha256(value: &str) -> bool {
    value.len() == 64 && value.chars().all(|character| character.is_ascii_hexdigit())
}

/// Empreinte SHA-256 d'un tampon, exposée aux tests d'intégration.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
