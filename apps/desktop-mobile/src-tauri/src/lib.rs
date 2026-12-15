//! Fenêtre Tauri. Elle ne fait pas de réseau elle-même : elle démarre un `Node`
//! et expose des commandes que l'interface React appelle.
//!
//! Deux instances sur la même machine : donner à la seconde `PONT_DATA_DIR`,
//! `PONT_ALIAS` et `PONT_HTTPS_PORT`. Voir le README.

use std::path::PathBuf;
use std::sync::Arc;

#[cfg(target_os = "android")]
mod android;

use pont_core::{
    direct_connection_plan, BrowserSessionInfo, HistoryEntry, HotspotPlan, IncomingRequest,
    LocalDevice, Node, NodeConfig, Peer, PontError, Settings, TransferSnapshot,
};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::{broadcast::error::RecvError, watch};

/// État de démarrage. Les commandes attendent `Ready` au lieu d'échouer
/// pendant que le certificat et le port HTTPS se préparent.
#[derive(Clone)]
enum Boot {
    Pending,
    Ready(Arc<Node>),
    Failed(String),
}

struct AppState {
    boot: watch::Receiver<Boot>,
}

impl AppState {
    async fn node(&self) -> Result<Arc<Node>, String> {
        let mut boot = self.boot.clone();
        loop {
            match boot.borrow().clone() {
                Boot::Ready(node) => return Ok(node),
                Boot::Failed(message) => return Err(message),
                Boot::Pending => {}
            }
            if boot.changed().await.is_err() {
                return Err("Pont s'est arrêté.".into());
            }
        }
    }

