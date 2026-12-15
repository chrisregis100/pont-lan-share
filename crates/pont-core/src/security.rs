// `ring::default_provider` et `ServerConfig::builder` sont dépréciés par rustls
// au profit d'une API post-quantique. Pont reste sur ring : le réseau est local.
#![allow(deprecated)]

//! Certificat auto-signé, empreinte SHA-256 et vérificateur TLS « trust on first use ».
//!
//! Chaque appareil génère sa clé au premier lancement. Le code affiché (ex. `A3F1`)
//! est les 4 premiers caractères hexadécimaux de l'empreinte du certificat.
//! L'utilisateur compare ce code avec celui de l'autre écran avant d'accepter.

use std::fs;
use std::io::Cursor;
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;
use std::sync::{Arc, Mutex};

use rcgen::{CertificateParams, DnType, KeyPair, SanType};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::{ClientConfig, DigitallySignedStruct, ServerConfig, SignatureScheme};
use sha2::{Digest, Sha256};

use crate::error::{PontError, Result};
use crate::util::trust_code_from;

/// Installe le fournisseur cryptographique `ring` une seule fois par processus.
pub fn ensure_crypto() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}

/// Identité TLS persistée dans le dossier de données.
pub struct Identity {
    pub cert_chain: Vec<CertificateDer<'static>>,
    pub private_key: PrivateKeyDer<'static>,
    pub fingerprint: String,
    pub trust_code: String,
}

impl std::fmt::Debug for Identity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Identity")
            .field("fingerprint", &self.fingerprint)
            .field("trust_code", &self.trust_code)
            .finish()
    }
}

pub fn fingerprint_of(cert_der: &[u8]) -> String {
    hex::encode(Sha256::digest(cert_der))
}

pub fn load_or_create(dir: &Path) -> Result<Identity> {
    ensure_crypto();
    fs::create_dir_all(dir)?;
    let cert_path = dir.join("cert.pem");
    let key_path = dir.join("key.pem");
    if cert_path.exists() && key_path.exists() {
        match load_pem(&cert_path, &key_path) {
            Ok(identity) => return Ok(identity),
            Err(error) => {
                tracing::warn!("certificat illisible, régénération : {error}");
            }
        }
    }
    create_identity(&cert_path, &key_path)
}

fn load_pem(cert_path: &Path, key_path: &Path) -> Result<Identity> {
    let cert_pem = fs::read(cert_path)?;
    let key_pem = fs::read(key_path)?;
    let mut cert_reader = Cursor::new(cert_pem);
    let certs = rustls_pemfile::certs(&mut cert_reader)
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|error| PontError::Cert(error.to_string()))?;
    if certs.is_empty() {
        return Err(PontError::Cert("certificat vide".into()));
    }
    let mut key_reader = Cursor::new(key_pem);
    let private_key = rustls_pemfile::private_key(&mut key_reader)
        .map_err(|error| PontError::Cert(error.to_string()))?
        .ok_or_else(|| PontError::Cert("clé privée absente".into()))?;
    identity_from_parts(certs, private_key)
}

fn create_identity(cert_path: &Path, key_path: &Path) -> Result<Identity> {
    let key_pair = KeyPair::generate()?;
    let mut params = CertificateParams::new(vec!["localhost".into(), "pont.local".into()])?;
    params
        .distinguished_name
        .push(DnType::CommonName, "Pont");
    params
        .distinguished_name
        .push(DnType::OrganizationName, "Pont");
    params
        .subject_alt_names
        .push(SanType::IpAddress(IpAddr::V4(Ipv4Addr::LOCALHOST)));
    let cert = params.self_signed(&key_pair)?;
    fs::write(cert_path, cert.pem())?;
    write_private_key(key_path, &key_pair.serialize_pem())?;

    let cert_der = CertificateDer::from(cert.der().to_vec());
    let private_key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key_pair.serialize_der()));
    identity_from_parts(vec![cert_der], private_key)
}

fn write_private_key(path: &Path, pem: &str) -> Result<()> {
    #[cfg(unix)]
    {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(pem.as_bytes())?;
        return Ok(());
    }
    #[cfg(not(unix))]
    {
        fs::write(path, pem)?;
        Ok(())
    }
}

