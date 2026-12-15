//! Petites fonctions pures : noms de fichiers, tailles, empreintes, réseau.

use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;

use crate::error::Result;

/// Taille des blocs lus et écrits pendant un transfert.
/// Le fichier entier n'est jamais chargé dans un `Vec`.
pub const STREAM_CHUNK_SIZE: usize = 64 * 1024;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

pub fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0)
}

pub fn hash_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

/// Code court affiché à l'humain, dérivé de l'empreinte (ex. `A3F1`).
pub fn trust_code_from(fingerprint: &str) -> String {
    let mut code: String = fingerprint
        .chars()
        .filter(|character| character.is_ascii_hexdigit())
        .take(4)
        .collect();
    code.make_ascii_uppercase();
    if code.len() < 4 {
        "----".into()
    } else {
        code
    }
}

/// Calcule le SHA-256 en relisant le fichier par blocs.
pub async fn hash_file(path: &Path) -> Result<String> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0_u8; STREAM_CHUNK_SIZE];
    loop {
        let read = file.read(&mut buf).await?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn random_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub fn random_token(bytes: usize) -> String {
    use rand::RngCore;
    let mut buffer = vec![0_u8; bytes];
    rand::thread_rng().fill_bytes(&mut buffer);
    hex::encode(buffer)
}

/// Jeton court pour l'URL du navigateur (sans caractères ambigus).
pub fn short_code(len: usize) -> String {
    use rand::Rng;
    const ALPHABET: &[u8] = b"abcdefghijkmnopqrstuvwxyz23456789";
    let mut rng = rand::thread_rng();
    (0..len)
        .map(|_| {
            let index = rng.gen_range(0..ALPHABET.len());
            ALPHABET[index] as char
        })
        .collect()
}

pub fn sanitize_filename(name: &str) -> String {
    let base = Path::new(name)
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("fichier");
    let cleaned: String = base
        .chars()
        .map(|character| match character {
            '/' | '\\' | '\0' => '_',
            value if value.is_control() => '_',
            value => value,
        })
        .collect();
    let trimmed = cleaned.trim().trim_start_matches('.').trim();
    if trimmed.is_empty() {
        "fichier".into()
    } else {
        trimmed.to_string()
    }
}

pub fn allocate_dest(dir: &Path, file_name: &str) -> PathBuf {
    let safe = sanitize_filename(file_name);
    let candidate = dir.join(&safe);
    if !candidate.exists() {
        return candidate;
    }
    let path = Path::new(&safe);
    let stem = path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("fichier");
    let extension = path.extension().and_then(|value| value.to_str());
    for index in 1..10_000 {
        let name = match extension {
            Some(ext) => format!("{stem} ({index}).{ext}"),
            None => format!("{stem} ({index})"),
        };
        let next = dir.join(&name);
        if !next.exists() {
            return next;
        }
    }
    dir.join(format!("{safe}-{}", short_code(4)))
}

pub fn partial_path(dest: &Path) -> PathBuf {
    let mut name = dest
        .file_name()
        .map(|value| value.to_os_string())
        .unwrap_or_else(|| "fichier".into());
    name.push(".pontpart");
    dest.with_file_name(name)
}

pub fn guess_mime(file_name: &str) -> String {
    let ext = Path::new(file_name)
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "mp4" => "video/mp4",
        "mov" => "video/quicktime",
        "pdf" => "application/pdf",
        "txt" | "md" => "text/plain",
        "zip" => "application/zip",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
    .into()
}

pub fn file_kind(file_type: &str) -> String {
    if file_type.eq_ignore_ascii_case("text/plain") {
        "text".into()
    } else {
        "file".into()
    }
}

pub fn default_alias() -> String {
    hostname::get()
        .ok()
        .and_then(|value| value.into_string().ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "Pont".into())
}

pub fn device_model() -> String {
    if cfg!(target_os = "windows") {
        "Windows".into()
    } else if cfg!(target_os = "macos") {
        "macOS".into()
    } else if cfg!(target_os = "ios") {
        "iOS".into()
    } else if cfg!(target_os = "android") {
        "Android".into()
    } else if cfg!(target_os = "linux") {
        "Linux".into()
    } else {
        "Pont".into()
    }
}

pub fn device_type() -> String {
    if cfg!(any(target_os = "android", target_os = "ios")) {
        "mobile".into()
    } else {
        "desktop".into()
    }
}

pub fn platform_name() -> &'static str {
    if cfg!(target_os = "android") {
        "android"
    } else if cfg!(target_os = "ios") {
        "ios"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "linux") {
        "linux"
    } else {
        "unknown"
    }
}