    fn node_now(&self) -> Result<Arc<Node>, String> {
        match self.boot.borrow().clone() {
            Boot::Ready(node) => Ok(node),
            Boot::Failed(message) => Err(message),
            Boot::Pending => Err("Pont démarre encore.".into()),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Snapshot {
    device: LocalDevice,
    settings: Settings,
    peers: Vec<Peer>,
    incoming: Option<IncomingRequest>,
    transfers: Vec<TransferSnapshot>,
    history: Vec<HistoryEntry>,
    browser: Option<BrowserSessionInfo>,
    plan: HotspotPlan,
    platform: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FilePreview {
    path: String,
    name: String,
    size: u64,
    mime: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InspectedPaths {
    files: Vec<FilePreview>,
    skipped_directories: bool,
}

fn failure(error: PontError) -> String {
    error.to_string()
}

/// Dossier « Téléchargements/Pont ». Si le bureau n'annonce pas de dossier
/// (pas de `user-dirs.dirs`), on essaie les noms français puis anglais.
fn default_download_dir(app: &AppHandle, data_dir: &std::path::Path) -> PathBuf {
    // Le dossier public Téléchargements n'est pas inscriptible en direct
    // (stockage ciblé). On écrit dans le dossier de l'application, puis
    // PontBridge publie une copie via MediaStore.
    #[cfg(target_os = "android")]
    {
        let _ = data_dir;
        return app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("/data/data/app.pont.local/files"))
            .join("recus");
    }
    #[cfg(not(target_os = "android"))]
    {
        if let Ok(dir) = app.path().download_dir() {
            return dir.join("Pont");
        }
        if let Some(home) = std::env::var_os("HOME") {
            let home = PathBuf::from(home);
            for name in ["Téléchargements", "Downloads"] {
                let candidate = home.join(name);
                if candidate.is_dir() {
                    return candidate.join("Pont");
                }
            }
            return home.join("Téléchargements").join("Pont");
        }
        data_dir.join("recus").join("Pont")
    }
}

fn build_config(app: &AppHandle) -> NodeConfig {
    let data_dir = std::env::var_os("PONT_DATA_DIR").map(PathBuf::from).unwrap_or_else(|| {
        app.path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("pont-data"))
    });
    let download_dir = std::env::var_os("PONT_DOWNLOAD_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| default_download_dir(app, &data_dir));
    let mut config = NodeConfig::new(data_dir, download_dir);
    // 53317, comme LocalSend. Un port déjà pris glisse vers les suivants.
    config.https_port = pont_core::DEFAULT_PORT;
    config.enable_multicast = std::env::var("PONT_NO_MULTICAST").ok().as_deref() != Some("1");
    if let Ok(alias) = std::env::var("PONT_ALIAS") {
        let alias = alias.trim().to_string();
        if !alias.is_empty() {
            config.alias = alias.clone();
            config.force_alias = Some(alias);
        }
    }
    if let Ok(port) = std::env::var("PONT_HTTPS_PORT") {
        config.https_port = port.parse().unwrap_or(0);
    }
    config
}

fn apply_autostart(app: &AppHandle, enabled: bool) {
    #[cfg(target_os = "android")]
    {
        let _ = (app, enabled);
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
    use tauri_plugin_autostart::ManagerExt;
    let autolaunch = app.autolaunch();
    let result = if enabled {
        autolaunch.enable()
    } else {
        autolaunch.disable()
    };
    if let Err(error) = result {
        eprintln!("démarrage automatique : {error}");
    }
    }
}

fn parse_address(input: &str) -> Result<(std::net::IpAddr, u16), String> {
    let input = input.trim();
    if input.is_empty() {
        return Err("Saisissez une adresse IP.".into());
    }
    if let Some((host, port)) = input.rsplit_once(':') {
        if let Ok(port) = port.parse::<u16>() {
            let host = host.trim_matches(['[', ']']);
            if let Ok(ip) = host.parse() {
                return Ok((ip, port));
            }
        }
    }
    let ip = input
        .parse()
        .map_err(|_| format!("Adresse invalide : {input}"))?;
    Ok((ip, pont_core::DEFAULT_PORT))
}

fn open_path(path: &str) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        let _ = path;
        return android::open_downloads();
    }
    #[cfg(not(target_os = "android"))]
    {
    let mut command = {
        #[cfg(target_os = "macos")]
        {
            let mut command = std::process::Command::new("open");
            command.arg(path);
            command
        }
        #[cfg(target_os = "windows")]
        {
            let mut command = std::process::Command::new("explorer");
            command.arg(path);
            command
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            let mut command = std::process::Command::new("xdg-open");
            command.arg(path);
            command
        }
    };
    command
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Impossible d'ouvrir le dossier : {error}"))
    }
}

#[tauri::command]
async fn bootstrap(state: tauri::State<'_, AppState>) -> Result<Snapshot, String> {
    let node = state.node().await?;
    Ok(snapshot(&node))
}

fn snapshot(node: &Node) -> Snapshot {
    Snapshot {
        device: node.local_device(),
        settings: node.settings(),
        peers: node.peers(),
        incoming: node.pending_requests().into_iter().next(),
        transfers: node.transfers(),
        history: node.history().unwrap_or_default(),
        browser: node.browser_session(),
        plan: node.direct_plan(),
        platform: std::env::consts::OS.into(),
    }
}

#[tauri::command]
async fn update_settings(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    let node = state.node().await?;
    let saved = node.update_settings(settings).map_err(failure)?;
    apply_autostart(&app, saved.launch_at_startup);
    Ok(saved)
}

#[tauri::command]
async fn refresh_scan(state: tauri::State<'_, AppState>) -> Result<Vec<Peer>, String> {
    let node = state.node().await?;
    node.scan_subnet().await.map_err(failure)
}

#[tauri::command]
async fn add_by_address(
    state: tauri::State<'_, AppState>,
    address: String,
    fingerprint: Option<String>,
) -> Result<Peer, String> {
    let (ip, port) = parse_address(&address)?;
    let node = state.node().await?;
    node.add_by_address(ip, port, fingerprint)
        .await
        .map_err(failure)
}

#[tauri::command]
fn inspect_paths(paths: Vec<String>) -> InspectedPaths {
    let mut files = Vec::new();
    let mut skipped_directories = false;
    for path in paths {
        let file = PathBuf::from(&path);
        if file.is_dir() {
            skipped_directories = true;
            continue;
        }
        let Ok((name, size, mime)) = pont_core::describe_path(&file) else {
            continue;
        };
        files.push(FilePreview {
            path,
            name,
            size,
            mime,
        });
    }
    InspectedPaths {
        files,
        skipped_directories,
    }
}

#[tauri::command]
async fn send_files(
    state: tauri::State<'_, AppState>,
    fingerprint: String,
    paths: Vec<String>,
) -> Result<TransferSnapshot, String> {
    let node = state.node().await?;
    #[cfg(target_os = "android")]
    let _inflight = send_cache::InflightHold::hold(&paths);
    let files = paths.into_iter().map(PathBuf::from).collect();
    node.send_paths(&fingerprint, files).await.map_err(failure)
}

#[tauri::command]
async fn send_text(
    state: tauri::State<'_, AppState>,
    fingerprint: String,
    text: String,
) -> Result<TransferSnapshot, String> {
    let node = state.node().await?;
    node.send_text(&fingerprint, &text).await.map_err(failure)
}

#[tauri::command]
fn decide_request(state: tauri::State<'_, AppState>, id: String, accept: bool) -> Result<(), String> {
    state.node_now()?.decide(&id, accept).map_err(failure)
}

#[tauri::command]
fn cancel_transfer(state: tauri::State<'_, AppState>, id: String) -> Result<(), String> {
    state.node_now()?.cancel_transfer(&id).map_err(failure)
}

#[tauri::command]
fn list_history(state: tauri::State<'_, AppState>) -> Result<Vec<HistoryEntry>, String> {
    state.node_now()?.history().map_err(failure)
}

#[tauri::command]
async fn start_browser_share(
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
) -> Result<BrowserSessionInfo, String> {
    let node = state.node().await?;
    #[cfg(target_os = "android")]
    let _inflight = send_cache::InflightHold::hold(&paths);
    let files = paths.into_iter().map(PathBuf::from).collect();
    node.start_browser_share(files).await.map_err(failure)
}

#[tauri::command]
fn stop_browser_share(state: tauri::State<'_, AppState>) -> Result<(), String> {
    state.node_now()?.stop_browser_share();
    Ok(())
}

#[tauri::command]
fn direct_plan() -> HotspotPlan {
    direct_connection_plan()
}

#[tauri::command]
fn qr_payload(state: tauri::State<'_, AppState>) -> Result<String, String> {
    state.node_now()?.qr_payload().map_err(failure)
}

#[tauri::command]
fn ensure_camera(request: bool) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        android::ensure_camera(request)?;
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = request;
    }
    Ok(())
}

