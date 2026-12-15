//! État partagé d'un nœud Pont.
//!
//! `NodeInner` vit dans un `Arc` : le serveur HTTPS, la découverte et les
//! commandes Tauri le partagent. Les verrous sont synchrones et ne sont jamais
//! gardés pendant une écriture disque ou un `await` long.

use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};

use tokio::sync::{broadcast, oneshot};
use tokio_util::sync::CancellationToken;

use crate::error::{PontError, Result};
use crate::models::{
    AppEvent, BrowserSessionInfo, FileProgress, HistoryEntry, IncomingRequest, LocalDevice, Peer,
    Settings, TransferSnapshot,
};
use crate::protocol::{DeviceAnnouncement, FileDto, PROTOCOL_VERSION};
use crate::security::Identity;
use crate::storage::Store;
use crate::util::{device_model, device_type, now_ms};

pub struct Pending {
    pub request: IncomingRequest,
    pub tx: oneshot::Sender<bool>,
}

pub struct SessionFile {
    pub meta: FileDto,
    pub token: String,
    pub dest: PathBuf,
    pub partial: PathBuf,
    pub status: String,
    pub kind: String,
}

pub struct Session {
    pub id: String,
    pub transfer_id: String,
    pub peer_alias: String,
    pub peer_fingerprint: String,
    pub peer_ip: std::net::IpAddr,
    pub files: Mutex<std::collections::BTreeMap<String, SessionFile>>,
    pub cancel: CancellationToken,
}

#[derive(Clone)]
pub struct SharedDiskFile {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    pub file_type: String,
    pub path: PathBuf,
}

pub struct BrowserRuntime {
    pub token: String,
    pub session_id: String,
    pub port: u16,
    pub url: String,
    pub files: Vec<SharedDiskFile>,
    pub lan_warning: Option<String>,
    pub cancel: CancellationToken,
}

impl BrowserRuntime {
    pub fn info(&self) -> BrowserSessionInfo {
        BrowserSessionInfo {
            token: self.token.clone(),
            port: self.port,
            session_id: self.session_id.clone(),
            url: self.url.clone(),
            lan_warning: self.lan_warning.clone(),
            files: self
                .files
                .iter()
                .map(|file| crate::models::SharedFileInfo {
                    id: file.id.clone(),
                    file_name: file.file_name.clone(),
                    size: file.size,
                    file_type: file.file_type.clone(),
                })
                .collect(),
        }
    }
}

pub enum Decision {
    Accepted,
    Rejected,
}

/// Paramètres de démarrage. Un dossier de données neuf repart des valeurs ici ;
/// au lancement suivant, les réglages SQLite priment (sauf `force_alias`).
/// Appelé quand un fichier reçu est complet sur le disque.
/// Sur Android, la coque Tauri s'en sert pour le copier vers Téléchargements
/// via MediaStore. Le cœur ne connaît pas Android.
pub type SavedFileHook = Arc<dyn Fn(&Path, &str) + Send + Sync>;

pub struct NodeConfig {
    pub data_dir: PathBuf,
    pub download_dir: PathBuf,
    pub alias: String,
    pub force_alias: Option<String>,
    pub https_port: u16,
    pub enable_multicast: bool,
    pub multicast_port: u16,
    pub ask_confirmation: bool,
    pub visible: bool,
    pub chunk_delay: Duration,
    pub on_file_saved: Option<SavedFileHook>,
}

