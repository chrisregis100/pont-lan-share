import { useLayoutEffect, useRef, useState, type MouseEvent, type ReactNode } from "react";
import downloads from "../downloads.json";
import sprite from "./sprite.svg?raw";

type Os = "windows" | "macos" | "linux" | "android";
type Presence = "checking" | "ready" | "missing";

interface ExtraFile {
  filename: string;
  label: string;
}

interface DownloadFile {
  os: Os;
  filename: string;
  label: string;
  detail: string;
  sizeLabel?: string;
  installNote?: string;
  also?: ExtraFile[];
}

const FILES = downloads.files as DownloadFile[];

interface Platform {
  os: Os;
  label: string;
  icon: "windows" | "monitor" | "phone";
}

const PLATFORMS: Platform[] = [
  { os: "windows", label: "Windows", icon: "windows" },
  { os: "macos", label: "macOS", icon: "monitor" },
  { os: "linux", label: "Linux", icon: "monitor" },
  { os: "android", label: "Android", icon: "phone" },
];

export function App() {
  const presence = useOsPresence();
  const extras = useExtraPresence();
  const visitor = useVisitorOs();
  const primary = fileFor(visitor);
  const shotRef = useRef<HTMLDivElement>(null);

  useLayoutEffect(() => {
    const wrap = shotRef.current;
    if (!wrap) return;
    const fit = () => {
      const nativeWidth = Number.parseFloat(getComputedStyle(wrap).getPropertyValue("--nw")) || 1200;
      wrap.style.setProperty("--s", String(Math.min(1, wrap.clientWidth / nativeWidth)));
    };
    const observer = new ResizeObserver(fit);
    observer.observe(wrap);
    fit();
    return () => observer.disconnect();
  }, []);

  return (
    <>
      <div className="sprite-host" dangerouslySetInnerHTML={{ __html: sprite }} />
      <header className="wrap nav">
        <a className="nav-logo" href="#" aria-label="Pont, accueil">
          <Wordmark />
        </a>
        <nav className="nav-links" aria-label="Sections">
          <a href="#fonctionnalites">Fonctionnalités</a>
          <a href="#comment">Comment ça marche</a>
        </nav>
        <a className="btn btn-primary btn-sm" href="#telecharger">Télécharger</a>
      </header>

      <main>
        <section className="hero wrap" aria-labelledby="hero-title">
          <div className="hero-head">
            <h1 id="hero-title">Tes fichiers,<br /> d’un appareil à&nbsp;l’autre.</h1>
            <div className="hero-side">
              <p className="hero-lede">Envoie des fichiers entre téléphone, PC et navigateur sur le même réseau local. Sans internet, sans compte, sans câble.</p>
              <div className="hero-cta">
                <DownloadLink file={primary} presence={presence[primary.os]} className="btn btn-primary">
                  <OsMark os={primary.os} />
                  Télécharger pour {primary.label}
                </DownloadLink>
                <a className="btn btn-secondary" href="#comment">Comment ça marche</a>
              </div>
            </div>
          </div>

          <div className="shot-wrap" ref={shotRef}>
            <HeroShot />
          </div>
        </section>

        <section id="fonctionnalites" className="section wrap" aria-labelledby="features-title">
          <div className="section-head">
            <h2 id="features-title">Tout ce qu’il faut, rien&nbsp;de&nbsp;plus.</h2>
            <p>Pont fait une seule chose&nbsp;: passer tes fichiers d’un appareil à l’autre, directement.</p>
          </div>
          <div className="features">
            <article className="feature">
              <div className="feature-icon"><Glyph id="i-zap" /></div>
              <h3>Rapide en local</h3>
              <p>Les fichiers passent directement par ton Wi‑Fi, à la vitesse du réseau, même les plus lourds.</p>
            </article>
            <article className="feature">
              <div className="feature-icon"><Glyph id="i-shield" /></div>
              <h3>Rien ne quitte ton réseau</h3>
              <p>Pas de serveur ni de cloud. Un code à 4&nbsp;caractères confirme que tu envoies au bon appareil.</p>
            </article>
            <article className="feature">
              <div className="feature-icon"><Glyph id="i-qr" /></div>
              <h3>Sans app sur le téléphone</h3>
              <p>Il scanne un QR et envoie ou reçoit depuis son navigateur. Aucune app à télécharger.</p>
            </article>
            <article className="feature">
              <div className="feature-icon"><Glyph id="i-code" /></div>
              <h3>Gratuit et open source</h3>
              <p>Sans compte, sans pub, sans abonnement. Le code est sous licence&nbsp;MIT.</p>
            </article>
          </div>
        </section>

        <section id="comment" className="section wrap" aria-labelledby="steps-title">
          <div className="section-head">
            <h2 id="steps-title">Comment ça marche</h2>
            <p>Trois étapes, aucun réglage.</p>
          </div>
          <ol className="steps">
            <li className="step">
              <div className="step-shot" aria-hidden="true">
                <div className="app snip snip-devices">
                  <div className="row between">
                    <span className="hd">Appareils à proximité</span>
                    <span className="btn sm b-ghost"><Glyph id="i-search" />Rechercher</span>
                  </div>
                  <div className="list">
                    <span className="dcard"><span className="mark t-brand"><Glyph id="i-phone" /></span><span className="grow"><span className="bs ell">Pixel de Régis</span><span className="cap muted">Pixel 8 · même Wi-Fi</span></span><span className="code">7C2E</span></span>
                    <span className="dcard"><span className="mark t-brand"><Glyph id="i-monitor" /></span><span className="grow"><span className="bs ell">MacBook de Chris</span><span className="cap muted">MacBook Air · même Wi-Fi</span></span><span className="code">19BD</span></span>
                  </div>
                </div>
              </div>
              <div className="step-body">
                <span className="step-num">1</span>
                <h3>Ouvre Pont</h3>
                <p>Sur le même Wi‑Fi, tes appareils apparaissent tout seuls. Sans l’app, un téléphone scanne le QR.</p>
              </div>
            </li>
            <li className="step">
              <div className="step-shot" aria-hidden="true">
                <div className="app snip snip-dialog">
                  <div>
                    <div className="hd">PC de Régis veut vous envoyer</div>
                    <span className="cap sec" style={{ marginTop: 2 }}>1 fichier · 1,1 Go</span>
                  </div>
                  <div className="trust">
                    <Glyph id="i-shield" />
                    <div className="grow">
                      <span className="cap sec">Code de l’expéditeur, à comparer avec l’autre appareil</span>
                      <div className="mono" style={{ fontSize: 18, marginTop: 4 }}>A3F1 · 7C2E</div>
                    </div>
                  </div>
                  <div className="actions">
                    <span className="btn sm b-secondary">Refuser</span>
                    <span className="btn sm b-primary">Accepter</span>
                  </div>
                </div>
              </div>
              <div className="step-body">
                <span className="step-num">2</span>
                <h3>Vérifie le code</h3>
                <p>Le code de l’expéditeur s’affiche sur les deux appareils. S’il correspond, c’est le bon.</p>
              </div>
            </li>
            <li className="step">
              <div className="step-shot" aria-hidden="true">
                <div className="app snip snip-done">
                  <div className="tcard">
                    <div className="done-head">
                      <span className="ok"><Glyph id="i-check" /></span>
                      <div className="grow"><span className="bs">Réception terminée</span></div>
                      <span className="cap sec">1 fichier · 1,1 Go</span>
                    </div>
                    <div className="pb"><div style={{ width: "100%" }} /></div>
                    <div className="frow"><span className="mark t-neutral">MP4</span><div className="grow"><span className="bs ell">vacances-2026.mp4</span><span className="cap muted">1,1 Go · reçu</span></div></div>
                    <span className="btn sm b-outline">Ouvrir le dossier</span>
                  </div>
                </div>
              </div>
              <div className="step-body">
                <span className="step-num">3</span>
                <h3>Accepte, c’est arrivé</h3>
                <p>Le fichier arrive directement dans ton dossier de réception. Rien ne passe par internet.</p>
              </div>
            </li>
          </ol>
        </section>

        <section id="telecharger" className="download wrap" aria-labelledby="download-title">
          <div className="dl-panel">
            <div>
              <h2 id="download-title">Télécharge Pont</h2>
              <p className="dl-lede">Gratuit, sans compte et sans pub. Windows, macOS, Linux et Android.</p>
              <div className="dl-cta">
                <DownloadLink file={primary} presence={presence[primary.os]} className="btn btn-primary">
                  <Glyph id="i-download" />
                  Télécharger pour {primary.label}
                </DownloadLink>
                <span className="dl-file">
                  {installerLine(primary)}
                  {primary.also?.map((extra) =>
                    extraIsOn(extra.filename, extras) ? (
                      <a key={extra.filename} href={downloadUrl(extra.filename)} download>
                        {" · "}
                        {extra.label}
                      </a>
                    ) : null,
                  )}
                </span>
              </div>
              {primary.os === "windows" ? (
                <p className="smartscreen">
                  <Glyph id="i-info" />
                  <span>Si Windows SmartScreen s’affiche au premier lancement, clique sur <q>Informations complémentaires</q>, puis <q>Exécuter quand même</q>.</span>
                </p>
              ) : (
                <p className="smartscreen">
                  <Glyph id="i-info" />
                  <span>{primary.installNote}</span>
                </p>
              )}
            </div>
            <ul className="platforms" aria-label="Plateformes">
              {PLATFORMS.map((platform) => (
                <PlatformRow key={platform.label} platform={platform} presence={presence} extras={extras} />
              ))}
            </ul>
          </div>
        </section>
      </main>

      <footer className="footer">
        <div className="wrap">
          <a className="footer-logo" href="#" aria-label="Pont, haut de page">
            <Wordmark />
          </a>
          <div className="footer-links">
            <span>Licence MIT</span>
            <span>Conçu par <a href="https://regiskiki.me" rel="author">Régis KIKI<Glyph id="i-external" /></a></span>
          </div>
        </div>
      </footer>
    </>
  );
}

