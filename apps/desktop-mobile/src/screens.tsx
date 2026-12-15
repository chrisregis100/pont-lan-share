import { useEffect, useMemo, useState, type ReactNode } from "react";
import QRCode from "qrcode";
import jsQR from "jsqr";
import type { HistoryEntry, Peer, Settings, TransferSnapshot } from "@pont/protocol";
import { ensureCamera, qrPayload } from "./lib/api";
import {
  dayLabel,
  directionLabel,
  formatBytes,
  formatCount,
  formatEta,
  formatSpeed,
  percentOf,
  shortDir,
  statusLabel,
} from "./lib/format";
import { parsePairing } from "./lib/pairing";
import { usePont, type Page } from "./state";
import { DeviceGlyph, FileLine, FileMark, Radar, Toggle, peerHint } from "./ui/bits";
import {
  IconCheck,
  IconClock,
  IconFile,
  IconFolder,
  IconGlobe,
  IconInbox,
  IconQr,
  PontMark,
  IconSearch,
  IconSend,
  IconSettings,
  IconShield,
  IconText,
  IconUpload,
  IconWifi,
  IconX,
} from "./ui/icons";

export function BootScreen({ error }: { error: string | null }) {
  return (
    <div className="hero" style={{ minHeight: "100%" }}>
      <div className="welcome-logo"><PontMark width={52} /></div>
      <h1 className="ti">Pont</h1>
      <p className="body sec">{error ?? "Ouverture de Pont…"}</p>
    </div>
  );
}

export function WelcomeScreen() {
  const { settings, saveSettings } = usePont();
  if (!settings) return null;
  const continueWith = (welcomeDone: boolean) => {
    void saveSettings({ ...settings, welcomeDone });
  };
  return (
    <div className="page" style={{ maxWidth: 480, margin: "0 auto", justifyContent: "center" }}>
      <div className="hero">
        <div className="welcome-logo"><PontMark width={56} /></div>
        <h1 className="disp">Bienvenue sur Pont</h1>
        <p className="body sec">
          Envoyez fichiers, photos et texte entre vos appareils, directement sur votre réseau local, sans Internet.
        </p>
      </div>
      <div className="card">
        <div className="row" style={{ gap: 12 }}>
          <span className="mark t-brand"><IconWifi size={18} /></span>
          <div>
            <div className="bs">Accès au réseau local</div>
            <div className="cap sec">Nécessaire pour trouver les appareils proches et recevoir des fichiers. Rien n’est envoyé sur Internet.</div>
          </div>
        </div>
        <div className="row" style={{ gap: 12 }}>
          <span className="mark t-teal"><IconFolder size={18} /></span>
          <div>
            <div className="bs">Accès aux fichiers</div>
            <div className="cap sec">Pour choisir les fichiers à envoyer et enregistrer ceux que vous recevez.</div>
          </div>
        </div>
      </div>
      <button type="button" className="btn b-primary block" onClick={() => continueWith(true)}>Autoriser et continuer</button>
      <button type="button" className="btn b-ghost block" onClick={() => continueWith(true)}>Plus tard</button>
      <p className="cap muted" style={{ textAlign: "center" }}>
        Sur ordinateur, le pare-feu du système peut demander une autorisation au premier lancement.
      </p>
    </div>
  );
}

function wifiChip(ssid: string | null | undefined) {
  return <span className="chip"><IconWifi size={14} />{ssid ? `Wi-Fi · ${ssid}` : "Réseau local"}</span>;
}

export function DeviceButton({
  peer,
  selected,
  onSelect,
}: {
  peer: Peer;
  selected?: boolean;
  onSelect: () => void;
}) {
  return (
    <button
      type="button"
      className={selected ? "dcard sel" : "dcard"}
      onClick={onSelect}
    >
      <span className="mark t-brand"><DeviceGlyph type={peer.deviceType} /></span>
      <span className="grow">
        <span className="bs ell" style={{ display: "block" }}>{peer.alias}</span>
        <span className="cap muted">{peerHint(peer)}</span>
      </span>
      <span className="code">{peer.trustCode}</span>
    </button>
  );
}

function DeviceTile({ peer, onSelect }: { peer: Peer; onSelect: () => void }) {
  return (
    <button type="button" className="dtile" onClick={onSelect}>
      <span className="mark t-brand"><DeviceGlyph type={peer.deviceType} /></span>
      <span className="bs ell" style={{ maxWidth: "100%" }}>{peer.alias}</span>
      <span className="cap muted">{peer.deviceModel}</span>
      <span className="code">{peer.trustCode}</span>
    </button>
  );
}