pub fn normalize_ip(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V6(value) => value
            .to_ipv4_mapped()
            .map(IpAddr::V4)
            .unwrap_or(IpAddr::V6(value)),
        other => other,
    }
}

pub fn http_host(ip: &str, port: u16) -> String {
    if ip.contains(':') {
        format!("[{ip}]:{port}")
    } else {
        format!("{ip}:{port}")
    }
}

fn private_rank(ip: Ipv4Addr) -> u8 {
    let [a, b, _, _] = ip.octets();
    if a == 192 && b == 168 {
        0
    } else if a == 10 {
        1
    } else if a == 172 && (16..=31).contains(&b) {
        2
    } else if a == 169 && b == 254 {
        3
    } else {
        4
    }
}

/// Choisit l'IPv4 locale à annoncer (préfère un réseau privé).
pub fn pick_ipv4() -> Option<Ipv4Addr> {
    let interfaces = if_addrs::get_if_addrs().ok()?;
    let mut best: Option<(u8, Ipv4Addr)> = None;
    for interface in interfaces {
        let IpAddr::V4(ip) = interface.ip() else {
            continue;
        };
        if ip.is_loopback() || ip.is_unspecified() || ip.is_broadcast() {
            continue;
        }
        let rank = private_rank(ip);
        match best {
            Some((current, _)) if current <= rank => {}
            _ => best = Some((rank, ip)),
        }
    }
    best.map(|(_, ip)| ip)
}

pub fn slash24_hosts(ip: Ipv4Addr) -> Vec<Ipv4Addr> {
    let octets = ip.octets();
    (1..255)
        .filter(|last| *last != octets[3])
        .map(|last| Ipv4Addr::new(octets[0], octets[1], octets[2], last))
        .collect()
}

pub fn current_ssid() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        let output = std::process::Command::new("nmcli")
            .args(["-t", "-f", "ACTIVE,SSID", "dev", "wifi"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let Some(rest) = line.strip_prefix("yes:") else {
                continue;
            };
            let ssid = rest.trim();
            if !ssid.is_empty() {
                return Some(ssid.to_string());
            }
        }
        return None;
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

pub fn content_disposition(file_name: &str) -> String {
    let encoded = urlencoding::encode(file_name);
    format!("attachment; filename*=UTF-8''{encoded}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_path_and_controls() {
        assert_eq!(sanitize_filename("../../etc/passwd"), "passwd");
        assert_eq!(sanitize_filename(".."), "fichier");
        assert_eq!(sanitize_filename("notes cours.pdf"), "notes cours.pdf");
    }

    #[test]
    fn slash24_skips_self_and_edges() {
        let hosts = slash24_hosts(Ipv4Addr::new(192, 168, 1, 24));
        assert_eq!(hosts.len(), 253);
        assert!(!hosts.contains(&Ipv4Addr::new(192, 168, 1, 24)));
        assert!(!hosts.contains(&Ipv4Addr::new(192, 168, 1, 0)));
        assert!(!hosts.contains(&Ipv4Addr::new(192, 168, 1, 255)));
    }

    #[test]
    fn hash_bytes_is_stable() {
        let first = hash_bytes(b"bonjour pont");
        assert_eq!(first.len(), 64);
        assert!(first.chars().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(first, hash_bytes(b"bonjour pont"));
        assert_ne!(first, hash_bytes(b"autre"));
    }

    #[test]
    fn chunk_size_stays_small() {
        assert!(STREAM_CHUNK_SIZE <= 64 * 1024);
        assert!(STREAM_CHUNK_SIZE >= 16 * 1024);
    }
}