function HeroShot() {
  return (
    <div className="shot" role="img" aria-label="L’application Pont sur un PC Windows envoie une vidéo à un téléphone Pixel, pendant qu’un iPhone sans l’application ouvre la page de partage dans son navigateur.">
      <div className="win app" aria-hidden="true">
        <div className="win-bar">
          <svg className="ico" viewBox="0 0 16 16"><use href="#favicon" /></svg>Pont
          <div className="win-ctl">
            <span><svg viewBox="0 0 10 10"><path d="M0 5.5h10" /></svg></span>
            <span><svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9" rx="1" /></svg></span>
            <span><svg viewBox="0 0 10 10"><path d="M.5.5l9 9M9.5.5l-9 9" /></svg></span>
          </div>
        </div>
        <div className="desk">
          <aside className="side">
            <div className="brand">
              <span className="blogo"><svg viewBox="0 -1 24 17"><use href="#symbol-reverse" /></svg></span>
              <div><strong>Pont</strong><span className="cap muted">réseau local</span></div>
            </div>
            <nav>
              <span className="ni on"><Glyph id="i-send" />Envoyer</span>
              <span className="ni"><Glyph id="i-inbox" />Recevoir</span>
              <span className="ni"><Glyph id="i-clock" />Historique</span>
              <span className="ni"><Glyph id="i-settings" />Réglages</span>
            </nav>
            <div className="me">
              <span className="bs ell">PC de Régis</span>
              <div className="row between"><span className="cap">Code</span><span className="code">A3F1</span></div>
              <span className="chip"><Glyph id="i-wifi" />Wi-Fi · Maison</span>
              <span className="btn sm b-outline">Mon QR</span>
            </div>
          </aside>
          <div className="dmain">
            <header className="row between">
              <div>
                <div className="ti">Envoyer</div>
                <span className="cap sec">Choisissez des fichiers, puis un appareil proche</span>
              </div>
              <div className="row" style={{ gap: 8 }}>
                <span className="btn sm b-outline">Ajouter par IP</span>
                <span className="btn sm b-outline"><Glyph id="i-qr" />Scanner un QR</span>
              </div>
            </header>
            <div className="dcols">
              <div className="drop">
                <div className="drop-ill"><Glyph id="i-upload" /></div>
                <div className="hd">Glissez vos fichiers ici</div>
                <span className="cap sec">ou choisissez-les sur cet ordinateur</span>
                <div className="row" style={{ gap: 8, marginTop: 8 }}>
                  <span className="btn sm b-primary">Choisir des fichiers</span>
                  <span className="btn sm b-secondary">Choisir un dossier</span>
                  <span className="btn sm b-secondary">Envoyer du texte</span>
                </div>
                <div className="selection">
                  <div className="row between"><span className="slabel">Sélection en cours</span><span className="cap">2 fichiers · 9,2 Mo</span></div>
                  <div className="chips">
                    <span className="fchip"><span className="mark t-neutral">JPG</span>photo-groupe.jpg<span className="muted">6,8 Mo</span><span className="fx"><Glyph id="i-x" /></span></span>
                    <span className="fchip"><span className="mark t-neutral">PDF</span>plan.pdf<span className="muted">2,4 Mo</span><span className="fx"><Glyph id="i-x" /></span></span>
                  </div>
                  <p className="cap sec">Cliquez sur un appareil à droite pour lui envoyer la sélection.</p>
                  <span className="btn sm b-ghost">Vider</span>
                </div>
              </div>
              <div className="dside">
                <div className="row between">
                  <span className="hd">Appareils à proximité</span>
                  <span className="btn sm b-ghost"><Glyph id="i-search" />Rechercher</span>
                </div>
                <div className="tiles">
                  <span className="dtile"><span className="mark t-brand"><Glyph id="i-phone" /></span><span className="bs ell" style={{ maxWidth: "100%" }}>Pixel de Régis</span><span className="cap muted">Pixel 8</span><span className="code">7C2E</span></span>
                  <span className="dtile"><span className="mark t-brand"><Glyph id="i-monitor" /></span><span className="bs ell" style={{ maxWidth: "100%" }}>MacBook de Chris</span><span className="cap muted">MacBook Air</span><span className="code">19BD</span></span>
                </div>
                <span className="dcard">
                  <span className="mark t-neutral"><Glyph id="i-globe" /></span>
                  <span className="grow"><span className="bs">Partager via navigateur</span><span className="cap muted">Sans installation</span></span>
                </span>
                <span className="btn b-ghost">Pas de Wi-Fi commun&#8239;? Créer une connexion directe</span>
              </div>
            </div>
          </div>
        </div>
        <aside className="panel">
          <div className="row between"><div className="hd">Transferts en cours</div><span className="ib"><Glyph id="i-x" /></span></div>
          <div className="tcard">
            <div className="row between"><span className="bs">Envoi vers Pixel de Régis</span><span className="cap">64&nbsp;%</span></div>
            <span className="cap sec">38 Mo/s · ≈ 11 s restantes</span>
            <div className="pb"><div style={{ width: "64%" }} /></div>
            <div className="frow"><span className="mark t-neutral">MP4</span><div className="grow"><span className="bs ell">vacances-2026.mp4</span><span className="cap muted">724 Mo sur 1,1 Go</span></div></div>
            <span className="btn sm b-secondary">Annuler le transfert</span>
          </div>
        </aside>
      </div>

      <div className="phone app" aria-hidden="true">
        <div className="screen">
          <div className="island" />
          <div className="status">
            <span>9:41</span>
            <span className="status-icons">
              <svg viewBox="0 0 18 12" width="18"><rect x="0" y="8" width="3" height="4" rx="1" /><rect x="5" y="5.5" width="3" height="6.5" rx="1" /><rect x="10" y="3" width="3" height="9" rx="1" /><rect x="15" y="0" width="3" height="12" rx="1" /></svg>
              <svg viewBox="0 0 16 12" width="16"><path d="M8 2.6c2.3 0 4.4.9 6 2.4l1.3-1.4A10.4 10.4 0 0 0 8 .6 10.4 10.4 0 0 0 .7 3.6L2 5c1.6-1.5 3.7-2.4 6-2.4zm0 3.9c1.3 0 2.5.5 3.4 1.3l1.3-1.4A7 7 0 0 0 8 4.5a7 7 0 0 0-4.7 1.9l1.3 1.4A5 5 0 0 1 8 6.5zm0 3.4 1.9-2a2.8 2.8 0 0 0-3.8 0z" /></svg>
              <svg viewBox="0 0 27 12" width="27"><rect x=".5" y=".5" width="23" height="11" rx="3.5" fill="none" stroke="#0B0B0C" opacity=".4" /><rect x="2" y="2" width="17" height="8" rx="2" /><path d="M25 4v4a2 2 0 0 0 0-4z" opacity=".4" /></svg>
            </span>
          </div>
          <div className="urlbar"><Glyph id="i-info" />192.168.1.24</div>
          <div className="web">
            <div className="card">
              <div className="head">
                <span className="wlogo"><svg viewBox="0 -1 24 17"><use href="#symbol-reverse" /></svg></span>
                <div className="grow">
                  <h4>Pont · PC de Régis</h4>
                  <div className="sub">Code <span className="mono" style={{ fontWeight: 500 }}>A3F1</span> · réseau local</div>
                </div>
              </div>
              <span className="badge-w">Sans installation</span>
            </div>
            <p className="host">Ouvert sur 192.168.1.24:53318</p>
            <div className="seg"><span className="on">Recevoir</span><span>Envoyer</span></div>
            <div className="card">
              <h5>PC de Régis vous propose</h5>
              <div className="meta">2 fichiers · 9,2 Mo</div>
              <div className="file"><span className="mark">JPG</span><div className="grow"><div className="name">photo-groupe.jpg</div><div className="meta">6,8 Mo</div></div><span className="dl">Télécharger</span></div>
              <div className="file"><span className="mark">PDF</span><div className="grow"><div className="name">plan.pdf</div><div className="meta">2,4 Mo</div></div><span className="dl">Télécharger</span></div>
              <div className="primary">Tout télécharger</div>
            </div>
            <p className="note">Cette page est servie par PC de Régis sur votre réseau local. Aucun compte, aucune installation.</p>
          </div>
          <div className="home-bar" />
        </div>
      </div>
    </div>
  );
}