export function SendDesktop() {
  const pont = usePont();
  const total = pont.selection.reduce((sum, file) => sum + file.size, 0);
  return (
    <>
      <header className="row between">
        <div>
          <h1 className="ti">Envoyer</h1>
          <p className="cap sec" style={{ margin: "4px 0 0" }}>Choisissez des fichiers, puis un appareil proche</p>
        </div>
        <div className="row" style={{ gap: 8 }}>
          <button type="button" className="btn sm b-outline" onClick={() => pont.setPage("ip")}>Ajouter par IP</button>
          <button type="button" className="btn sm b-outline" onClick={() => pont.setPage("scan")}><IconQr size={16} />Scanner un QR</button>
        </div>
      </header>
      <div className="dcols">
        <div className="drop" style={{ flex: 1 }}>
          <div className="drop-ill"><IconUpload size={32} /></div>
          <div className="hd">Glissez vos fichiers ici</div>
          <div className="cap sec">ou choisissez-les sur cet ordinateur</div>
          <div className="row" style={{ gap: 8, marginTop: 8 }}>
            <button type="button" className="btn sm b-primary" onClick={() => void pont.pickFiles()}>Choisir des fichiers</button>
            <button type="button" className="btn sm b-secondary" onClick={pont.pickFolder}>Choisir un dossier</button>
            <button type="button" className="btn sm b-secondary" onClick={() => pont.setPage("text")}>Envoyer du texte</button>
          </div>
          {pont.selection.length > 0 ? (
            <div style={{ marginTop: 18, width: "100%" }}>
              <div className="row between">
                <span className="slabel">Sélection en cours</span>
                <span className="cap">{formatCount(pont.selection.length, "fichier", "fichiers")} · {formatBytes(total)}</span>
              </div>
              <div className="row" style={{ gap: 8, flexWrap: "wrap", marginTop: 8 }}>
                {pont.selection.map((file) => (
                  <span className="fchip" key={file.path}>
                    <FileMark name={file.name} />
                    {file.name}
                    <span className="muted">{formatBytes(file.size)}</span>
                    <button type="button" aria-label={`Retirer ${file.name}`} onClick={() => pont.removeFile(file.path)} style={{ border: 0, background: "transparent" }}><IconX size={14} /></button>
                  </span>
                ))}
              </div>
              <p className="cap sec">Cliquez sur un appareil à droite pour lui envoyer la sélection.</p>
              <button type="button" className="btn b-ghost sm" onClick={pont.clearSelection}>Vider</button>
            </div>
          ) : null}
        </div>
        <aside className="dside">
          <div className="row between">
            <span className="hd">Appareils à proximité</span>
            <button type="button" className="btn sm b-ghost" onClick={() => void pont.search()}><IconSearch size={16} />Rechercher</button>
          </div>
          {pont.peers.length === 0 ? <EmptyPeers /> : (
            <div className="tiles">
              {pont.peers.map((peer) => (
                <DeviceTile key={peer.fingerprint} peer={peer} onSelect={() => void pont.sendTo(peer.fingerprint)} />
              ))}
            </div>
          )}
          <button type="button" className="dcard" onClick={() => void pont.shareBrowser()}>
            <span className="mark t-teal"><IconGlobe /></span>
            <span className="grow">
              <span className="bs" style={{ display: "block" }}>Partager via navigateur</span>
              <span className="cap muted">Sans installation</span>
            </span>
          </button>
          <button type="button" className="btn b-ghost" onClick={() => pont.setPage("direct")}>Pas de Wi-Fi commun ? Créer une connexion directe</button>
        </aside>
      </div>
    </>
  );
}

export function SendMobile() {
  const pont = usePont();
  return (
    <div className="page">
      <header>
        <div className="row between">
          <div className="row" style={{ gap: 10 }}>
            <span className="logo-sm"><PontMark width={20} /></span>
            <strong>Pont</strong>
          </div>
          {wifiChip(pont.device?.ssid)}
        </div>
        <p className="cap sec" style={{ margin: "8px 0 0" }}>
          {pont.device?.alias} · code <span className="mono">{pont.device?.trustCode}</span>
        </p>
      </header>
      <div className="qa-row">
        <button type="button" className="qa" onClick={() => void pont.pickFiles()}><IconFile /><span>Fichiers</span></button>
        <button type="button" className="qa" onClick={pont.pickFolder}><IconFolder /><span>Dossier</span></button>
        <button type="button" className="qa" onClick={() => pont.setPage("text")}><IconText /><span>Texte</span></button>
      </div>
      <div className="row between">
        <h2 className="hd">Appareils à proximité</h2>
        <button type="button" className="btn sm b-ghost" onClick={() => void pont.search()}>Rechercher</button>
      </div>
      {pont.peers.length === 0 ? <EmptyPeers /> : (
        <div className="list">
          {pont.peers.map((peer) => (
            <DeviceButton
              key={peer.fingerprint}
              peer={peer}
              onSelect={() => {
                if (pont.selection.length === 0) void pont.pickFiles();
                else pont.setPage("pick");
              }}
            />
          ))}
        </div>
      )}
      <div className="row" style={{ gap: 8 }}>
        <button type="button" className="btn sm b-outline" style={{ flex: 1 }} onClick={() => pont.setPage("ip")}>Ajouter par IP</button>
        <button type="button" className="btn sm b-outline" style={{ flex: 1 }} onClick={() => pont.setPage("scan")}>Scanner un QR</button>
      </div>
      <button type="button" className="card" onClick={() => void pont.shareBrowser()} style={{ textAlign: "left" }}>
        <div className="bs">Partager via navigateur</div>
        <div className="cap sec">L’autre appareil n’a rien à installer</div>
      </button>
      <button type="button" className="btn b-ghost" onClick={() => pont.setPage("direct")}>Pas de Wi-Fi commun ? Créer une connexion directe</button>
    </div>
  );
}

function EmptyPeers() {
  const { searching, search } = usePont();
  return (
    <div className="card" style={{ alignItems: "center", textAlign: "center" }}>
      <Radar spinning={searching} />
      <div className="bs">{searching ? "Recherche des appareils…" : "Aucun appareil trouvé"}</div>
      <p className="cap sec">
        {searching
          ? "Ouvrez Pont sur l’autre appareil, connecté au même Wi-Fi."
          : "Vérifiez que les deux appareils sont sur le même Wi-Fi."}
      </p>
      {!searching ? (
        <p className="cap sec">Aucun appareil ? Certains réseaux Wi-Fi publics isolent les appareils entre eux. Essayez le mode « Pas de Wi-Fi commun ».</p>
      ) : null}
      <button type="button" className="btn sm b-secondary" onClick={() => void search()}>Rechercher à nouveau</button>
    </div>
  );
}