#[tauri::command]
async fn materialize_paths(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    paths: Vec<String>,
) -> Result<Vec<String>, String> {
    #[cfg(target_os = "android")]
    {
        let needs_copy = paths.iter().any(|path| path.starts_with("content:"));
        if !needs_copy {
            return Ok(paths);
        }
        let dir = app
            .path()
            .app_cache_dir()
            .map_err(|error| error.to_string())?
            .join("envoi");
        std::fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
        let shared = state
            .node_now()
            .map(|node| node.shared_file_paths())
            .unwrap_or_default();
        let mut keep = send_cache::kept_paths(&dir, shared);
        for path in &paths {
            let path = PathBuf::from(path);
            if path.starts_with(&dir) {
                keep.insert(path);
            }
        }
        send_cache::sweep(&dir, &keep);
        let cache_dir = dir.clone();
        let copied = tauri::async_runtime::spawn_blocking(move || {
            android::materialize_paths(&cache_dir, &paths)
        })
        .await
        .map_err(|error| error.to_string())??;
        send_cache::remember(&dir, &copied);
        return Ok(copied);
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (app, state);
        Ok(paths)
    }
}

/// Retire du cache les chemins que la sélection ne garde plus.
/// Un envoi en cours et le partage navigateur restent protégés au prochain balayage.
#[tauri::command]
fn release_send_cache(paths: Vec<String>) {
    #[cfg(target_os = "android")]
    send_cache::release(&paths);
    #[cfg(not(target_os = "android"))]
    let _ = paths;
}