function Wordmark() {
  return (
    <svg viewBox="0 -1 73.91 21.79" role="img" aria-label="Pont">
      <use href="#logo" />
    </svg>
  );
}

function Glyph({ id, className = "i", viewBox = "0 0 24 24" }: { id: string; className?: string; viewBox?: string }) {
  return (
    <svg className={className} viewBox={viewBox} aria-hidden="true">
      <use href={`#${id}`} />
    </svg>
  );
}

function DownloadLink({
  file,
  presence,
  className,
  children,
}: {
  file: DownloadFile;
  presence: Presence | undefined;
  className: string;
  children: ReactNode;
}) {
  const missing = presence === "missing" || file.filename.length === 0;
  const href = missing ? undefined : downloadUrl(file.filename);
  const handleClick = (event: MouseEvent<HTMLAnchorElement>) => {
    if (!href) event.preventDefault();
  };

  return (
    <a
      className={className}
      href={href}
      download={href ? "" : undefined}
      aria-disabled={missing ? true : undefined}
      tabIndex={missing ? -1 : undefined}
      onClick={handleClick}
    >
      {children}
    </a>
  );
}

function OsMark({ os }: { os: Os }) {
  if (os === "windows") return <Glyph id="windows" className="win-glyph" viewBox="0 0 16 16" />;
  if (os === "android") return <Glyph id="i-phone" />;
  return <Glyph id="i-download" />;
}

