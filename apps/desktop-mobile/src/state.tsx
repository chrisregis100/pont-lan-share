import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import type {
  BrowserSessionInfo,
  HistoryEntry,
  HotspotPlan,
  IncomingRequest,
  LocalDevice,
  Peer,
  Settings,
  TransferSnapshot,
} from "@pont/protocol";
import * as api from "./lib/api";
import type { FilePreview } from "./lib/api";

export type Page =
  | "send"
  | "receive"
  | "history"
  | "settings"
  | "files"
  | "pick"
  | "transfer"
  | "qr"
  | "scan"
  | "direct"
  | "text"
  | "ip";

interface PontState {
  desktop: boolean;
  booting: boolean;
  bootError: string | null;
  device: LocalDevice | null;
  settings: Settings | null;
  peers: Peer[];
  incoming: IncomingRequest | null;
  transfers: TransferSnapshot[];
  history: HistoryEntry[];
  browser: BrowserSessionInfo | null;
  plan: HotspotPlan | null;
  platform: string;
  selection: FilePreview[];
  page: Page;
  searching: boolean;
  toast: string | null;
  panelOpen: boolean;
  textDraft: string;
  focusId: string | null;
  setPage: (page: Page) => void;
  setTextDraft: (value: string) => void;
  showToast: (message: string) => void;
  closePanel: () => void;
  clearSelection: () => void;
  removeFile: (path: string) => void;
  pickFiles: () => Promise<void>;
  pickFolder: () => void;
  search: () => Promise<void>;
  addAddress: (address: string, fingerprint?: string) => Promise<boolean>;
  sendTo: (fingerprint: string) => Promise<void>;
  sendDraft: (fingerprint: string) => Promise<void>;
  decide: (accept: boolean) => Promise<void>;
  cancel: (id: string) => Promise<void>;
  saveSettings: (next: Settings) => Promise<void>;
  shareBrowser: (paths?: string[]) => Promise<void>;
  stopBrowser: () => Promise<void>;
  openFolder: () => Promise<void>;
}

const PontContext = createContext<PontState | null>(null);

function useDesktop(): boolean {
  const [desktop, setDesktop] = useState(() => window.matchMedia("(min-width: 960px)").matches);
  useEffect(() => {
    const media = window.matchMedia("(min-width: 960px)");
    const onChange = () => setDesktop(media.matches);
    media.addEventListener("change", onChange);
    return () => media.removeEventListener("change", onChange);
  }, []);
  return desktop;
}

function upsertTransfer(list: TransferSnapshot[], next: TransferSnapshot): TransferSnapshot[] {
  const index = list.findIndex((item) => item.id === next.id);
  if (index === -1) return [next, ...list];
  const copy = list.slice();
  copy[index] = next;
  return copy;
}

