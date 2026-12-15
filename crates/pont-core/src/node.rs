//! Point d'entrée du nœud : identité, stockage, serveur, découverte.
//!
//! L'interface Tauri ne parle qu'à `Node`. Les tests d'intégration aussi.

use std::net::IpAddr;

use futures::StreamExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::broadcast;

use crate::client::{probe_peer, send_files};
use crate::error::{PontError, Result};
use crate::hotspot::direct_connection_plan;
use crate::models::{
    AppEvent, BrowserSessionInfo, HistoryEntry, HotspotPlan, IncomingRequest, LocalDevice,
    OutgoingFile, Peer, Settings, TransferSnapshot,
};
use crate::protocol::{PairingPayload, DEFAULT_PORT};
use crate::security::{self, ensure_crypto};
use crate::state::{NodeConfig, NodeInner};
use crate::storage::Store;
use crate::util::{current_ssid, guess_mime, pick_ipv4, random_id, sanitize_filename};

/// Un appareil Pont en cours d'exécution. Cloner le `Node` partage le même état.
#[derive(Clone)]
pub struct Node {
    inner: Arc<NodeInner>,
}

impl Node {
    pub async fn start(config: NodeConfig) -> Result<Self> {
        ensure_crypto();
        std::fs::create_dir_all(&config.data_dir)?;
        std::fs::create_dir_all(&config.download_dir)?;
        let identity = security::load_or_create(&config.data_dir)?;
        let store = Store::open(&config.data_dir.join("pont.db"))?;
        let mut settings = if let Some(saved) = store.load_settings()? {
            saved
        } else {
            Settings {
                alias: config.alias.clone(),
                download_dir: config.download_dir.to_string_lossy().to_string(),
                ask_confirmation: config.ask_confirmation,
                visible: config.visible,
                theme: "system".into(),
                language: "fr".into(),
                launch_at_startup: false,
                welcome_done: false,
            }
        };
        if let Some(alias) = &config.force_alias {
            settings.alias = alias.clone();
        }
        if settings.download_dir.trim().is_empty() {
            settings.download_dir = config.download_dir.to_string_lossy().to_string();
        }
        store.save_settings(&settings)?;
        std::fs::create_dir_all(&settings.download_dir)?;

        let (events, _) = broadcast::channel(256);
        let local_ip = pick_ipv4();
        let inner = Arc::new(NodeInner {
            identity,
            data_dir: config.data_dir.clone(),
            settings: std::sync::RwLock::new(settings),
            store,
            peers: std::sync::RwLock::new(std::collections::HashMap::new()),
            pending: std::sync::Mutex::new(std::collections::HashMap::new()),
            sessions: std::sync::Mutex::new(std::collections::HashMap::new()),
            transfers: std::sync::RwLock::new(std::collections::HashMap::new()),
            tokens: std::sync::Mutex::new(std::collections::HashMap::new()),
            clocks: std::sync::Mutex::new(std::collections::HashMap::new()),
            emit_marks: std::sync::Mutex::new(std::collections::HashMap::new()),
            events,
            cancel: tokio_util::sync::CancellationToken::new(),
            https_port: std::sync::atomic::AtomicU16::new(0),
            local_ip: std::sync::RwLock::new(local_ip),
            ssid: std::sync::RwLock::new(current_ssid()),
            browser: std::sync::Mutex::new(None),
            accepting: std::sync::atomic::AtomicBool::new(false),
            enable_multicast: config.enable_multicast,
            multicast_port: config.multicast_port,
            chunk_delay: config.chunk_delay,
            verifying: std::sync::Mutex::new(std::collections::HashSet::new()),
            probe_block: std::sync::Mutex::new(std::collections::HashMap::new()),
            on_file_saved: config.on_file_saved,
        });

        let port = crate::server::spawn(inner.clone(), config.https_port).await?;
        inner
            .https_port
            .store(port, std::sync::atomic::Ordering::SeqCst);
        if config.enable_multicast {
            let discovery = inner.clone();
            tokio::spawn(async move {
                crate::discovery::run(discovery).await;
            });
        }
        tracing::info!(
            "Pont écoute en HTTPS sur le port {port} ({})",
            inner.identity.trust_code
        );
        Ok(Self { inner })
    }