function PlatformRow({
  platform,
  presence,
  extras,
}: {
  platform: Platform;
  presence: Partial<Record<Os, Presence>>;
  extras: Record<string, Presence>;
}) {
  const file = fileFor(platform.os);
  const on = platformIsOn(platform.os, presence);
  const href = on && file.filename ? downloadUrl(file.filename) : null;
  const className = on ? "platform platform--on" : "platform platform--soon";
  const name = (
    <>
      {platform.icon === "windows" ? <Glyph id="windows" className="win-glyph" viewBox="0 0 16 16" /> : null}
      {platform.icon === "monitor" ? <Glyph id="i-monitor" /> : null}
      {platform.icon === "phone" ? <Glyph id="i-phone" /> : null}
      {platform.label}
    </>
  );
  return (
    <li className={className}>
      {href ? (
        <a href={href} download>
          {name}
        </a>
      ) : (
        <span className="platform-name">{name}</span>
      )}
      {on
        ? file.also?.map((extra) =>
            extraIsOn(extra.filename, extras) ? (
              <a key={extra.filename} className="platform-alt" href={downloadUrl(extra.filename)} download>
                {extra.label}
              </a>
            ) : null,
          )
        : null}
      <span className={on ? "badge badge--on" : "badge"}>{on ? "Disponible" : "Bientôt"}</span>
    </li>
  );
}

