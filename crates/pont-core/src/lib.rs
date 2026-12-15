//! Cœur de Pont : transfert de fichiers de pair à pair sur le réseau local.
//!
//! Rien ici ne contacte Internet. Un appareil annonce sa présence en UDP,
//! puis les fichiers circulent en HTTPS vers le receveur, qui décide d'accepter.
//!
//! Modules :
//! - [`security`] certificat auto-signé et code de confiance
//! - [`discovery`] multicast
//! - [`server`] API du receveur
//! - [`client`] envoi en flux
//! - [`browser`] page sans installation
//! - [`storage`] historique SQLite

#![forbid(unsafe_code)]

pub mod browser;
pub mod client;
pub mod discovery;
pub mod error;
pub mod hotspot;
pub mod models;
pub mod node;
pub mod protocol;
pub mod security;
pub mod server;
pub mod state;
pub mod storage;
pub mod util;

pub use error::{PontError, Result};
pub use hotspot::{direct_connection_plan, wifi_qr};
pub use models::*;
pub use node::{describe_path, Node};
pub use protocol::*;
pub use security::pinned_client;
pub use state::NodeConfig;
pub use util::{hash_bytes, hash_file, sanitize_filename, trust_code_from, STREAM_CHUNK_SIZE};