export function FilesScreen() {
  const pont = usePont();
  const total = pont.selection.reduce((sum, file) => sum + file.size, 0);
  return (
    <div className="page">
      <header className="row between">
        <h1 className="ti">Sélection</h1>
        <button type="button" className="btn b-ghost" onClick={pont.clearSelection}>Tout retirer</button>
      </header>
      <button type="button" className="drop" onClick={() => void pont.pickFiles()}>
        <div className="bs">Ajouter des fichiers</div>
        <div className="cap sec">Photos, vidéos, documents…</div>
      </button>
      <div className="cap sec">{formatCount(pont.selection.length, "fichier sélectionné", "fichiers sélectionnés")} · {formatBytes(total)} au total</div>
      <div className="card">
        {pont.selection.map((file) => (
          <div className="row" key={file.path}>
            <div className="grow"><FileLine name={file.name} detail={formatBytes(file.size)} /></div>
            <button type="button" aria-label={`Retirer ${file.name}`} onClick={() => pont.removeFile(file.path)} style={{ border: 0, background: "transparent" }}><IconX /></button>
          </div>
        ))}
      </div>
      <p className="note n-info"><IconShield size={18} />Les fichiers sont envoyés directement, chiffrés, sans passer par Internet.</p>
      <button type="button" className="btn b-primary block" disabled={pont.selection.length === 0} onClick={() => pont.setPage("pick")}>Choisir le destinataire</button>
    </div>
  );
}

export function PickScreen() {
  const pont = usePont();
  const total = pont.selection.reduce((sum, file) => sum + file.size, 0);
  const [target, setTarget] = useState<string | null>(pont.peers[0]?.fingerprint ?? null);
  const chosen = pont.peers.find((peer) => peer.fingerprint === target) ?? null;
  return (
    <div className="page">
      <button type="button" className="btn b-ghost" onClick={() => pont.setPage("files")}>Retour</button>
      <h1 className="ti">Envoyer à…</h1>
      <button type="button" className="dcard" onClick={() => pont.setPage("files")}>
        <FileMark name={pont.selection[0]?.name ?? "fichier"} />
        <span className="grow">
          <span className="bs" style={{ display: "block" }}>
            {pont.selection.length > 1 ? `${pont.selection[0]?.name ?? "Fichiers"} et ${pont.selection.length - 1} autres` : pont.selection[0]?.name}
          </span>
          <span className="cap muted">{formatBytes(total)} · appuyez pour modifier</span>
        </span>
      </button>
      <div className="slabel">Appareils à proximité</div>
      <div className="list">
        {pont.peers.map((peer) => (
          <DeviceButton key={peer.fingerprint} peer={peer} selected={peer.fingerprint === target} onSelect={() => setTarget(peer.fingerprint)} />
        ))}
        <button type="button" className="dcard" onClick={() => void pont.shareBrowser()}>
          <span className="mark t-teal"><IconGlobe /></span>
          <span className="grow"><span className="bs" style={{ display: "block" }}>Partager via navigateur</span><span className="cap muted">Sans installation</span></span>
        </button>
      </div>
      {chosen ? (
        <p className="note n-info">Vérifiez que le code <span className="mono">{chosen.trustCode}</span> correspond à celui affiché sur {chosen.alias}.</p>
      ) : null}
      <button type="button" className="btn b-primary block" disabled={!chosen} onClick={() => chosen && void pont.sendTo(chosen.fingerprint)}>
        Envoyer{chosen ? ` à ${chosen.alias}` : ""}
      </button>
    </div>
  );
}

export function ReceiveView() {
  const pont = usePont();
  return (
    <div className={pont.desktop ? "stack" : "page"} style={{ gap: 16 }}>
      <div>
        <h1 className="ti">Recevoir</h1>
        <p className="cap sec">Visible sur le réseau · les appareils proches peuvent vous envoyer des fichiers</p>
      </div>
      <div className="card">
        <div className="row between">
          <div>
            <div className="bs">{pont.settings?.visible ? "Vous êtes visible" : "Vous êtes masqué"}</div>
            <div className="cap sec">Code {pont.device?.trustCode} · port {pont.device?.port}</div>
          </div>
          {wifiChip(pont.device?.ssid)}
        </div>
        <p className="body sec">Les demandes apparaissent ici. Comparez le code de l’expéditeur avant d’accepter.</p>
      </div>
      <button type="button" className="btn b-primary" onClick={() => void pont.shareBrowser()}>Partager via navigateur</button>
    </div>
  );
}

export function HistoryView() {
  const { history, desktop } = usePont();
  const [filter, setFilter] = useState<"all" | "in" | "out">("all");
  const [query, setQuery] = useState("");
  const visible = history.filter((entry) => {
    if (filter === "in" && entry.direction !== "in") return false;
    if (filter === "out" && entry.direction !== "out") return false;
    const haystack = `${entry.fileName} ${entry.peerAlias}`.toLowerCase();
    return haystack.includes(query.trim().toLowerCase());
  });
  const groups = useMemo(() => groupHistory(visible), [visible]);
  return (
    <div className={desktop ? "stack" : "page"} style={{ gap: 16 }}>
      <div className="row between">
        <div>
          <h1 className="ti">Historique</h1>
          <p className="cap sec">Transferts reçus et envoyés</p>
        </div>
      </div>
      <label className="searchbox">
        <IconSearch size={16} />
        <input value={query} onChange={(event) => setQuery(event.target.value)} placeholder="Rechercher un fichier ou un appareil" aria-label="Rechercher un fichier ou un appareil" />
      </label>
      <div className="seg">
        <button type="button" className={filter === "all" ? "on" : ""} onClick={() => setFilter("all")}>Tous</button>
        <button type="button" className={filter === "in" ? "on" : ""} onClick={() => setFilter("in")}>Reçus</button>
        <button type="button" className={filter === "out" ? "on" : ""} onClick={() => setFilter("out")}>Envoyés</button>
      </div>
      {desktop ? <HistoryTable groups={groups} /> : <HistoryList groups={groups} />}
    </div>
  );
}