pub struct NodeInner {
    pub identity: Identity,
    pub data_dir: PathBuf,
    pub settings: RwLock<Settings>,
    pub store: Store,
    pub peers: RwLock<HashMap<String, Peer>>,
    pub pending: Mutex<HashMap<String, Pending>>,
    pub sessions: Mutex<HashMap<String, std::sync::Arc<Session>>>,
    pub transfers: RwLock<HashMap<String, TransferSnapshot>>,
    pub tokens: Mutex<HashMap<String, CancellationToken>>,
    pub clocks: Mutex<HashMap<String, Instant>>,
    pub emit_marks: Mutex<HashMap<String, Instant>>,
    pub events: broadcast::Sender<AppEvent>,
    pub cancel: CancellationToken,
    pub https_port: AtomicU16,
    pub local_ip: RwLock<Option<Ipv4Addr>>,
    pub ssid: RwLock<Option<String>>,
    pub browser: Mutex<Option<BrowserRuntime>>,
    /// Vrai tant qu'une réception HTTPS est réservée (dialogue ou transfert).
    pub accepting: AtomicBool,
    pub enable_multicast: bool,
    pub multicast_port: u16,
    pub chunk_delay: Duration,
    pub verifying: Mutex<HashSet<String>>,
    pub probe_block: Mutex<HashMap<String, Instant>>,
    pub on_file_saved: Option<SavedFileHook>,
}

fn write_lock<T>(lock: &RwLock<T>) -> std::sync::RwLockWriteGuard<'_, T> {
    lock.write().unwrap_or_else(|error| error.into_inner())
}

fn read_lock<T>(lock: &RwLock<T>) -> std::sync::RwLockReadGuard<'_, T> {
    lock.read().unwrap_or_else(|error| error.into_inner())
}

fn mutex<T>(lock: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(|error| error.into_inner())
}

impl NodeInner {
    pub fn emit(&self, event: AppEvent) {
        let _ = self.events.send(event);
    }

    pub fn settings_snapshot(&self) -> Settings {
        read_lock(&self.settings).clone()
    }

    pub fn https_port(&self) -> u16 {
        self.https_port.load(Ordering::SeqCst)
    }

    pub fn is_visible(&self) -> bool {
        self.settings_snapshot().visible
    }

    /// `mime` est le type annoncé (par exemple `image/jpeg`).
    pub fn note_saved_file(&self, path: &Path, mime: &str) {
        if let Some(hook) = &self.on_file_saved {
            hook(path, mime);
        }
    }

    pub fn download_dir(&self) -> PathBuf {
        PathBuf::from(self.settings_snapshot().download_dir)
    }

    pub fn announcement(&self, announce: bool) -> DeviceAnnouncement {
        let settings = self.settings_snapshot();
        let sharing = mutex(&self.browser).is_some();
        DeviceAnnouncement {
            alias: settings.alias,
            version: PROTOCOL_VERSION.into(),
            device_model: device_model(),
            device_type: device_type(),
            fingerprint: self.identity.fingerprint.clone(),
            port: self.https_port(),
            protocol: "https".into(),
            download: sharing,
            announce: Some(announce),
        }
    }

    /// Fiche renvoyée en HTTP, sans le drapeau multicast `announce`.
    pub fn info_dto(&self) -> DeviceAnnouncement {
        let mut info = self.announcement(false);
        info.announce = None;
        info
    }

    pub fn local_device(&self) -> LocalDevice {
        let settings = self.settings_snapshot();
        LocalDevice {
            alias: settings.alias,
            fingerprint: self.identity.fingerprint.clone(),
            trust_code: self.identity.trust_code.clone(),
            port: self.https_port(),
            device_model: device_model(),
            device_type: device_type(),
            local_ip: read_lock(&self.local_ip).map(|ip| ip.to_string()),
            ssid: read_lock(&self.ssid).clone(),
            protocol_version: PROTOCOL_VERSION.into(),
        }
    }

    pub fn update_settings(&self, mut settings: Settings) -> Result<Settings> {
        let alias = settings.alias.trim().to_string();
        if alias.is_empty() {
            return Err(PontError::Message(
                "Le nom de l'appareil est vide.".into(),
            ));
        }
        settings.alias = alias;
        if settings.theme != "light" && settings.theme != "dark" && settings.theme != "system" {
            settings.theme = "system".into();
        }
        if settings.language.trim().is_empty() {
            settings.language = "fr".into();
        }
        std::fs::create_dir_all(&settings.download_dir)?;
        self.store.save_settings(&settings)?;
        *write_lock(&self.settings) = settings.clone();
        Ok(settings)
    }

