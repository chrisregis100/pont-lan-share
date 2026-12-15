import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppEvent,
  BrowserSessionInfo,
  HistoryEntry,
  HotspotPlan,
  LocalDevice,
  Peer,
  Settings,
  TransferSnapshot,
} from "@pont/protocol";

export interface FilePreview {
  path: string;
  name: string;
  size: number;
  mime: string;
}

export interface InspectedPaths {
  files: FilePreview[];
  skippedDirectories: boolean;
}

export interface Snapshot {
  device: LocalDevice;
  settings: Settings;
  peers: Peer[];
  incoming: import("@pont/protocol").IncomingRequest | null;
  transfers: TransferSnapshot[];
  history: HistoryEntry[];
  browser: BrowserSessionInfo | null;
  plan: HotspotPlan;
  platform: string;
}

export function isTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function bootstrap(): Promise<Snapshot> {
  return invoke<Snapshot>("bootstrap");
}

export async function onPontEvent(handler: (event: AppEvent) => void): Promise<() => void> {
  return listen<AppEvent>("pont-event", (event) => {
    handler(event.payload);
  });
}

export async function updateSettings(settings: Settings): Promise<Settings> {
  return invoke<Settings>("update_settings", { settings });
}

export async function refreshScan(): Promise<Peer[]> {
  return invoke<Peer[]>("refresh_scan");
}

export async function addByAddress(address: string, fingerprint?: string): Promise<Peer> {
  return invoke<Peer>("add_by_address", { address, fingerprint });
}

export async function inspectPaths(paths: string[]): Promise<InspectedPaths> {
  return invoke<InspectedPaths>("inspect_paths", { paths });
}

export async function sendFiles(fingerprint: string, paths: string[]): Promise<TransferSnapshot> {
  return invoke<TransferSnapshot>("send_files", { fingerprint, paths });
}

export async function sendText(fingerprint: string, text: string): Promise<TransferSnapshot> {
  return invoke<TransferSnapshot>("send_text", { fingerprint, text });
}

export async function decideRequest(id: string, accept: boolean): Promise<void> {
  return invoke("decide_request", { id, accept });
}

export async function cancelTransfer(id: string): Promise<void> {
  return invoke("cancel_transfer", { id });
}

export async function listHistory(): Promise<HistoryEntry[]> {
  return invoke<HistoryEntry[]>("list_history");
}

export async function startBrowserShare(paths: string[]): Promise<BrowserSessionInfo> {
  return invoke<BrowserSessionInfo>("start_browser_share", { paths });
}

export async function stopBrowserShare(): Promise<void> {
  return invoke("stop_browser_share");
}

export async function qrPayload(): Promise<string> {
  return invoke<string>("qr_payload");
}

export async function openDownloadFolder(): Promise<void> {
  return invoke("open_download_folder");
}

export async function ensureCamera(request = true): Promise<void> {
  if (!isTauri()) return;
  await invoke("ensure_camera", { request });
}

export async function releaseSendCache(paths: string[]): Promise<void> {
  if (!isTauri() || paths.length === 0) return;
  await invoke("release_send_cache", { paths });
}

export async function pickFilePaths(): Promise<string[]> {
  const selected = await open({
    multiple: true,
    directory: false,
    title: "Choisir des fichiers",
  });
  if (!selected) return [];
  const paths = Array.isArray(selected) ? selected : [selected];
  if (paths.some((path) => path.startsWith("content:"))) {
    return invoke<string[]>("materialize_paths", { paths });
  }
  return paths;
}