function groupHistory(entries: HistoryEntry[]): Array<{ label: string; entries: HistoryEntry[] }> {
  const groups: Array<{ label: string; entries: HistoryEntry[] }> = [];
  for (const entry of entries) {
    const label = dayLabel(entry.createdAt);
    const last = groups[groups.length - 1];
    if (!last || last.label !== label) groups.push({ label, entries: [entry] });
    else last.entries.push(entry);
  }
  return groups;
}

function HistoryList({ groups }: { groups: Array<{ label: string; entries: HistoryEntry[] }> }) {
  if (groups.length === 0) return <p className="cap sec">Aucun transfert pour l’instant.</p>;
  return (
    <div className="stack" style={{ gap: 16 }}>
      {groups.map((group) => (
        <section key={group.label}>
          <div className="slabel">{group.label}</div>
          <div className="list" style={{ marginTop: 8 }}>
            {group.entries.map((entry) => (
              <div className="dcard" key={entry.id}>
                <FileMark name={entry.fileName} />
                <div className="grow">
                  <div className="bs ell">{entry.fileName}</div>
                  <div className="cap muted">
                    {directionLabel(entry.direction)} {entry.direction === "out" ? "à" : "de"} {entry.peerAlias} · {formatBytes(entry.size)}{entry.kind === "text" ? " · Texte" : ""}
                  </div>
                </div>
                <span className={`pill ${entry.status}`}>{statusLabel(entry.status)}</span>
              </div>
            ))}
          </div>
        </section>
      ))}
    </div>
  );
}

function HistoryTable({ groups }: { groups: Array<{ label: string; entries: HistoryEntry[] }> }) {
  return (
    <div className="table">
      <div className="tr th"><span>Fichier</span><span>Sens</span><span>Appareil</span><span>Taille</span><span>État</span></div>
      {groups.map((group) => (
        <div key={group.label}>
          <div className="slabel" style={{ padding: "12px 14px 4px" }}>{group.label}</div>
          {group.entries.map((entry) => (
            <div className="tr" key={entry.id}>
              <span className="row" style={{ gap: 8 }}><FileMark name={entry.fileName} />{entry.fileName}</span>
              <span>{directionLabel(entry.direction)}</span>
              <span>{entry.peerAlias}</span>
              <span>{formatBytes(entry.size)}</span>
              <span className={`pill ${entry.status}`}>{statusLabel(entry.status)}</span>
            </div>
          ))}
        </div>
      ))}
    </div>
  );
}

export function SettingsView() {
  const { settings, device, platform, saveSettings, desktop } = usePont();
  const [alias, setAlias] = useState(settings?.alias ?? "");
  useEffect(() => setAlias(settings?.alias ?? ""), [settings?.alias]);
  if (!settings || !device) return null;
  const patch = (partial: Partial<Settings>) => {
    void saveSettings({ ...settings, ...partial });
  };
  const commitAlias = () => {
    const next = alias.trim();
    if (next && next !== settings.alias) void saveSettings({ ...settings, alias: next });
  };
  const desktopOs = platform === "linux" || platform === "windows" || platform === "macos";
  return (
    <div className={desktop ? "stack" : "page"} style={{ gap: 16 }}>
      <div>
        <h1 className="ti">Réglages</h1>
        <p className="cap sec">Appareil, réception et apparence</p>
      </div>
      {!desktop ? (
        <div className="card">
          <div className="bs">{device.alias}</div>
          <div className="cap">Code de confiance · <span className="mono">{device.trustCode}</span></div>
        </div>
      ) : null}
      <div className="setgrid">
        <section className="card">
          <div className="slabel">Appareil</div>
          <label className="field">
            Nom de l’appareil
            <input className="input" value={alias} onChange={(event) => setAlias(event.target.value)} onBlur={commitAlias} onKeyDown={(event) => { if (event.key === "Enter") event.currentTarget.blur(); }} />
          </label>
          <div className="srow">
            <div className="grow">
              <div className="bs">Code de confiance affiché aux autres</div>
              <div className="mono" style={{ marginTop: 4 }}>{device.trustCode}</div>
            </div>
          </div>
        </section>
        <section className="card">
          <div className="slabel">Apparence</div>
          <div className="field">
            <span>Thème</span>
            <div className="seg">
              {[["light", "Clair"], ["system", "Système"], ["dark", "Sombre"]].map(([value, label]) => (
                <button key={value} type="button" className={settings.theme === value ? "on" : ""} onClick={() => patch({ theme: value })}>{label}</button>
              ))}
            </div>
          </div>
          <div className="srow">
            <div className="grow"><div className="bs">Langue</div><div className="cap muted">Français</div></div>
          </div>
        </section>
        <section className="card">
          <div className="slabel">Réception</div>
          <div className="srow">
            <div className="grow">
              <div className="bs">Dossier de réception</div>
              <div className="cap muted">{platform === "android" ? "Téléchargements/Pont" : shortDir(settings.downloadDir)}</div>
            </div>
            {platform === "android" ? null : <FolderButton current={settings} />}
          </div>
          {platform === "android" ? <p className="cap muted">Les fichiers reçus sont copiés dans le dossier public Téléchargements, dans Pont.</p> : null}
          <div className="srow">
            <div className="grow">
              <div className="bs">Demander confirmation</div>
              <div className="cap muted">Accepter ou refuser chaque transfert</div>
            </div>
            <Toggle on={settings.askConfirmation} label="Demander confirmation" onToggle={() => patch({ askConfirmation: !settings.askConfirmation })} />
          </div>
          <div className="srow">
            <div className="grow">
              <div className="bs">Visible sur le réseau</div>
              <div className="cap muted">Les autres appareils peuvent vous trouver automatiquement</div>
            </div>
            <Toggle on={settings.visible} label="Visible sur le réseau" onToggle={() => patch({ visible: !settings.visible })} />
          </div>
        </section>
        <section className="card">
          <div className="slabel">Réseau</div>
          <div className="srow">
            <div className="grow">
              <div className="bs">Adresse locale</div>
              <div className="cap muted">Utilisée pour l’ajout par IP</div>
            </div>
            <span className="mono">{device.localIp ?? "—"}:{device.port}</span>
          </div>
          {desktopOs ? (
            <div className="srow">
              <div className="grow">
                <div className="bs">Démarrer avec le système</div>
              </div>
              <Toggle on={settings.launchAtStartup} label="Démarrer avec le système" onToggle={() => patch({ launchAtStartup: !settings.launchAtStartup })} />
            </div>
          ) : null}
          <p className="cap muted">Les réglages PIN et appareils de confiance sont prévus pour la V1.</p>
        </section>
      </div>
    </div>
  );
}