function message(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

export function PontProvider({ children }: { children: ReactNode }) {
  const desktop = useDesktop();
  const [booting, setBooting] = useState(true);
  const [bootError, setBootError] = useState<string | null>(null);
  const [device, setDevice] = useState<LocalDevice | null>(null);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [peers, setPeers] = useState<Peer[]>([]);
  const [incoming, setIncoming] = useState<IncomingRequest | null>(null);
  const [transfers, setTransfers] = useState<TransferSnapshot[]>([]);
  const [history, setHistory] = useState<HistoryEntry[]>([]);
  const [browser, setBrowser] = useState<BrowserSessionInfo | null>(null);
  const [plan, setPlan] = useState<HotspotPlan | null>(null);
  const [platform, setPlatform] = useState("linux");
  const [selection, setSelection] = useState<FilePreview[]>([]);
  const [page, setPage] = useState<Page>("send");
  const [searching, setSearching] = useState(true);
  const [toast, setToast] = useState<string | null>(null);
  const [panelOpen, setPanelOpen] = useState(false);
  const [textDraft, setTextDraft] = useState("");
  const [focusId, setFocusId] = useState<string | null>(null);

  const showToast = useCallback((value: string) => setToast(value), []);

  useEffect(() => {
    if (!toast) return;
    const timer = window.setTimeout(() => setToast(null), 4200);
    return () => window.clearTimeout(timer);
  }, [toast]);

  useEffect(() => {
    const timer = window.setTimeout(() => setSearching(false), 8000);
    return () => window.clearTimeout(timer);
  }, []);

  useEffect(() => {
    const theme = settings?.theme ?? "system";
    const media = window.matchMedia("(prefers-color-scheme: dark)");
    const apply = () => {
      const dark = theme === "dark" || (theme === "system" && media.matches);
      document.documentElement.classList.toggle("dark", dark);
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, [settings?.theme]);

  const desktopRef = useRef(desktop);
  desktopRef.current = desktop;

  useEffect(() => {
    let stop = () => {};
    let alive = true;
    void (async () => {
      try {
        if (!api.isTauri()) {
          setBootError("Ouvrez Pont avec pnpm tauri dev : l’interface parle au cœur Rust.");
          return;
        }
        stop = await api.onPontEvent((event) => {
          if (event.type === "peers") {
            setPeers(event.data);
            if (event.data.length > 0) setSearching(false);
          } else if (event.type === "incoming") {
            setIncoming(event.data);
          } else if (event.type === "incoming-closed") {
            setIncoming((current) => (current?.id === event.data.requestId ? null : current));
          } else if (event.type === "transfer") {
            setTransfers((current) => upsertTransfer(current, event.data));
            setFocusId(event.data.id);
            setPanelOpen(true);
            if (!desktopRef.current && event.data.status !== "preparing") setPage("transfer");
            if (["done", "refused", "cancelled", "error"].includes(event.data.status)) {
              void api.listHistory().then(setHistory).catch(() => undefined);
            }
          } else if (event.type === "browser") {
            setBrowser(event.data);
          }
        });
        const snapshot = await api.bootstrap();
        if (!alive) return;
        setDevice(snapshot.device);
        setSettings(snapshot.settings);
        setPeers(snapshot.peers);
        setIncoming(snapshot.incoming);
        setTransfers(snapshot.transfers);
        setHistory(snapshot.history);
        setBrowser(snapshot.browser);
        setPlan(snapshot.plan);
        setPlatform(snapshot.platform);
        if (snapshot.peers.length > 0) setSearching(false);
        setBootError(null);
      } catch (error) {
        if (alive) setBootError(message(error));
      } finally {
        if (alive) setBooting(false);
      }
    })();
    return () => {
      alive = false;
      stop();
    };
  }, []);

  const addPaths = useCallback(async (paths: string[]) => {
    const inspected = await api.inspectPaths(paths);
    if (inspected.skippedDirectories) {
      showToast("Les dossiers complets arrivent dans la V1. Choisissez des fichiers.");
    }
    setSelection((current) => {
      const known = new Set(current.map((file) => file.path));
      return [...current, ...inspected.files.filter((file) => !known.has(file.path))];
    });
    if (inspected.files.length > 0 && !desktop) setPage("files");
  }, [desktop, showToast]);

  const pickFiles = useCallback(async () => {
    try {
      const paths = await api.pickFilePaths();
      if (paths.length === 0) return;
      await addPaths(paths);
    } catch (error) {
      showToast(message(error));
    }
  }, [addPaths, showToast]);

  const pickFolder = useCallback(() => {
    showToast("Les dossiers complets arrivent dans la V1. Choisissez des fichiers.");
  }, [showToast]);

  useEffect(() => {
    if (!api.isTauri()) return;
    let unlisten = () => {};
    void import("@tauri-apps/api/webview").then(async ({ getCurrentWebview }) => {
      unlisten = await getCurrentWebview().onDragDropEvent((event) => {
        if (event.payload.type === "drop") void addPaths(event.payload.paths);
      });
    }).catch(() => undefined);
    return () => unlisten();
  }, [addPaths]);

  const search = useCallback(async () => {
    setSearching(true);
    try {
      const found = await api.refreshScan();
      setPeers(found);
      if (found.length === 0) showToast("Aucun appareil trouvé sur ce réseau.");
    } catch (error) {
      showToast(message(error));
    } finally {
      setSearching(false);
    }
  }, [showToast]);

  const addAddress = useCallback(async (address: string, fingerprint?: string) => {
    try {
      const peer = await api.addByAddress(address, fingerprint);
      setPeers((current) => {
        const rest = current.filter((item) => item.fingerprint !== peer.fingerprint);
        return [...rest, peer].sort((left, right) => left.alias.localeCompare(right.alias, "fr"));
      });
      showToast(`${peer.alias} ajouté · code ${peer.trustCode}`);
      setPage("send");
      return true;
    } catch (error) {
      showToast(message(error));
      return false;
    }
  }, [showToast]);

  const sendTo = useCallback(async (fingerprint: string) => {
    if (selection.length === 0) {
      showToast("Choisissez d'abord des fichiers.");
      return;
    }
    const paths = selection.map((file) => file.path);
    setPanelOpen(true);
    if (!desktop) setPage("transfer");
    try {
      await api.sendFiles(fingerprint, paths);
      setSelection([]);
      void api.releaseSendCache(paths);
    } catch (error) {
      showToast(message(error));
    }
  }, [desktop, selection, showToast]);

  const sendDraft = useCallback(async (fingerprint: string) => {
    const text = textDraft.trim();
    if (!text) {
      showToast("Le texte est vide.");
      return;
    }
    setPanelOpen(true);
    if (!desktop) setPage("transfer");
    try {
      await api.sendText(fingerprint, text);
      setTextDraft("");
      setPage(desktop ? "send" : "transfer");
    } catch (error) {
      showToast(message(error));
    }
  }, [desktop, showToast, textDraft]);

  const decide = useCallback(async (accept: boolean) => {
    if (!incoming) return;
    const id = incoming.id;
    setIncoming(null);
    if (accept) {
      setPanelOpen(true);
      if (!desktop) setPage("transfer");
    }
    try {
      await api.decideRequest(id, accept);
    } catch (error) {
      showToast(message(error));
    }
  }, [desktop, incoming, showToast]);

  const cancel = useCallback(async (id: string) => {
    try {
      await api.cancelTransfer(id);
    } catch (error) {
      showToast(message(error));
    }
  }, [showToast]);

  const saveSettings = useCallback(async (next: Settings) => {
    try {
      const saved = await api.updateSettings(next);
      setSettings(saved);
      setDevice((current) => (current ? { ...current, alias: saved.alias } : current));
    } catch (error) {
      showToast(message(error));
    }
  }, [showToast]);

  const shareBrowser = useCallback(async (paths?: string[]) => {
    try {
      const session = await api.startBrowserShare(paths ?? selection.map((file) => file.path));
      setBrowser(session);
    } catch (error) {
      showToast(message(error));
    }
  }, [selection, showToast]);

  const stopBrowser = useCallback(async () => {
    try {
      await api.stopBrowserShare();
      setBrowser(null);
    } catch (error) {
      showToast(message(error));
    }
  }, [showToast]);

  const openFolder = useCallback(async () => {
    try {
      await api.openDownloadFolder();
    } catch (error) {
      showToast(message(error));
    }
  }, [showToast]);

  const value = useMemo<PontState>(() => ({
    desktop,
    booting,
    bootError,
    device,
    settings,
    peers,
    incoming,
    transfers,
    history,
    browser,
    plan,
    platform,
    selection,
    page,
    searching,
    toast,
    panelOpen,
    textDraft,
    focusId,
    setPage,
    setTextDraft,
    showToast,
    closePanel: () => setPanelOpen(false),
    clearSelection: () => {
      setSelection((current) => {
        void api.releaseSendCache(current.map((file) => file.path));
        return [];
      });
    },
    removeFile: (path: string) => {
      setSelection((current) => current.filter((file) => file.path !== path));
      void api.releaseSendCache([path]);
    },
    pickFiles,
    pickFolder,
    search,
    addAddress,
    sendTo,
    sendDraft,
    decide,
    cancel,
    saveSettings,
    shareBrowser,
    stopBrowser,
    openFolder,
  }), [
    desktop, booting, bootError, device, settings, peers, incoming, transfers, history, browser,
    plan, platform, selection, page, searching, toast, panelOpen, textDraft, focusId, showToast,
    pickFiles, pickFolder, search, addAddress, sendTo, sendDraft, decide, cancel, saveSettings,
    shareBrowser, stopBrowser, openFolder,
  ]);

  return <PontContext.Provider value={value}>{children}</PontContext.Provider>;
}

export function usePont(): PontState {
  const value = useContext(PontContext);
  if (!value) throw new Error("PontProvider manquant");
  return value;
}