#[tauri::command]
fn open_download_folder(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let dir = state.node_now()?.settings().download_dir;
    open_path(&dir)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init());
    #[cfg(not(target_os = "android"))]
    let builder = builder.plugin(tauri_plugin_autostart::init(
        tauri_plugin_autostart::MacosLauncher::LaunchAgent,
        Some(vec![]),
    ));
    builder
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            update_settings,
            refresh_scan,
            add_by_address,
            inspect_paths,
            send_files,
            send_text,
            decide_request,
            cancel_transfer,
            list_history,
            start_browser_share,
            stop_browser_share,
            direct_plan,
            qr_payload,
            ensure_camera,
            materialize_paths,
            release_send_cache,
            open_download_folder
        ])
        .setup(|app| {
            #[cfg(target_os = "android")]
            {
                if let Err(error) = android::acquire_multicast() {
                    eprintln!("verrou multicast : {error}");
                }
                if let Ok(cache) = app.path().app_cache_dir() {
                    send_cache::reset();
                    send_cache::clear_dir(&cache.join("envoi"));
                }
            }
            let (sender, receiver) = watch::channel(Boot::Pending);
            app.manage(AppState { boot: receiver });
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let config = {
                    #[allow(unused_mut)]
                    let mut config = build_config(&handle);
                    #[cfg(target_os = "android")]
                    {
                        config.on_file_saved = Some(std::sync::Arc::new(|path, mime| {
                            let path = path.to_path_buf();
                            let mime = mime.to_string();
                            std::thread::spawn(move || {
                                if let Err(error) = android::publish_download(&path, &mime) {
                                    eprintln!("copie vers Téléchargements : {error}");
                                }
                            });
                        }));
                    }
                    config
                };
                match Node::start(config).await {
                    Ok(node) => {
                        let mut events = node.subscribe();
                        let _ = sender.send(Boot::Ready(Arc::new(node)));
                        loop {
                            match events.recv().await {
                                Ok(event) => {
                                    let _ = handle.emit("pont-event", &event);
                                }
                                Err(RecvError::Lagged(_)) => continue,
                                Err(RecvError::Closed) => break,
                            }
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(Boot::Failed(error.to_string()));
                    }
                }
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("lancement de Pont impossible")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                if let Some(state) = app.try_state::<AppState>() {
                    if let Boot::Ready(node) = state.boot.borrow().clone() {
                        node.shutdown();
                    }
                }
            }
        });
}

/// Fichiers copiés depuis une URI `content://` pour l'envoi Android.
/// On ne supprime pas un fichier encore dans la sélection, dans un envoi,
/// ou servi par le partage navigateur.
#[cfg(any(target_os = "android", test))]
mod send_cache {
    use std::collections::{HashMap, HashSet};
    use std::path::{Path, PathBuf};
    use std::sync::{LazyLock, Mutex};
    use std::time::{Duration, SystemTime};

    struct Holds {
        selection: HashSet<PathBuf>,
        inflight: HashMap<PathBuf, usize>,
    }

    static HOLDS: LazyLock<Mutex<Holds>> = LazyLock::new(|| {
        Mutex::new(Holds {
            selection: HashSet::new(),
            inflight: HashMap::new(),
        })
    });

    fn lock() -> std::sync::MutexGuard<'static, Holds> {
        HOLDS.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn reset() {
        let mut holds = lock();
        holds.selection.clear();
        holds.inflight.clear();
    }

    pub fn remember(dir: &Path, paths: &[String]) {
        let mut holds = lock();
        for path in paths {
            let path = PathBuf::from(path);
            if path.starts_with(dir) {
                holds.selection.insert(path);
            }
        }
    }