function FolderButton({ current }: { current: Settings }) {
  const { saveSettings, showToast } = usePont();
  return (
    <button
      type="button"
      className="btn sm b-outline"
      onClick={() => {
        void import("@tauri-apps/plugin-dialog").then(async ({ open }) => {
          const selected = await open({ directory: true, multiple: false, title: "Dossier de réception", defaultPath: current.downloadDir });
          if (typeof selected === "string") void saveSettings({ ...current, downloadDir: selected });
        }).catch((error: unknown) => showToast(error instanceof Error ? error.message : "Choix du dossier impossible"));
      }}
    >
      Parcourir…
    </button>
  );
}

export function IncomingDialog() {
  const { incoming, device, settings, decide, desktop } = usePont();
  if (!incoming || !device) return null;
  const body = (
    <>
      {!desktop ? <div className="grab" /> : null}
      <h2 className="hd">{incoming.alias} veut vous envoyer</h2>
      <p className="cap sec">{formatCount(incoming.files.length, "fichier", "fichiers")} · {formatBytes(incoming.totalSize)}</p>
      <div className="trust">
        <IconShield />
        <div className="grow">
          <div className="cap sec">Code de l’expéditeur — vérifiez qu’il correspond à celui affiché sur l’autre appareil</div>
          <div className="mono" style={{ fontSize: 18, marginTop: 4 }}>{incoming.trustCode} · {device.trustCode}</div>
        </div>
      </div>
      <div className="card">
        {incoming.files.map((file) => <FileLine key={file.id} name={file.fileName} detail={formatBytes(file.size)} />)}
      </div>
      <p className="cap muted">Enregistré dans {shortDir(settings?.downloadDir ?? "")}</p>
      <div className="actions">
        <button type="button" className="btn b-danger" onClick={() => void decide(false)}>Refuser</button>
        <button type="button" className="btn b-primary" onClick={() => void decide(true)}>Accepter</button>
      </div>
    </>
  );
  return <div className="scrim" role="dialog" aria-modal="true" aria-label="Demande de réception">{desktop ? <div className="dialog">{body}</div> : <div className="sheet">{body}</div>}</div>;
}

export function TransferPanel() {
  const pont = usePont();
  if (!pont.panelOpen || pont.transfers.length === 0 || !pont.desktop) return null;
  return (
    <aside className="panel" aria-label="Transferts en cours">
      <div className="row between">
        <h2 className="hd">Transferts en cours</h2>
        <button type="button" className="ib" aria-label="Fermer" onClick={pont.closePanel}><IconX size={16} /></button>
      </div>
      {pont.transfers.slice(0, 3).map((transfer) => <TransferCard key={transfer.id} transfer={transfer} />)}
    </aside>
  );
}

export function TransferScreen() {
  const pont = usePont();
  const transfer = pont.transfers.find((item) => item.id === pont.focusId) ?? pont.transfers[0];
  return (
    <div className="page">
      {!transfer ? <p className="body sec">Préparation…</p> : <TransferCard transfer={transfer} large />}
      <button type="button" className="btn b-secondary block" onClick={() => pont.setPage("send")}>
        {transfer && isTerminal(transfer.status) ? "Terminé" : "Retour"}
      </button>
    </div>
  );
}

function isTerminal(status: string): boolean {
  return ["done", "refused", "cancelled", "error"].includes(status);
}