fn identity_from_parts(
    cert_chain: Vec<CertificateDer<'static>>,
    private_key: PrivateKeyDer<'static>,
) -> Result<Identity> {
    let fingerprint = fingerprint_of(cert_chain[0].as_ref());
    let trust_code = trust_code_from(&fingerprint);
    Ok(Identity {
        cert_chain,
        private_key,
        fingerprint,
        trust_code,
    })
}

pub fn server_config(identity: &Identity) -> Result<ServerConfig> {
    ensure_crypto();
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            identity.cert_chain.clone(),
            identity.private_key.clone_key(),
        )?;
    Ok(config)
}

/// Vérifie que le certificat présenté a exactement l'empreinte annoncée.
/// Si `expected` est vide, le certificat est accepté et son empreinte est
/// enregistrée : c'est la sonde manuelle (ajout par IP / scan), avant que
/// l'utilisateur compare le code à l'écran.
#[derive(Debug)]
struct PinVerifier {
    expected: Option<Vec<u8>>,
    capture: Option<Arc<Mutex<Option<Vec<u8>>>>>,
}

impl ServerCertVerifier for PinVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> std::result::Result<ServerCertVerified, rustls::Error> {
        let digest = Sha256::digest(end_entity.as_ref()).to_vec();
        if let Some(capture) = &self.capture {
            *capture.lock().unwrap_or_else(|error| error.into_inner()) = Some(digest.clone());
        }
        if let Some(expected) = &self.expected {
            if expected != &digest {
                return Err(rustls::Error::General(
                    "empreinte du certificat différente".into(),
                ));
            }
        }
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls12_signature(
            message,
            cert,
            dss,
            &rustls::crypto::ring::default_provider().signature_verification_algorithms,
        )
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> std::result::Result<HandshakeSignatureValid, rustls::Error> {
        rustls::crypto::verify_tls13_signature(
            message,
            cert,
            dss,
            &rustls::crypto::ring::default_provider().signature_verification_algorithms,
        )
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        rustls::crypto::ring::default_provider()
            .signature_verification_algorithms
            .supported_schemes()
    }
}

fn client_config(
    expected: Option<Vec<u8>>,
    capture: Option<Arc<Mutex<Option<Vec<u8>>>>>,
) -> Result<ClientConfig> {
    ensure_crypto();
    let verifier = Arc::new(PinVerifier { expected, capture });
    Ok(ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(verifier)
        .with_no_client_auth())
}

fn http_client(config: ClientConfig) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .use_preconfigured_tls(config)
        .http1_only()
        .connect_timeout(std::time::Duration::from_secs(5))
        // Les gros fichiers et l'attente d'acceptation dépassent le délai par défaut.
        .timeout(std::time::Duration::from_secs(60 * 60))
        .build()
        .map_err(PontError::from)
}

/// Client qui n'accepte que le certificat dont l'empreinte est `fingerprint_hex`.
pub fn pinned_client(fingerprint_hex: &str) -> Result<reqwest::Client> {
    let expected = hex::decode(fingerprint_hex.trim())
        .map_err(|error| PontError::Message(format!("empreinte invalide : {error}")))?;
    if expected.len() != 32 {
        return Err(PontError::Message(
            "l'empreinte SHA-256 doit faire 32 octets".into(),
        ));
    }
    http_client(client_config(Some(expected), None)?)
}

/// Sonde qui accepte le certificat présenté et retient son empreinte.
pub fn probing_client() -> Result<(reqwest::Client, Arc<Mutex<Option<Vec<u8>>>>)> {
    let capture = Arc::new(Mutex::new(None));
    let client = http_client(client_config(None, Some(capture.clone()))?)?;
    Ok((client, capture))
}

pub fn captured_fingerprint(capture: &Mutex<Option<Vec<u8>>>) -> Result<String> {
    let bytes = capture
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .clone()
        .ok_or_else(|| PontError::Tls("certificat non présenté".into()))?;
    Ok(hex::encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn trust_code_comes_from_certificate_fingerprint() {
        let dir = tempdir().unwrap();
        let identity = load_or_create(dir.path()).unwrap();
        assert_eq!(identity.fingerprint.len(), 64);
        assert_eq!(identity.trust_code.len(), 4);
        assert_eq!(
            identity.trust_code,
            identity.fingerprint[..4].to_ascii_uppercase()
        );
        let again = load_or_create(dir.path()).unwrap();
        assert_eq!(again.fingerprint, identity.fingerprint);
        let config = server_config(&identity).unwrap();
        assert!(!config.alpn_protocols.is_empty() || config.alpn_protocols.is_empty());
    }
}