    pub fn release(paths: &[String]) {
        let mut holds = lock();
        for path in paths {
            holds.selection.remove(Path::new(path));
        }
    }

    pub fn kept_paths(dir: &Path, extra: impl IntoIterator<Item = PathBuf>) -> HashSet<PathBuf> {
        let holds = lock();
        let mut keep = HashSet::new();
        for path in holds.selection.iter().chain(holds.inflight.keys()) {
            if path.starts_with(dir) {
                keep.insert(path.clone());
            }
        }
        drop(holds);
        for path in extra {
            if path.starts_with(dir) {
                keep.insert(path);
            }
        }
        keep
    }

    #[cfg(target_os = "android")]
    pub struct InflightHold(Vec<String>);

    #[cfg(target_os = "android")]
    impl InflightHold {
        pub fn hold(paths: &[String]) -> Self {
            let mut holds = lock();
            for path in paths {
                *holds.inflight.entry(PathBuf::from(path)).or_insert(0) += 1;
            }
            Self(paths.to_vec())
        }
    }

    #[cfg(target_os = "android")]
    impl Drop for InflightHold {
        fn drop(&mut self) {
            let mut holds = lock();
            for path in &self.0 {
                let path = PathBuf::from(path);
                let Some(count) = holds.inflight.get_mut(&path) else {
                    continue;
                };
                *count = count.saturating_sub(1);
                if *count == 0 {
                    holds.inflight.remove(&path);
                }
            }
        }
    }

    pub fn clear_dir(dir: &Path) {
        sweep_if(dir, |_, _| true);
    }

    pub fn sweep(dir: &Path, keep: &HashSet<PathBuf>) {
        let Some(cutoff) = SystemTime::now().checked_sub(Duration::from_secs(24 * 60 * 60)) else {
            return;
        };
        sweep_if(dir, |path, modified| modified < cutoff && !keep.contains(path));
    }

    fn sweep_if(dir: &Path, remove: impl Fn(&Path, SystemTime) -> bool) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) else {
                continue;
            };
            if remove(&path, modified) {
                let _ = std::fs::remove_file(path);
            }
        }
    }
}

#[cfg(test)]
mod send_cache_tests {
    use super::send_cache;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    #[test]
    fn sweep_keeps_held_and_fresh_files() {
        send_cache::reset();
        let dir = std::env::temp_dir().join(format!("pont-envoi-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let stale = dir.join("ancien.bin");
        let held = dir.join("retenu.bin");
        let fresh = dir.join("recent.bin");
        fs::write(&stale, b"a").unwrap();
        fs::write(&held, b"b").unwrap();
        fs::write(&fresh, b"c").unwrap();
        let ancient = SystemTime::UNIX_EPOCH + Duration::from_secs(10);
        fs::OpenOptions::new()
            .write(true)
            .open(&stale)
            .unwrap()
            .set_modified(ancient)
            .unwrap();
        fs::OpenOptions::new()
            .write(true)
            .open(&held)
            .unwrap()
            .set_modified(ancient)
            .unwrap();
        send_cache::remember(&dir, &[held.to_string_lossy().to_string()]);
        let keep = send_cache::kept_paths(&dir, std::iter::empty::<PathBuf>());
        send_cache::sweep(&dir, &keep);
        assert!(!stale.exists(), "un fichier ancien sans usage doit partir");
        assert!(held.exists(), "un fichier encore sélectionné doit rester");
        assert!(fresh.exists(), "un fichier de moins de 24 h doit rester");
        send_cache::release(&[held.to_string_lossy().to_string()]);
        let keep = send_cache::kept_paths(&dir, [held.clone()]);
        send_cache::sweep(&dir, &keep);
        assert!(held.exists(), "un partage navigateur encore ouvert doit rester");
        send_cache::clear_dir(&dir);
        assert!(!held.exists() && !fresh.exists(), "vider le cache enlève tout");
        send_cache::reset();
        let _ = fs::remove_dir_all(&dir);
    }
}
