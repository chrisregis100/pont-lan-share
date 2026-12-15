/** Formes JSON partagées avec le cœur Rust (`pont-core`). Champs en camelCase. */

export interface Settings {
  alias: string;
  downloadDir: string;
  askConfirmation: boolean;
  visible: boolean;
  /** `light`, `dark` ou `system`. */
  theme: string;
  language: string;
  launchAtStartup: boolean;
  welcomeDone: boolean;
}

export interface LocalDevice {
  alias: string;
  fingerprint: string;
  trustCode: string;
  port: number;
  deviceModel: string;
  deviceType: string;
  localIp: string | null;
  ssid: string | null;
  protocolVersion: string;
}

export interface Peer {
  alias: string;
  fingerprint: string;
  trustCode: string;
  port: number;
  protocol: string;
  deviceModel: string;
  deviceType: string;
  ip: string;
  lastSeenMs: number;
  manual: boolean;
  verified: boolean;
}

export interface FileDto {
  id: string;
  fileName: string;
  size: number;
  fileType: string;
  sha256?: string | null;
  preview?: string | null;
}

export interface IncomingRequest {
  id: string;
  alias: string;
  fingerprint: string;
  trustCode: string;
  deviceModel: string;
  deviceType: string;
  files: FileDto[];
  totalSize: number;
  fromBrowser: boolean;
}

export interface FileProgress {
  id: string;
  fileName: string;
  size: number;
  transferred: number;
  status: string;
}

export interface TransferSnapshot {
  id: string;
  sessionId: string | null;
  direction: string;
  peerAlias: string;
  peerFingerprint: string;
  status: string;
  files: FileProgress[];
  bytesDone: number;
  bytesTotal: number;
  speedBps: number;
  etaSeconds: number | null;
  error: string | null;
}

export interface HistoryEntry {
  id: string;
  direction: string;
  peerAlias: string;
  peerFingerprint: string;
  fileName: string;
  size: number;
  status: string;
  kind: string;
  createdAt: number;
}

export interface SharedFileInfo {
  id: string;
  fileName: string;
  size: number;
  fileType: string;
}

export interface BrowserSessionInfo {
  token: string;
  port: number;
  sessionId: string;
  url: string;
  files: SharedFileInfo[];
  /** Renseigné si l'adresse du QR n'est pas joignable depuis un téléphone. */
  lanWarning: string | null;
}

export interface HotspotStep {
  title: string;
  body: string;
}

export interface HotspotPlan {
  mode: string;
  implemented: boolean;
  variant: string;
  ssid: string | null;
  password: string | null;
  wifiQr: string | null;
  title: string;
  subtitle: string;
  intro: string;
  steps: HotspotStep[];
  footnote: string;
  primaryLabel: string;
  skeletonNote: string | null;
}

export interface PairingPayload {
  v: number;
  alias: string;
  ip: string;
  port: number;
  fingerprint: string;
  protocol: string;
}

export type AppEvent =
  | { type: "peers"; data: Peer[] }
  | { type: "incoming"; data: IncomingRequest }
  | { type: "incoming-closed"; data: { requestId: string } }
  | { type: "transfer"; data: TransferSnapshot }
  | { type: "browser"; data: BrowserSessionInfo | null };
