//! Types du fil, alignés sur la spécification publique LocalSend Protocol v2.
//!
//! L'implémentation est originale : aucun code du projet LocalSend (GPL-3.0)
//! n'est repris. Les noms de champs (`deviceModel`, `sessionId`, …) sont ceux
//! du protocole, en camelCase, pour qu'un client compatible puisse parler à Pont.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PROTOCOL_VERSION: &str = "2.0";
pub const DEFAULT_PORT: u16 = 53317;
pub const MULTICAST_ADDR: &str = "224.0.0.167";
pub const MULTICAST_PORT: u16 = 53317;

fn default_version() -> String {
    PROTOCOL_VERSION.into()
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn default_protocol() -> String {
    "https".into()
}

fn default_true() -> bool {
    true
}

/// Annonce UDP ou fiche d'identité renvoyée par `/info` et `/register`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DeviceAnnouncement {
    pub alias: String,
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default)]
    pub device_model: String,
    #[serde(default)]
    pub device_type: String,
    pub fingerprint: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_protocol")]
    pub protocol: String,
    #[serde(default = "default_true")]
    pub download: bool,
    /// Présent sur le multicast. `true` demande aux autres d'y répondre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub announce: Option<bool>,
}

/// Métadonnées d'un fichier, avant l'envoi des octets.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FileDto {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    pub file_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

/// `POST /api/localsend/v2/prepare-upload`
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrepareUploadRequest {
    pub info: DeviceAnnouncement,
    pub files: BTreeMap<String, FileDto>,
}

/// Réponse : un jeton par fichier accepté.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PrepareUploadResponse {
    pub session_id: String,
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadQuery {
    pub session_id: String,
    pub file_id: String,
    pub token: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelQuery {
    pub session_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadQuery {
    pub session_id: String,
    pub file_id: String,
}

/// Contenu du QR « mon appareil ». Ce n'est pas un champ LocalSend :
/// c'est le raccourci Pont pour l'ajout manuel quand le multicast échoue.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PairingPayload {
    pub v: u8,
    pub alias: String,
    pub ip: String,
    pub port: u16,
    pub fingerprint: String,
    pub protocol: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn announcement_roundtrip_matches_localsend_shape() {
        let raw = r#"{
            "alias": "Nice Orange",
            "version": "2.0",
            "deviceModel": "Linux",
            "deviceType": "desktop",
            "fingerprint": "abc123",
            "port": 53317,
            "protocol": "https",
            "download": false,
            "announce": true
        }"#;
        let parsed: DeviceAnnouncement = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.alias, "Nice Orange");
        assert_eq!(parsed.device_model, "Linux");
        assert_eq!(parsed.announce, Some(true));
        let back = serde_json::to_value(&parsed).unwrap();
        assert_eq!(back["deviceType"], "desktop");
        assert_eq!(back["announce"], true);
    }

    #[test]
    fn prepare_upload_keeps_file_map() {
        let raw = r#"{
            "info": {
                "alias": "PC de Régis",
                "fingerprint": "aa11bb22",
                "port": 53317
            },
            "files": {
                "f1": {
                    "id": "f1",
                    "fileName": "notes-cours.pdf",
                    "size": 1048576,
                    "fileType": "application/pdf",
                    "sha256": "deadbeef"
                }
            }
        }"#;
        let parsed: PrepareUploadRequest = serde_json::from_str(raw).unwrap();
        assert_eq!(parsed.files["f1"].file_name, "notes-cours.pdf");
        assert_eq!(parsed.files["f1"].size, 1_048_576);
        assert_eq!(parsed.info.protocol, "https");
    }
}