    pub fn peer_list(&self) -> Vec<Peer> {
        let mut peers: Vec<Peer> = read_lock(&self.peers)
            .values()
            .filter(|peer| peer.verified)
            .cloned()
            .collect();
        peers.sort_by(|left, right| {
            left.alias
                .to_lowercase()
                .cmp(&right.alias.to_lowercase())
        });
        peers
    }

    pub fn peer_by_fingerprint(&self, fingerprint: &str) -> Result<Peer> {
        read_lock(&self.peers)
            .get(fingerprint)
            .cloned()
            .ok_or(PontError::PeerNotFound)
    }

    pub fn has_verified_peer(&self, fingerprint: &str) -> bool {
        read_lock(&self.peers)
            .get(fingerprint)
            .map(|peer| peer.verified)
            .unwrap_or(false)
    }

    pub fn upsert_peer(&self, peer: Peer) {
        let fingerprint = peer.fingerprint.clone();
        let changed = {
            let mut peers = write_lock(&self.peers);
            let changed = match peers.get(&fingerprint) {
                Some(existing) => {
                    existing.alias != peer.alias
                        || existing.ip != peer.ip
                        || existing.port != peer.port
                        || existing.manual != peer.manual
                }
                None => true,
            };
            if let Some(existing) = peers.get_mut(&fingerprint) {
                existing.alias = peer.alias;
                existing.trust_code = peer.trust_code;
                existing.port = peer.port;
                existing.protocol = peer.protocol;
                existing.device_model = peer.device_model;
                existing.device_type = peer.device_type;
                existing.ip = peer.ip;
                existing.last_seen_ms = peer.last_seen_ms;
                existing.verified = true;
                if peer.manual {
                    existing.manual = true;
                }
            } else {
                peers.insert(fingerprint, peer);
            }
            changed
        };
        if changed {
            self.emit_peers();
        }
    }

    pub fn touch_peer(&self, fingerprint: &str) {
        if let Some(peer) = write_lock(&self.peers).get_mut(fingerprint) {
            peer.last_seen_ms = now_ms();
        }
    }

    pub fn prune_peers(&self) {
        let now = now_ms();
        let removed = {
            let mut peers = write_lock(&self.peers);
            let before = peers.len();
            peers.retain(|_, peer| peer.manual || now.saturating_sub(peer.last_seen_ms) < 12_000);
            before != peers.len()
        };
        if removed {
            self.emit_peers();
        }
    }

    pub fn emit_peers(&self) {
        self.emit(AppEvent::Peers(self.peer_list()));
    }

    pub fn probe_blocked(&self, fingerprint: &str) -> bool {
        mutex(&self.probe_block)
            .get(fingerprint)
            .map(|until| Instant::now() < *until)
            .unwrap_or(false)
    }

    pub fn block_probe(&self, fingerprint: &str) {
        mutex(&self.probe_block).insert(
            fingerprint.to_string(),
            Instant::now() + Duration::from_secs(8),
        );
    }

    pub fn remember(
        &self,
        direction: &str,
        peer_alias: &str,
        peer_fingerprint: &str,
        file_name: &str,
        size: u64,
        status: &str,
        kind: &str,
    ) {
        if let Err(error) = self.store.insert_history(
            direction,
            peer_alias,
            peer_fingerprint,
            file_name,
            size,
            status,
            kind,
        ) {
            tracing::warn!("historique non enregistré : {error}");
        }
    }

    pub fn history(&self) -> Result<Vec<HistoryEntry>> {
        self.store.list_history()
    }

    pub fn try_acquire_receiver(&self) -> bool {
        self.accepting
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_ok()
    }