    pub fn shutdown(&self) {
        self.inner.cancel.cancel();
        crate::browser::stop(&self.inner);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AppEvent> {
        self.inner.events.subscribe()
    }

    pub fn https_port(&self) -> u16 {
        self.inner.https_port()
    }

    pub fn fingerprint(&self) -> String {
        self.inner.identity.fingerprint.clone()
    }

    pub fn trust_code(&self) -> String {
        self.inner.identity.trust_code.clone()
    }

    pub fn local_device(&self) -> LocalDevice {
        self.inner.local_device()
    }

    pub fn settings(&self) -> Settings {
        self.inner.settings_snapshot()
    }

    pub fn update_settings(&self, settings: Settings) -> Result<Settings> {
        self.inner.update_settings(settings)
    }

    pub fn peers(&self) -> Vec<Peer> {
        self.inner.peer_list()
    }

    pub fn pending_requests(&self) -> Vec<IncomingRequest> {
        self.inner.pending_requests()
    }

    pub fn decide(&self, request_id: &str, accept: bool) -> Result<()> {
        self.inner.decide(request_id, accept)
    }

    pub fn transfers(&self) -> Vec<TransferSnapshot> {
        self.inner.transfers()
    }

    pub fn history(&self) -> Result<Vec<HistoryEntry>> {
        self.inner.history()
    }

    pub fn direct_plan(&self) -> HotspotPlan {
        direct_connection_plan()
    }

    pub fn qr_payload(&self) -> Result<String> {
        let device = self.local_device();
        let payload = PairingPayload {
            v: 1,
            alias: device.alias,
            ip: device.local_ip.unwrap_or_else(|| "127.0.0.1".into()),
            port: device.port,
            fingerprint: device.fingerprint,
            protocol: "https".into(),
        };
        Ok(serde_json::to_string(&payload)?)
    }

    pub async fn add_by_address(
        &self,
        ip: IpAddr,
        port: u16,
        expected_fingerprint: Option<String>,
    ) -> Result<Peer> {
        let expected = expected_fingerprint.as_deref();
        let mut peer = match probe_peer(&self.inner, ip, port, expected, true).await {
            Ok(peer) => peer,
            Err(register_error) => {
                probe_peer(&self.inner, ip, port, expected, false)
                    .await
                    .map_err(|info_error| {
                        PontError::Message(format!(
                            "appareil injoignable ({register_error} / {info_error})"
                        ))
                    })?
            }
        };
        peer.manual = true;
        peer.verified = true;
        self.inner.upsert_peer(peer.clone());
        Ok(peer)
    }

    pub async fn scan_subnet(&self) -> Result<Vec<Peer>> {
        let ip = self
            .inner
            .local_ip
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .or_else(pick_ipv4)
            .ok_or_else(|| PontError::Message("Aucune adresse locale.".into()))?;
        let hosts = crate::util::slash24_hosts(ip);
        let inner = self.inner.clone();
        let found: Vec<Peer> = futures::stream::iter(hosts)
            .map(|host| {
                let inner = inner.clone();
                async move {
                    probe_peer(&inner, IpAddr::V4(host), DEFAULT_PORT, None, true)
                        .await
                        .ok()
                }
            })
            .buffer_unordered(48)
            .filter_map(|peer| async move { peer })
            .collect()
            .await;
        for peer in found {
            self.inner.upsert_peer(peer);
        }
        Ok(self.peers())
    }

    pub async fn send_paths(
        &self,
        fingerprint: &str,
        paths: Vec<PathBuf>,
    ) -> Result<TransferSnapshot> {
        let peer = self.inner.peer_by_fingerprint(fingerprint)?;
        let mut files = Vec::new();
        for path in paths {
            let name = path
                .file_name()
                .and_then(|value| value.to_str())
                .unwrap_or("fichier");
            let file_name = sanitize_filename(name);
            let file_type = guess_mime(&file_name);
            files.push(OutgoingFile {
                path,
                file_name,
                kind: crate::util::file_kind(&file_type),
                file_type,
                preview: None,
            });
        }
        send_files(self.inner.clone(), peer, files).await
    }

    pub async fn send_text(&self, fingerprint: &str, text: &str) -> Result<TransferSnapshot> {
        let text = text.trim();
        if text.is_empty() {
            return Err(PontError::Message("Le texte est vide.".into()));
        }
        let directory = self.inner.data_dir.join("outgoing");
        tokio::fs::create_dir_all(&directory).await?;
        let label = text.lines().next().unwrap_or("message").trim();
        let mut short: String = label.chars().take(48).collect();
        if short.is_empty() {
            short = "message".into();
        }
        let safe = sanitize_filename(&short);
        let file_name = if safe.to_ascii_lowercase().ends_with(".txt") {
            safe
        } else {
            format!("{safe}.txt")
        };
        let path = directory.join(format!("{}.txt", random_id()));
        tokio::fs::write(&path, text.as_bytes()).await?;
        let preview = Some(text.chars().take(2000).collect::<String>());
        let peer = self.inner.peer_by_fingerprint(fingerprint)?;
        send_files(
            self.inner.clone(),
            peer,
            vec![OutgoingFile {
                path,
                file_name,
                file_type: "text/plain".into(),
                preview,
                kind: "text".into(),
            }],
        )
        .await
    }

    pub fn cancel_transfer(&self, transfer_id: &str) -> Result<()> {
        self.inner.cancel_local(transfer_id);
        if let Some(transfer) = self.inner.transfer(transfer_id) {
            if let Some(session_id) = transfer.session_id.clone() {
                if self.inner.session(&session_id).is_some() {
                    self.inner.close_session(&session_id, "cancelled");
                }
            }
        }
        if self.inner.session(transfer_id).is_some() {
            self.inner.close_session(transfer_id, "cancelled");
        }
        self.inner.finish_transfer(transfer_id, "cancelled", None);
        Ok(())
    }

    pub async fn start_browser_share(
        &self,
        paths: Vec<PathBuf>,
    ) -> Result<BrowserSessionInfo> {
        crate::browser::start(&self.inner, paths).await
    }

    pub fn stop_browser_share(&self) {
        crate::browser::stop(&self.inner);
    }

    pub fn browser_session(&self) -> Option<BrowserSessionInfo> {
        self.inner
            .browser
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .map(|runtime| runtime.info())
    }

    /// Chemins encore servis par le partage navigateur. Le cache d'envoi
    /// Android ne doit pas les effacer tant que la session est ouverte.
    pub fn shared_file_paths(&self) -> Vec<PathBuf> {
        self.inner
            .browser
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .map(|runtime| runtime.files.iter().map(|file| file.path.clone()).collect())
            .unwrap_or_default()
    }
}

impl NodeConfig {
    pub fn new(data_dir: impl Into<PathBuf>, download_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
            download_dir: download_dir.into(),
            alias: "Pont".into(),
            force_alias: None,
            https_port: 0,
            enable_multicast: false,
            multicast_port: crate::protocol::MULTICAST_PORT,
            ask_confirmation: true,
            visible: true,
            chunk_delay: Duration::ZERO,
            on_file_saved: None,
        }
    }
}

/// Petit aide pour les binaires et l'application : lit un chemin et devine le type.
pub fn describe_path(path: &Path) -> Result<(String, u64, String)> {
    let meta = std::fs::metadata(path)?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("fichier");
    let file_name = sanitize_filename(name);
    Ok((file_name.clone(), meta.len(), guess_mime(&file_name)))
}
