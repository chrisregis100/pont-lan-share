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
        "heic" => "image/heic",
        "heif" => "image/heif",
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
        6
    } else {
        4
    }
}

/// Carte visible par `if-addrs`, réduite à ce dont le choix d'adresse a besoin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LanInterface {
    pub name: String,
    pub ip: Ipv4Addr,
}

/// Adresse que Pont annonce au téléphone et aux autres appareils.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedIpv4 {
    pub ip: Ipv4Addr,
    pub name: String,
    /// Vrai quand aucune carte physique n'était disponible (WSL, Hyper-V, VPN…).
    pub virtual_adapter: bool,
}

pub fn is_usable_unicast(ip: Ipv4Addr) -> bool {
    !ip.is_loopback() && !ip.is_unspecified() && !ip.is_broadcast() && !ip.is_multicast()
}

/// WSL, Hyper-V, Docker, VPN et autres cartes que le téléphone ne joint pas.
pub fn is_virtual_adapter(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    const CONTAINS: &[&str] = &[
        "wsl",
        "hyper-v",
        "hyperv",
        "vethernet",
        "virtualbox",
        "vmware",
        "vbox",
        "docker",
        "virbr",
        "veth",
        "vpn",
        "nordlynx",
        "nordvpn",
        "wireguard",
        "tailscale",
        "zerotier",
        "hamachi",
        "bluetooth",
        "loopback",
        "isatap",
        "teredo",
        "npcap",
        "radmin",
        "utun",
        "awdl",
        "llw",
        "ipsec",
        "ppp",
        "tunnel",
        "virtual",
        "bridge",
        "tap-win",
        "wintun",
    ];
    if CONTAINS.iter().any(|needle| lower.contains(needle)) {
        return true;
    }
    let compact: String = lower.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    const PREFIXES: &[&str] = &["tun", "tap", "wg", "docker", "veth", "virbr", "br"];
    PREFIXES.iter().any(|prefix| {
        compact == *prefix
            || compact.strip_prefix(prefix).is_some_and(|rest| {
                rest.chars().next().is_some_and(|character| character.is_ascii_digit())
            })
    }) || lower.contains("br-")
        || lower.starts_with("tap-")
}

fn wifi_penalty(name: &str) -> u16 {
    let lower = name.to_ascii_lowercase();
    if lower.contains("wi-fi")
        || lower.contains("wifi")
        || lower.contains("wlan")
        || lower.contains("wlp")
        || lower.contains("wireless")
    {
        0
    } else {
        1
    }
}

/// Préfère le Wi-Fi ou Ethernet réel. Une carte virtuelle ne gagne que s'il n'y a rien d'autre.
pub fn select_lan_ipv4_from(interfaces: &[LanInterface]) -> Option<SelectedIpv4> {
    let mut best: Option<(u16, SelectedIpv4)> = None;
    for interface in interfaces {
        if !is_usable_unicast(interface.ip) {
            continue;
        }
        let virtual_adapter = is_virtual_adapter(&interface.name);
        let score = u16::from(private_rank(interface.ip)) * 2
            + wifi_penalty(&interface.name)
            + if virtual_adapter { 50 } else { 0 };
        let choice = SelectedIpv4 {
            ip: interface.ip,
            name: interface.name.clone(),
            virtual_adapter,
        };
        match &best {
            Some((current, _)) if *current <= score => {}
            _ => best = Some((score, choice)),
        }
    }
    best.map(|(_, choice)| choice)
}