    pub fn release_receiver(&self) {
        self.accepting.store(false, Ordering::SeqCst);
    }

    pub fn pending_requests(&self) -> Vec<IncomingRequest> {
        mutex(&self.pending)
            .values()
            .map(|pending| pending.request.clone())
            .collect()
    }

    /// Attend le choix de l'utilisateur, ou accepte tout de suite si la confirmation est coupée.
    pub async fn confirm(&self, request: IncomingRequest) -> Decision {
        if !self.settings_snapshot().ask_confirmation {
            return Decision::Accepted;
        }
        let (tx, rx) = oneshot::channel();
        let id = request.id.clone();
        mutex(&self.pending).insert(
            id.clone(),
            Pending {
                request: request.clone(),
                tx,
            },
        );
        self.emit(AppEvent::Incoming(request));
        let mut cleanup = PendingCleanup {
            node: self,
            id: id.clone(),
            active: true,
        };
        let outcome = match tokio::time::timeout(Duration::from_secs(120), rx).await {
            Ok(Ok(true)) => Decision::Accepted,
            _ => Decision::Rejected,
        };
        cleanup.active = false;
        mutex(&self.pending).remove(&id);
        self.emit(AppEvent::IncomingClosed { request_id: id });
        outcome
    }

    pub fn decide(&self, id: &str, accept: bool) -> Result<()> {
        let pending = mutex(&self.pending)
            .remove(id)
            .ok_or(PontError::RequestNotFound)?;
        pending
            .tx
            .send(accept)
            .map_err(|_| PontError::RequestNotFound)?;
        Ok(())
    }

    pub fn open_transfer(&self, snapshot: TransferSnapshot, token: CancellationToken) {
        let id = snapshot.id.clone();
        mutex(&self.tokens).insert(id.clone(), token);
        mutex(&self.clocks).insert(id.clone(), Instant::now());
        write_lock(&self.transfers).insert(id, snapshot.clone());
        self.emit(AppEvent::Transfer(snapshot));
    }

    pub fn set_session_id(&self, transfer_id: &str, session_id: &str) {
        if let Some(transfer) = write_lock(&self.transfers).get_mut(transfer_id) {
            transfer.session_id = Some(session_id.to_string());
        }
    }

    pub fn transfer(&self, id: &str) -> Option<TransferSnapshot> {
        read_lock(&self.transfers).get(id).cloned()
    }

    pub fn transfers(&self) -> Vec<TransferSnapshot> {
        read_lock(&self.transfers).values().cloned().collect()
    }

    pub fn add_bytes(&self, transfer_id: &str, file_id: &str, count: u64) {
        let snapshot = {
            let mut transfers = write_lock(&self.transfers);
            let Some(transfer) = transfers.get_mut(transfer_id) else {
                return;
            };
            if transfer.status == "cancelled" {
                return;
            }
            transfer.status = "transferring".into();
            transfer.bytes_done = transfer.bytes_done.saturating_add(count);
            if let Some(file) = transfer.files.iter_mut().find(|file| file.id == file_id) {
                file.transferred = file.transferred.saturating_add(count);
                if file.status == "waiting" || file.status == "active" {
                    file.status = "active".into();
                }
            }
            let started = mutex(&self.clocks)
                .get(transfer_id)
                .copied()
                .unwrap_or_else(Instant::now);
            let elapsed = started.elapsed().as_secs_f64().max(0.05);
            transfer.speed_bps = transfer.bytes_done as f64 / elapsed;
            let remaining = transfer.bytes_total.saturating_sub(transfer.bytes_done);
            transfer.eta_seconds = if transfer.speed_bps > 1.0 {
                Some((remaining as f64 / transfer.speed_bps) as u64)
            } else {
                None
            };
            let due = {
                let mut marks = mutex(&self.emit_marks);
                let ready = marks
                    .get(transfer_id)
                    .map(|instant| instant.elapsed() >= Duration::from_millis(150))
                    .unwrap_or(true);
                if ready {
                    marks.insert(transfer_id.to_string(), Instant::now());
                }
                ready
            };
            if due {
                Some(transfer.clone())
            } else {
                None
            }
        };
        if let Some(snapshot) = snapshot {
            self.emit(AppEvent::Transfer(snapshot));
        }
    }