function platformIsOn(os: Os, presence: Partial<Record<Os, Presence>>): boolean {
  if (!fileFor(os).filename) return false;
  return presence[os] !== "missing";
}

function installerLine(file: DownloadFile): string {
  if (!file.sizeLabel) return file.filename;
  return `${file.filename} · ${file.sizeLabel.replace(/ /g, "\u00A0")}`;
}

function useVisitorOs(): Os {
  const [os] = useState<Os>(() => detectOs());
  return os;
}

function detectOs(): Os {
  if (typeof navigator === "undefined") return "windows";
  const ua = navigator.userAgent || "";
  const platform = navigator.platform || "";
  if (/Android/i.test(ua)) return "android";
  if (/iPhone|iPad|iPod/i.test(ua)) return "windows";
  // iPadOS en mode bureau se présente comme un Mac, avec un écran tactile.
  if (navigator.maxTouchPoints > 1 && (/Mac/i.test(platform) || /Mac OS X/i.test(ua))) return "windows";
  if (/Mac/i.test(platform) || /Mac OS X/i.test(ua)) return "macos";
  if (/Linux/i.test(platform) || /Linux/i.test(ua)) return "linux";
  if (/Win/i.test(platform)) return "windows";
  return "windows";
}

function fileFor(os: Os): DownloadFile {
  const found = FILES.find((file) => file.os === os);
  if (found) return found;
  return { os, filename: "", label: os, detail: "" };
}