function TransferCard({ transfer, large = false }: { transfer: TransferSnapshot; large?: boolean }) {
  const { cancel, openFolder } = usePont();
  const percent = percentOf(transfer.bytesDone, transfer.bytesTotal);
  const incoming = transfer.direction === "in";
  const title = incoming ? `Réception depuis ${transfer.peerAlias}` : `Envoi vers ${transfer.peerAlias}`;
  if (transfer.status === "done") {
    return (
      <div className="tcard" style={{ alignItems: "stretch" }}>
        {large ? <div className="ok-ill"><IconCheck size={36} /></div> : null}
        <div className="bs">{incoming ? "Réception terminée" : "Envoi terminé"}</div>
        <div className="cap sec">{formatCount(transfer.files.length, "fichier", "fichiers")} · {formatBytes(transfer.bytesTotal)}</div>
        {transfer.files.map((file) => <FileLine key={file.id} name={file.fileName} detail={`${formatBytes(file.size)} · ${incoming ? "reçu" : "envoyé"}`} />)}
        <button type="button" className="btn sm b-outline" onClick={() => void openFolder()}>Ouvrir le dossier</button>
      </div>
    );
  }
  return (
    <div className="tcard">
      {large ? (
        <div className="ringp" style={{ ["--p" as string]: percent }}>
          <div className="ringp-in">
            <div className="disp">{percent} %</div>
            <div className="cap sec">{formatBytes(transfer.bytesDone)} / {formatBytes(transfer.bytesTotal)}</div>
          </div>
        </div>
      ) : null}
      <div className="row between">
        <div className="bs">{title}</div>
        <span className="cap">{percent} %</span>
      </div>
      <div className="cap sec">{formatSpeed(transfer.speedBps)} · {formatEta(transfer.etaSeconds) || statusLabel(transfer.status)}</div>
      <div className={transfer.status === "done" ? "pb ok" : "pb"}><div style={{ width: `${percent}%` }} /></div>
      {transfer.files.map((file) => (
        <FileLine
          key={file.id}
          name={file.fileName}
          detail={file.status === "done" ? (incoming ? "terminé" : "envoyé") : file.status === "waiting" ? "En attente" : `${formatBytes(file.transferred)} sur ${formatBytes(file.size)}`}
        />
      ))}
      {!isTerminal(transfer.status) ? (
        <button type="button" className="btn sm b-danger" onClick={() => void cancel(transfer.id)}>Annuler le transfert</button>
      ) : <p className="cap">{statusLabel(transfer.status)}{transfer.error ? ` · ${transfer.error}` : ""}</p>}
    </div>
  );
}

export function IpDialog() {
  const pont = usePont();
  const [address, setAddress] = useState("");
  if (pont.page !== "ip") return null;
  return (
    <div className="scrim" role="dialog" aria-modal="true" aria-label="Ajouter par IP">
      <form className="dialog" onSubmit={(event) => { event.preventDefault(); void pont.addAddress(address); }}>
        <h2 className="hd">Saisir une adresse IP</h2>
        <p className="cap sec">Exemple : 192.168.1.37 ou 192.168.1.37:53317</p>
        <input className="input" value={address} onChange={(event) => setAddress(event.target.value)} placeholder="192.168.1.37" aria-label="Adresse IP" autoFocus />
        <div className="actions">
          <button type="button" className="btn b-secondary" onClick={() => pont.setPage("send")}>Annuler</button>
          <button type="submit" className="btn b-primary">Ajouter</button>
        </div>
      </form>
    </div>
  );
}

export function TextDialog() {
  const pont = usePont();
  const [target, setTarget] = useState(pont.peers[0]?.fingerprint ?? "");
  if (pont.page !== "text") return null;
  return (
    <div className="scrim" role="dialog" aria-modal="true" aria-label="Envoyer du texte">
      <form className="dialog" onSubmit={(event) => { event.preventDefault(); void pont.sendDraft(target); }}>
        <h2 className="hd">Envoyer du texte</h2>
        <textarea className="area" value={pont.textDraft} onChange={(event) => pont.setTextDraft(event.target.value)} placeholder="Votre message" aria-label="Texte à envoyer" />
        <label className="field">
          Destinataire
          <select className="input" value={target} onChange={(event) => setTarget(event.target.value)} aria-label="Destinataire">
            {pont.peers.length === 0 ? <option value="">Aucun appareil</option> : null}
            {pont.peers.map((peer) => <option key={peer.fingerprint} value={peer.fingerprint}>{peer.alias} · {peer.trustCode}</option>)}
          </select>
        </label>
        <div className="actions">
          <button type="button" className="btn b-secondary" onClick={() => pont.setPage("send")}>Annuler</button>
          <button type="submit" className="btn b-primary" disabled={!target}>Envoyer</button>
        </div>
      </form>
    </div>
  );
}

export function QrScreen() {
  const pont = usePont();
  const [image, setImage] = useState("");
  useEffect(() => {
    let alive = true;
    void qrPayload().then(async (payload) => {
      const url = await QRCode.toDataURL(payload, { margin: 1, width: 220, color: { dark: "#0F172A", light: "#FFFFFF" } });
      if (alive) setImage(url);
    }).catch(() => undefined);
    return () => { alive = false; };
  }, []);
  return (
    <div className="page" style={{ alignItems: "center" }}>
      <header className="mh" style={{ alignSelf: "stretch" }}>
        <button type="button" className="ib" aria-label="Retour" onClick={() => pont.setPage("send")}><IconX size={16} /></button>
        <h1 className="hd">Connecter un appareil</h1>
      </header>
      <div className="seg" style={{ alignSelf: "stretch" }}>
        <button type="button" className="on">Mon QR code</button>
        <button type="button" onClick={() => pont.setPage("scan")}>Scanner</button>
      </div>
      <div className="qrbox">{image ? <img src={image} width={220} height={220} alt="QR code de cet appareil" /> : <div style={{ width: 220, height: 220 }} />}</div>
      <p className="cap sec" style={{ textAlign: "center" }}>Scannez ce code avec l’autre appareil pour le connecter, même si la détection automatique échoue.</p>
      <div className="card" style={{ alignSelf: "stretch" }}>
        <div className="srow"><span className="grow cap">Mon appareil</span><strong>{pont.device?.alias}</strong></div>
        <div className="srow"><span className="grow cap">Adresse</span><span className="mono">{pont.device?.localIp ?? "—"}</span></div>
        <div className="srow"><span className="grow cap">Code de confiance</span><span className="mono">{pont.device?.trustCode}</span></div>
      </div>
      <button type="button" className="btn b-outline block" onClick={() => pont.setPage("ip")}>Saisir une adresse IP</button>
    </div>
  );
}

