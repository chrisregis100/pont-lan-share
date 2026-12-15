//! Erreurs du cœur réseau. Les variantes métier (refus, annulation, empreinte)
//! permettent à l'interface d'afficher un message précis.

use axum::extract::multipart::MultipartError;

/// Résultat du cœur Pont.
pub type Result<T> = std::result::Result<T, PontError>;

/// Erreur récupérable d'un transfert, d'une découverte ou du stockage.
#[derive(Debug, thiserror::Error)]
pub enum PontError {
    #[error("entrée/sortie : {0}")]
    Io(#[from] std::io::Error),
    #[error("json : {0}")]
    Json(#[from] serde_json::Error),
    #[error("base de données : {0}")]
    Db(#[from] rusqlite::Error),
    #[error("http : {0}")]
    Http(#[from] reqwest::Error),
    #[error("certificat : {0}")]
    Cert(String),
    #[error("tls : {0}")]
    Tls(String),
    #[error("le destinataire a refusé le transfert")]
    Rejected,
    #[error("le destinataire est déjà occupé par un autre transfert")]
    Busy,
    #[error("transfert annulé")]
    Cancelled,
    #[error("empreinte du certificat inattendue")]
    FingerprintMismatch,
    #[error("somme SHA-256 différente")]
    ChecksumMismatch,
    #[error("jeton de fichier invalide")]
    InvalidToken,
    #[error("appareil introuvable")]
    PeerNotFound,
    #[error("demande introuvable ou expirée")]
    RequestNotFound,
    #[error("session introuvable")]
    SessionNotFound,
    #[error("{0}")]
    Message(String),
}

impl From<rcgen::Error> for PontError {
    fn from(value: rcgen::Error) -> Self {
        Self::Cert(value.to_string())
    }
}

impl From<rustls::Error> for PontError {
    fn from(value: rustls::Error) -> Self {
        Self::Tls(value.to_string())
    }
}

impl From<MultipartError> for PontError {
    fn from(value: MultipartError) -> Self {
        Self::Message(value.to_string())
    }
}