function downloadUrl(filename: string): string {
  return `/downloads/${filename.split("/").map((part) => encodeURIComponent(part)).join("/")}`;
}

function useOsPresence(): Partial<Record<Os, Presence>> {
  const [presence, setPresence] = useState<Partial<Record<Os, Presence>>>({});
  useLayoutEffect(() => {
    let cancelled = false;
    void (async () => {
      const next: Partial<Record<Os, Presence>> = {};
      for (const file of FILES) next[file.os] = file.filename ? "checking" : "missing";
      if (!cancelled) setPresence({ ...next });
      await Promise.all(
        FILES.map(async (file) => {
          next[file.os] = await installerIsPresent(file.filename);
        }),
      );
      if (!cancelled) setPresence({ ...next });
    })();
    return () => {
      cancelled = true;
    };
  }, []);
  return presence;
}

function useExtraPresence(): Record<string, Presence> {
  const [presence, setPresence] = useState<Record<string, Presence>>({});
  useLayoutEffect(() => {
    let cancelled = false;
    const names = FILES.flatMap((file) => file.also?.map((extra) => extra.filename) ?? []);
    void (async () => {
      const next: Record<string, Presence> = {};
      for (const name of names) next[name] = "checking";
      if (!cancelled) setPresence({ ...next });
      await Promise.all(
        names.map(async (name) => {
          next[name] = await installerIsPresent(name);
        }),
      );
      if (!cancelled) setPresence({ ...next });
    })();
    return () => {
      cancelled = true;
    };
  }, []);
  return presence;
}

function extraIsOn(filename: string, extras: Record<string, Presence>): boolean {
  return extras[filename] !== "missing";
}

function responseIsInstaller(response: Response): boolean {
  if (!response.ok) return false;
  const type = (response.headers.get("content-type") || "").toLowerCase();
  if (type.includes("text/html") || type.startsWith("text/") || type.includes("json")) return false;
  if (response.status === 206) return true;
  const lengthHeader = response.headers.get("content-length");
  if (lengthHeader && Number(lengthHeader) < 50_000) return false;
  return true;
}

async function installerIsPresent(filename: string): Promise<Presence> {
  if (!filename) return "missing";
  const url = downloadUrl(filename);
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), 4000);
  try {
    const head = await fetch(url, { method: "HEAD", cache: "no-store", signal: controller.signal });
    if (responseIsInstaller(head)) return "ready";
    if (head.status !== 405 && head.status !== 501) return "missing";
    const ranged = await fetch(url, {
      method: "GET",
      headers: { Range: "bytes=0-0" },
      cache: "no-store",
      signal: controller.signal,
    });
    return responseIsInstaller(ranged) ? "ready" : "missing";
  } catch {
    return "missing";
  } finally {
    clearTimeout(timer);
  }
}