async function waitForCamera(): Promise<boolean> {
  try {
    await ensureCamera(true);
    return true;
  } catch {
    // La boîte Android est affichée. On attend l'accord avant d'ouvrir le flux.
  }
  for (let attempt = 0; attempt < 80; attempt += 1) {
    await new Promise((resolve) => setTimeout(resolve, 250));
    try {
      await ensureCamera(false);
      return true;
    } catch {
      // encore en attente
    }
  }
  return false;
}

export function ScanScreen() {
  const pont = usePont();
  const addAddress = pont.addAddress;
  const [hint, setHint] = useState("Placez le QR code de l’autre appareil dans le cadre");
  useEffect(() => {
    const video = document.querySelector<HTMLVideoElement>("#pont-scan");
    if (!video) return;
    let stream: MediaStream | null = null;
    let frame = 0;
    let stopped = false;
    const canvas = document.createElement("canvas");
    const context = canvas.getContext("2d", { willReadFrequently: true });
    const tick = () => {
      if (stopped || !context || video.readyState < 2) {
        frame = requestAnimationFrame(tick);
        return;
      }
      canvas.width = video.videoWidth;
      canvas.height = video.videoHeight;
      context.drawImage(video, 0, 0);
      const pixels = context.getImageData(0, 0, canvas.width, canvas.height);
      const code = jsQR(pixels.data, pixels.width, pixels.height);
      if (code?.data) {
        const parsed = parsePairing(code.data);
        if (parsed) {
          stopped = true;
          void addAddress(parsed.address, parsed.fingerprint);
          return;
        }
        setHint("Ce QR n’est pas un appareil Pont.");
      }
      frame = requestAnimationFrame(tick);
    };
    const start = async () => {
      const granted = await waitForCamera();
      if (stopped) return;
      if (!granted) {
        setHint("La caméra est indisponible. Saisissez une adresse IP.");
        return;
      }
      try {
        const media = await navigator.mediaDevices.getUserMedia({ video: { facingMode: "environment" } });
        if (stopped) {
          media.getTracks().forEach((track) => track.stop());
          return;
        }
        stream = media;
        video.srcObject = media;
        await video.play();
        frame = requestAnimationFrame(tick);
      } catch {
        if (!stopped) setHint("La caméra est indisponible. Saisissez une adresse IP.");
      }
    };
    void start();
    return () => {
      stopped = true;
      cancelAnimationFrame(frame);
      stream?.getTracks().forEach((track) => track.stop());
    };
  }, [addAddress]);
  return (
    <div className="page">
      <header className="mh">
        <button type="button" className="ib" aria-label="Retour" onClick={() => pont.setPage("send")}><IconX size={16} /></button>
        <h1 className="hd">Connecter un appareil</h1>
      </header>
      <div className="seg">
        <button type="button" onClick={() => pont.setPage("qr")}>Mon QR code</button>
        <button type="button" className="on">Scanner</button>
      </div>
      <div className="scanner">
        <video id="pont-scan" muted playsInline />
        <div className="scanframe"><i className="tl" /><i className="tr" /><i className="bl" /><i className="br" /></div>
      </div>
      <p className="cap sec" style={{ textAlign: "center" }}>{hint}</p>
      <p className="note n-neutral">Détection automatique en panne ? Le QR contient l’adresse et le code de confiance de l’appareil.</p>
      <button type="button" className="btn b-outline block" onClick={() => pont.setPage("ip")}>Saisir une adresse IP</button>
    </div>
  );
}

export function DirectScreen() {
  const pont = usePont();
  const plan = pont.plan;
  const [image, setImage] = useState("");
  useEffect(() => {
    if (!plan?.wifiQr) return;
    void QRCode.toDataURL(plan.wifiQr, { margin: 1, width: 220 }).then(setImage);
  }, [plan?.wifiQr]);
  if (!plan) return null;
  return (
    <div className="page">
      <button type="button" className="btn b-ghost" onClick={() => pont.setPage("send")}>Retour</button>
      <h1 className="ti">{plan.title}</h1>
      <p className="cap sec">{plan.subtitle}</p>
      <p className="body">{plan.intro}</p>
      {plan.variant === "qr" && image ? <div className="qrbox"><img alt="QR Wi-Fi" src={image} width={220} height={220} /></div> : null}
      {plan.ssid ? <div className="card"><div>Nom du réseau <span className="mono">{plan.ssid}</span></div><div>Mot de passe <span className="mono">{plan.password}</span></div></div> : null}
      <div className="steps">
        {plan.steps.map((step, index) => (
          <div className="step-row" key={step.title}>
            <span className="st">{index + 1}</span>
            <div><div className="bs">{step.title}</div><div className="cap sec">{step.body}</div></div>
          </div>
        ))}
      </div>
      {plan.skeletonNote ? <p className="note n-warning">{plan.skeletonNote}</p> : null}
      <p className="cap muted">{plan.footnote}</p>
      <button type="button" className="btn b-primary block" onClick={() => pont.setPage("send")}>{plan.primaryLabel}</button>
    </div>
  );
}