pub fn ipv4_interfaces() -> Vec<LanInterface> {
    if_addrs::get_if_addrs()
        .ok()
        .map(|interfaces| {
            interfaces
                .into_iter()
                .filter_map(|interface| match interface.ip() {
                    IpAddr::V4(ip) => Some(LanInterface {
                        name: interface.name,
                        ip,
                    }),
                    IpAddr::V6(_) => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn select_lan_ipv4() -> Option<SelectedIpv4> {
    select_lan_ipv4_from(&ipv4_interfaces())
}

/// Choisit l'IPv4 locale à annoncer (Wi-Fi ou Ethernet, pas WSL / Hyper-V / VPN si évitable).
pub fn pick_ipv4() -> Option<Ipv4Addr> {
    select_lan_ipv4().map(|choice| choice.ip)
}

/// Message affiché dans le partage navigateur quand l'adresse ne joindra pas un téléphone.
pub fn lan_warning(choice: Option<&SelectedIpv4>) -> Option<String> {
    match choice {
        None => Some(
            "Aucune adresse IPv4 locale. Le téléphone ne pourra pas ouvrir la page.".into(),
        ),
        Some(choice) if choice.virtual_adapter => Some(format!(
            "L'adresse {} ({}) ressemble à une carte virtuelle (WSL, Hyper-V ou VPN). Le téléphone ne la joindra pas. Branchez le Wi-Fi ou désactivez cette carte.",
            choice.ip, choice.name
        )),
        Some(choice) if choice.ip.is_link_local() => Some(
            "Adresse lien-local (169.254…). Le Wi-Fi n'a pas donné d'adresse. Le téléphone ne joindra pas cette page.".into(),
        ),
        Some(_) => None,
    }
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

    #[test]
    fn lan_address_skips_virtual_adapters() {
        let interfaces = vec![
            LanInterface {
                name: "vEthernet (WSL)".into(),
                ip: Ipv4Addr::new(172, 31, 16, 1),
            },
            LanInterface {
                name: "vEthernet (Default Switch)".into(),
                ip: Ipv4Addr::new(172, 16, 0, 1),
            },
            LanInterface {
                name: "Wi-Fi".into(),
                ip: Ipv4Addr::new(192, 168, 1, 24),
            },
            LanInterface {
                name: "NordLynx".into(),
                ip: Ipv4Addr::new(10, 5, 0, 2),
            },
            LanInterface {
                name: "Loopback Pseudo-Interface".into(),
                ip: Ipv4Addr::new(127, 0, 0, 1),
            },
        ];
        let choice = select_lan_ipv4_from(&interfaces).unwrap();
        assert_eq!(choice.ip, Ipv4Addr::new(192, 168, 1, 24));
        assert!(!choice.virtual_adapter);
        assert!(lan_warning(Some(&choice)).is_none());
    }

    #[test]
    fn wifi_beats_ethernet_on_the_same_rank() {
        let interfaces = vec![
            LanInterface {
                name: "Ethernet".into(),
                ip: Ipv4Addr::new(192, 168, 0, 10),
            },
            LanInterface {
                name: "Wi-Fi".into(),
                ip: Ipv4Addr::new(192, 168, 1, 20),
            },
        ];
        let choice = select_lan_ipv4_from(&interfaces).unwrap();
        assert_eq!(choice.name, "Wi-Fi");
    }

    #[test]
    fn physical_ten_dot_beats_hyperv() {
        let interfaces = vec![
            LanInterface {
                name: "vEthernet (WSL)".into(),
                ip: Ipv4Addr::new(172, 22, 0, 1),
            },
            LanInterface {
                name: "wlan0".into(),
                ip: Ipv4Addr::new(10, 0, 0, 8),
            },
        ];
        let choice = select_lan_ipv4_from(&interfaces).unwrap();
        assert_eq!(choice.ip, Ipv4Addr::new(10, 0, 0, 8));
    }

    #[test]
    fn only_virtual_adapter_is_flagged() {
        let interfaces = vec![LanInterface {
            name: "vEthernet (WSL)".into(),
            ip: Ipv4Addr::new(172, 31, 16, 1),
        }];
        let choice = select_lan_ipv4_from(&interfaces).unwrap();
        assert!(choice.virtual_adapter);
        assert!(lan_warning(Some(&choice))
            .unwrap()
            .contains("carte virtuelle"));
        assert!(is_virtual_adapter("docker0"));
        assert!(is_virtual_adapter("tailscale0"));
        assert!(is_virtual_adapter("utun3"));
        assert!(is_virtual_adapter("wg0"));
        assert!(is_virtual_adapter("br-7ac1"));
        assert!(is_virtual_adapter("TAP-Windows Adapter V9"));
        assert!(is_virtual_adapter("TAP-Win32 Adapter V9"));
        assert!(!is_virtual_adapter("Ethernet"));
        assert!(!is_virtual_adapter("en0"));
        assert!(!is_virtual_adapter("wlp3s0"));
    }

    #[test]
    fn openvpn_tap_adapter_loses_to_ethernet() {
        let interfaces = vec![
            LanInterface {
                name: "TAP-Windows Adapter V9".into(),
                ip: Ipv4Addr::new(10, 8, 0, 2),
            },
            LanInterface {
                name: "Ethernet".into(),
                ip: Ipv4Addr::new(10, 0, 0, 15),
            },
        ];
        let choice = select_lan_ipv4_from(&interfaces).unwrap();
        assert_eq!(choice.name, "Ethernet");
        assert!(!choice.virtual_adapter);
    }
}