    pub fn mark_file(&self, transfer_id: &str, file_id: &str, status: &str) {
        let snapshot = {
            let mut transfers = write_lock(&self.transfers);
            let Some(transfer) = transfers.get_mut(transfer_id) else {
                return;
            };
            if let Some(file) = transfer.files.iter_mut().find(|file| file.id == file_id) {
                file.status = status.to_string();
                if status == "done" {
                    file.transferred = file.size;
                }
            }
            transfer.clone()
        };
        self.emit(AppEvent::Transfer(snapshot));
    }

    pub fn finish_transfer(&self, transfer_id: &str, status: &str, error: Option<String>) {
        let Some(snapshot) = ({
            let mut transfers = write_lock(&self.transfers);
            let Some(transfer) = transfers.get_mut(transfer_id) else {
                return;
            };
            if transfer.status == "cancelled" && status != "cancelled" {
                return;
            }
            transfer.status = status.to_string();
            transfer.error = error;
            transfer.eta_seconds = None;
            if status == "done" {
                transfer.bytes_done = transfer.bytes_total;
                for file in &mut transfer.files {
                    if file.status != "error" {
                        file.status = "done".into();
                        file.transferred = file.size;
                    }
                }
            }
            if status == "cancelled" || status == "refused" || status == "error" {
                for file in &mut transfer.files {
                    if file.status != "done" {
                        file.status = status.to_string();
                    }
                }
            }
            Some(transfer.clone())
        }) else {
            return;
        };
        mutex(&self.tokens).remove(transfer_id);
        self.emit(AppEvent::Transfer(snapshot));
    }

    pub fn cancel_local(&self, transfer_id: &str) {
        if let Some(token) = mutex(&self.tokens).get(transfer_id) {
            token.cancel();
        }
    }

    pub fn insert_session(&self, session: std::sync::Arc<Session>) {
        mutex(&self.sessions).insert(session.id.clone(), session);
    }

    pub fn session(&self, id: &str) -> Option<std::sync::Arc<Session>> {
        mutex(&self.sessions).get(id).cloned()
    }

    /// Termine une réception et libère l'appareil pour la suivante.
    pub fn close_session(&self, session_id: &str, status: &str) {
        let Some(session) = mutex(&self.sessions).remove(session_id) else {
            return;
        };
        session.cancel.cancel();
        let files = mutex(&session.files);
        for file in files.values() {
            if file.status == "done" {
                continue;
            }
            let _ = std::fs::remove_file(&file.partial);
            let history_status = if status == "done" { "cancelled" } else { status };
            self.remember(
                "in",
                &session.peer_alias,
                &session.peer_fingerprint,
                &file.meta.file_name,
                file.meta.size,
                history_status,
                &file.kind,
            );
        }
        drop(files);
        self.finish_transfer(&session.transfer_id, status, None);
        self.release_receiver();
    }
}

struct PendingCleanup<'a> {
    node: &'a NodeInner,
    id: String,
    active: bool,
}

impl Drop for PendingCleanup<'_> {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        mutex(&self.node.pending).remove(&self.id);
        self.node.emit(AppEvent::IncomingClosed {
            request_id: self.id.clone(),
        });
    }
}

pub fn file_progress_list(files: &std::collections::BTreeMap<String, FileDto>) -> Vec<FileProgress> {
    files
        .values()
        .map(|file| FileProgress {
            id: file.id.clone(),
            file_name: file.file_name.clone(),
            size: file.size,
            transferred: 0,
            status: "waiting".into(),
        })
        .collect()
}