export function BrowserDialog() {
  const pont = usePont();
  const [image, setImage] = useState("");
  const [copied, setCopied] = useState(false);
  const url = pont.browser?.url ?? "";
  useEffect(() => {
    if (!url) return;
    let cancelled = false;
    void QRCode.toDataURL(url, {
      margin: 2,
      width: 320,
      errorCorrectionLevel: "H",
      color: { dark: "#0F172A", light: "#FFFFFF" },
    }).then((value) => {
      if (!cancelled) setImage(value);
    });
    return () => {
      cancelled = true;
    };
  }, [url]);
  if (!pont.browser) return null;
  const session = pont.browser;
  const handleCopy = () => {
    const done = () => {
      setCopied(true);
      pont.showToast("Adresse copiée");
    };
    if (!navigator.clipboard?.writeText) {
      pont.showToast("Sélectionnez l’adresse pour la copier.");
      return;
    }
    void navigator.clipboard.writeText(session.url).then(done).catch(() => pont.showToast("Sélectionnez l’adresse pour la copier."));
  };
  return (
    <div className="scrim" role="dialog" aria-modal="true" aria-label="Partager via navigateur">
      <div className="dialog wide">
        <div className="row between">
          <div>
            <h2 className="hd">Partager via navigateur</h2>
            <p className="cap sec">Pour un téléphone où Pont n’est pas installé</p>
          </div>
          <button type="button" className="ib" aria-label="Fermer" onClick={() => void pont.stopBrowser()}><IconX size={16} /></button>
        </div>
        <div className="stack" style={{ alignItems: "center", gap: 8 }}>
          <div className="qrbox qr-scan">{image ? <img src={image} width={280} height={280} alt="QR à scanner avec le téléphone" /> : <div style={{ width: 280, height: 280 }} />}</div>
          <p className="cap sec" style={{ textAlign: "center", margin: 0 }}>Tenez le téléphone à une vingtaine de centimètres. Le fond blanc aide le scan.</p>
        </div>
        <label className="field">
          <span>Adresse, si le QR ne passe pas</span>
          <input className="input url-field" readOnly value={session.url} aria-label="Adresse du partage" onFocus={(event) => event.currentTarget.select()} />
        </label>
        <button type="button" className="btn b-outline" onClick={handleCopy}>{copied ? "Adresse copiée" : "Copier l’adresse"}</button>
        {session.lanWarning ? <p className="note n-warning">{session.lanWarning}</p> : null}
        <div className="slabel">Fichiers proposés au navigateur</div>
        {session.files.length === 0 ? <p className="cap muted">Aucun fichier proposé. Le téléphone peut quand même vous en envoyer.</p> : session.files.map((file) => <FileLine key={file.id} name={file.fileName} detail={formatBytes(file.size)} />)}
        <p className="cap sec"><strong>Recevoir :</strong> la page propose ces fichiers. <strong>Envoyer :</strong> le téléphone peut aussi déposer des photos et des vidéos ici.</p>
        <p className="note n-neutral">Même Wi-Fi que le téléphone. Un réseau invité ou isolé (isolation des clients) bloque la page. Sur Windows, l’installateur ajoute une règle de pare-feu pour Pont : sans elle, la découverte et cette page restent silencieuses. L’adresse doit être celle du réseau local (souvent 192.168…), pas une carte virtuelle (WSL, Hyper-V, VPN). Fermez ce panneau pour couper le lien.</p>
        <div className="actions">
          <button type="button" className="btn b-secondary" onClick={() => void pont.pickFiles()}>Choisir d’autres fichiers</button>
          <button type="button" className="btn b-primary" onClick={() => void pont.shareBrowser()}>Mettre à jour</button>
          <button type="button" className="btn b-danger" onClick={() => void pont.stopBrowser()}>Arrêter le partage</button>
        </div>
      </div>
    </div>
  );
}

export function Toast() {
  const { toast } = usePont();
  if (!toast) return null;
  return <div className="toast" role="status">{toast}</div>;
}

export function SideNav() {
  const pont = usePont();
  const items: Array<{ id: Page; label: string; icon: ReactNode }> = [
    { id: "send", label: "Envoyer", icon: <IconSend size={18} /> },
    { id: "receive", label: "Recevoir", icon: <IconInbox size={18} /> },
    { id: "history", label: "Historique", icon: <IconClock size={18} /> },
    { id: "settings", label: "Réglages", icon: <IconSettings size={18} /> },
  ];
  return (
    <aside className="side">
      <div className="brand">
        <span className="blogo"><PontMark width={20} /></span>
        <div>
          <strong>Pont</strong>
          <div className="cap muted">réseau local</div>
        </div>
      </div>
      <nav>
        {items.map((item) => (
          <button key={item.id} type="button" className={pont.page === item.id ? "ni on" : "ni"} onClick={() => pont.setPage(item.id)}>
            {item.icon}{item.label}
          </button>
        ))}
      </nav>
      <div className="me">
        <div className="bs ell">{pont.device?.alias}</div>
        <div className="row between" style={{ width: "100%" }}>
          <span className="cap">Code</span>
          <span className="code">{pont.device?.trustCode}</span>
        </div>
        {wifiChip(pont.device?.ssid)}
        <button type="button" className="btn sm b-outline" style={{ width: "100%" }} onClick={() => pont.setPage("qr")}>Mon QR</button>
      </div>
    </aside>
  );
}

export function BottomNav() {
  const pont = usePont();
  const items: Array<{ id: Page; label: string; icon: ReactNode }> = [
    { id: "send", label: "Envoyer", icon: <IconSend size={18} /> },
    { id: "receive", label: "Recevoir", icon: <IconInbox size={18} /> },
    { id: "history", label: "Historique", icon: <IconClock size={18} /> },
    { id: "settings", label: "Réglages", icon: <IconSettings size={18} /> },
  ];
  const main = items.some((item) => item.id === pont.page);
  if (!main) return null;
  return (
    <nav className="bnav" aria-label="Navigation">
      {items.map((item) => (
        <button key={item.id} type="button" className={pont.page === item.id ? "bn on" : "bn"} onClick={() => pont.setPage(item.id)}>
          <span className="bni">{item.icon}</span>
          {item.label}
        </button>
      ))}
    </nav>
  );
}
