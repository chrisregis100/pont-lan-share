//! Modèles partagés entre le cœur, les commandes Tauri et l'interface.
//! Les champs sont en camelCase côté JSON pour le frontend TypeScript.

use serde::{Deserialize, Serialize};

use crate::protocol::FileDto;

/// Réglages persistés sur l'appareil.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub alias: String,
    pub download_dir: String,
    pub ask_confirmation: bool,
    pub visible: bool,
    /// `light`, `dark` ou `system`.
    pub theme: String,
    pub language: String,
    pub launch_at_startup: bool,
    pub welcome_done: bool,
}

/// Cet appareil, tel que l'interface l'affiche dans l'en-tête.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalDevice {
    pub alias: String,
    pub fingerprint: String,
    pub trust_code: String,
    pub port: u16,
    pub device_model: String,
    pub device_type: String,
    pub local_ip: Option<String>,
    pub ssid: Option<String>,
    pub protocol_version: String,
}

/// Appareil découvert ou ajouté à la main.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Peer {
    pub alias: String,
    pub fingerprint: String,
    pub trust_code: String,
    pub port: u16,
    pub protocol: String,
    pub device_model: String,
    pub device_type: String,
    pub ip: String,
    pub last_seen_ms: u64,
    pub manual: bool,
    pub verified: bool,
}

/// Demande affichée dans la feuille « Accepter / Refuser ».
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingRequest {
    pub id: String,
    pub alias: String,
    pub fingerprint: String,
    pub trust_code: String,
    pub device_model: String,
    pub device_type: String,
    pub files: Vec<FileDto>,
    pub total_size: u64,
    pub from_browser: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileProgress {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    pub transferred: u64,
    /// `waiting`, `active`, `done`, `error`, `cancelled`.
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferSnapshot {
    pub id: String,
    pub session_id: Option<String>,
    /// `in` ou `out`.
    pub direction: String,
    pub peer_alias: String,
    pub peer_fingerprint: String,
    /// `preparing`, `transferring`, `done`, `refused`, `cancelled`, `error`.
    pub status: String,
    pub files: Vec<FileProgress>,
    pub bytes_done: u64,
    pub bytes_total: u64,
    pub speed_bps: f64,
    pub eta_seconds: Option<u64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub direction: String,
    pub peer_alias: String,
    pub peer_fingerprint: String,
    pub file_name: String,
    pub size: u64,
    pub status: String,
    /// `file` ou `text`.
    pub kind: String,
    pub created_at: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedFileInfo {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    pub file_type: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserSessionInfo {
    pub token: String,
    pub port: u16,
    pub session_id: String,
    pub url: String,
    pub files: Vec<SharedFileInfo>,
    /// Présent quand l'adresse du QR n'est pas joignable depuis un téléphone.
    pub lan_warning: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotStep {
    pub title: String,
    pub body: String,
}

/// Plan affiché par l'écran « Pas de Wi-Fi commun ».
/// `implemented` est faux tant que le plugin Android n'est pas branché.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotspotPlan {
    pub mode: String,
    pub implemented: bool,
    /// `qr`, `manual` ou `stub`.
    pub variant: String,
    pub ssid: Option<String>,
    pub password: Option<String>,
    pub wifi_qr: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub intro: String,
    pub steps: Vec<HotspotStep>,
    pub footnote: String,
    pub primary_label: String,
    pub skeleton_note: Option<String>,
}

/// Événement poussé vers l'interface (canal broadcast, puis Tauri).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum AppEvent {
    #[serde(rename = "peers")]
    Peers(Vec<Peer>),
    #[serde(rename = "incoming")]
    Incoming(IncomingRequest),
    #[serde(rename = "incoming-closed")]
    IncomingClosed { #[serde(rename = "requestId")] request_id: String },
    #[serde(rename = "transfer")]
    Transfer(TransferSnapshot),
    #[serde(rename = "browser")]
    Browser(Option<BrowserSessionInfo>),
}

/// Fichier à envoyer, déjà sur le disque. Le texte est d'abord écrit dans un temporaire.
#[derive(Clone, Debug)]
pub struct OutgoingFile {
    pub path: std::path::PathBuf,
    pub file_name: String,
    pub file_type: String,
    pub preview: Option<String>,
    pub kind: String,
}
