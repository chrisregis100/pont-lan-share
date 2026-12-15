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
async fn materialize_paths(app: AppHandle, paths: Vec<String>) -> Result<Vec<String>, String> {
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
        sweep_send_cache(&dir);
        return tauri::async_runtime::spawn_blocking(move || android::materialize_paths(&dir, &paths))
            .await
            .map_err(|error| error.to_string())?;
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(paths)
    }
}

#[cfg(target_os = "android")]
fn sweep_send_cache(dir: &std::path::Path) {
    let Some(cutoff) = std::time::SystemTime::now().checked_sub(std::time::Duration::from_secs(24 * 60 * 60)) else {
        return;
    };
    clear_directory_if(dir, |modified| modified < cutoff);
}

#[cfg(target_os = "android")]
fn clear_directory(dir: &std::path::Path) {
    clear_directory_if(dir, |_| true);
}

#[cfg(target_os = "android")]
fn clear_directory_if(dir: &std::path::Path, remove: impl Fn(std::time::SystemTime) -> bool) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) else {
            continue;
        };
        if remove(modified) {
            let _ = std::fs::remove_file(entry.path());
        }
    }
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
            open_download_folder
        ])
        .setup(|app| {
            #[cfg(target_os = "android")]
            {
                if let Err(error) = android::acquire_multicast() {
                    eprintln!("verrou multicast : {error}");
                }
                if let Ok(cache) = app.path().app_cache_dir() {
                    clear_directory(&cache.join("envoi"));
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
