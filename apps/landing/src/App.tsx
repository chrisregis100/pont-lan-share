import { useEffect, useLayoutEffect, useRef, useState, type KeyboardEvent, type MouseEvent, type ReactNode } from "react";
import downloads from "../downloads.json";
import { FAQ } from "./faq";
import { CONTRIBUTING_URL, ISSUES_URL, LICENSE_URL, REPO_API, REPO_URL, formatStarCount, readStarCount } from "./links";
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
  const starCount = useStarCount();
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
          <a href="#securite">Sécurité</a>
          <a href="#open-source">Open source</a>
          <a href="#faq">FAQ</a>
        </nav>
        <div className="nav-actions">
          <GithubStarLink count={starCount} variant="nav" />
          <a className="btn btn-primary btn-sm" href="#telecharger">Télécharger</a>
        </div>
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

        <section id="pas-pont" className="section wrap" aria-labelledby="not-title">
          <div className="section-head">
            <h2 id="not-title">Ce que Pont n’est pas</h2>
            <p>Court, pour que ce soit clair.</p>
          </div>
          <FactList items={NOT_PONT} />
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

        <section id="securite" className="section wrap" aria-labelledby="security-title">
          <div className="section-head">
            <h2 id="security-title">Sécurité et confidentialité</h2>
            <p>Tes fichiers restent sur ton réseau. Voici ce que le code fait vraiment.</p>
          </div>
          <FactList items={SECURITY} />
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
              <p className="dl-policies">
                <a href="/code-signing-policy">Code signing policy</a>
                <a href="/privacy">Privacy</a>
              </p>
            </div>
            <ul className="platforms" aria-label="Plateformes">
              {PLATFORMS.map((platform) => (
                <PlatformRow key={platform.label} platform={platform} presence={presence} extras={extras} />
              ))}
            </ul>
          </div>
        </section>

        <OpenSource starCount={starCount} />
        <Faq />
      </main>

      <footer className="footer">
        <div className="wrap">
          <a className="footer-logo" href="#" aria-label="Pont, haut de page">
            <Wordmark />
          </a>
          <div className="footer-links">
            <a href="/code-signing-policy">Code signing policy</a>
            <a href="/privacy">Privacy</a>
            <a href={LICENSE_URL} target="_blank" rel="noopener noreferrer">Licence MIT</a>
            <a href={CONTRIBUTING_URL} target="_blank" rel="noopener noreferrer">Contribuer</a>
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

const NOT_PONT = [
  { title: "Pas un cloud.", text: "Tes fichiers ne sont pas envoyés sur un serveur." },
  { title: "Pas de compte.", text: "Rien à créer, rien à retenir." },
  { title: "Pas de pub.", text: "L’écran sert à envoyer et à recevoir." },
  { title: "Pas de tracking.", text: "Aucun analytics, aucune télémétrie." },
  { title: "Pas d’abonnement.", text: "Gratuit, licence MIT." },
  { title: "Pas besoin d’internet.", text: "Le même Wi‑Fi suffit." },
] as const;

const SECURITY = [
  {
    title: "Rien n’est collecté.",
    text: "Aucune télémétrie, aucun analytics, aucun compte. L’historique et les réglages restent sur l’appareil.",
  },
  {
    title: "D’appareil à appareil.",
    text: "Pas de serveur Pont. Le fichier va directement de celui qui envoie à celui qui reçoit, sur le réseau local.",
  },
  {
    title: "HTTPS, certificat auto-signé.",
    text: "Entre deux applications, le transfert est chiffré en HTTPS. Chaque appareil crée son certificat au premier lancement, et Pont épingle son empreinte. Le receveur vérifie aussi la taille et l’empreinte SHA\u2011256 du fichier.",
  },
  {
    title: "Un code à 4\u00A0caractères.",
    text: "Ce sont les 4\u00A0premiers caractères de l’empreinte du certificat. Il s’affiche des deux côtés\u202F: s’il est le même, c’est le bon appareil.",
  },
  {
    title: "Page navigateur en HTTP.",
    text: "Un navigateur refuserait le certificat auto-signé. La page est donc en HTTP, uniquement sur ton réseau local, avec un jeton de 8\u00A0caractères dans l’adresse.",
  },
  {
    title: "Code public.",
    text: "Licence MIT, dépôt sur GitHub. Tu peux lire ce que Pont fait.",
  },
] as const;

function FactList({ items }: { items: readonly { title: string; text: string }[] }) {
  return (
    <ul className="fact-list">
      {items.map((item) => (
        <li key={item.title}>
          <h3>{item.title}</h3>
          <p>{item.text}</p>
        </li>
      ))}
    </ul>
  );
}

function OpenSource({ starCount }: { starCount: number | null }) {
  return (
    <section id="open-source" className="section wrap" aria-labelledby="oss-title">
      <div className="section-head">
        <h2 id="oss-title">Open source</h2>
          <p>Licence MIT. Le code est public{"\u202F"}: tu peux le lire, le modifier, et dire ce qui manque.</p>
      </div>
      <div className="oss">
        <p className="oss-repo">
          <a href={REPO_URL} target="_blank" rel="noopener noreferrer">
            github.com/chrisregis100/<br className="br-sm" /><span className="repo-slug">pont-lan-share<Glyph id="i-external" /></span>
          </a>
        </p>
        <div className="oss-actions">
          <GithubStarLink count={starCount} variant="primary" />
          <a className="btn btn-secondary" href={CONTRIBUTING_URL} target="_blank" rel="noopener noreferrer">
            Contribuer
          </a>
          <a className="btn btn-secondary" href={ISSUES_URL} target="_blank" rel="noopener noreferrer">
            Signaler un bug /<br className="br-sm" />proposer une idée
          </a>
        </div>
        <p className="oss-note">Une idée, un doute ou un bug{"\u202F"}: ouvre une issue. C’est le bon endroit pour un retour.</p>
      </div>
    </section>
  );
}

function Faq() {
  const [openIds, setOpenIds] = useState<ReadonlySet<string>>(() => new Set());

  const handleToggle = (id: string) => {
    setOpenIds((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const handleKeyDown = (event: KeyboardEvent<HTMLButtonElement>) => {
    const key = event.key;
    if (key !== "ArrowDown" && key !== "ArrowUp" && key !== "Home" && key !== "End") return;
    const root = event.currentTarget.closest(".faq");
    if (!root) return;
    const buttons = [...root.querySelectorAll<HTMLButtonElement>("button")];
    const index = buttons.indexOf(event.currentTarget);
    if (index < 0) return;
    event.preventDefault();
    let next = index;
    if (key === "ArrowDown") next = (index + 1) % buttons.length;
    if (key === "ArrowUp") next = (index - 1 + buttons.length) % buttons.length;
    if (key === "Home") next = 0;
    if (key === "End") next = buttons.length - 1;
    buttons[next]?.focus();
  };

  return (
    <section id="faq" className="section wrap" aria-labelledby="faq-title">
      <div className="section-head">
        <h2 id="faq-title">Questions fréquentes</h2>
        <p>Les réponses courtes. Le détail est dans le code.</p>
      </div>
      <div className="faq">
        {FAQ.map((entry) => {
          const isOpen = openIds.has(entry.id);
          const panelId = `faq-panel-${entry.id}`;
          const buttonId = `faq-button-${entry.id}`;
          return (
            <div className="faq-item" key={entry.id}>
              <h3 className="faq-q">
                <button
                  id={buttonId}
                  type="button"
                  aria-expanded={isOpen}
                  aria-controls={panelId}
                  onClick={() => handleToggle(entry.id)}
                  onKeyDown={handleKeyDown}
                >
                  {entry.question}
                  <Glyph id="i-arrow-down" className="i faq-chevron" />
                </button>
              </h3>
              <div className="faq-panel" id={panelId} role="region" aria-labelledby={buttonId} hidden={!isOpen}>
                <p>{entry.answer}</p>
              </div>
            </div>
          );
        })}
      </div>
    </section>
  );
}

function GithubStarLink({ count, variant }: { count: number | null; variant: "nav" | "primary" }) {
  const label = starLabel(count);
  if (variant === "nav") {
    return (
      <a className="nav-star" href={REPO_URL} target="_blank" rel="noopener noreferrer" aria-label={label}>
        <GithubMark />
        <span className="nav-star-label">GitHub</span>
        {count !== null ? <span className="nav-star-count">{formatStarCount(count)}</span> : null}
      </a>
    );
  }
  return (
    <a className="btn btn-primary" href={REPO_URL} target="_blank" rel="noopener noreferrer">
      <GithubMark />
      Mettre une étoile sur GitHub
      {count !== null ? <span className="star-count">{formatStarCount(count)}</span> : null}
    </a>
  );
}

function starLabel(count: number | null): string {
  if (count === null) return "Mettre une étoile sur GitHub";
  const noun = count === 1 ? "étoile" : "étoiles";
  return `Mettre une étoile sur GitHub, ${formatStarCount(count)} ${noun}`;
}

function GithubMark() {
  return (
    <svg className="github-mark" viewBox="0 0 24 24" aria-hidden="true">
      <path
        fill="currentColor"
        d="M12 .297c-6.63 0-12 5.373-12 12 0 5.303 3.438 9.8 8.205 11.385.6.113.82-.258.82-.577 0-.285-.01-1.04-.015-2.04-3.338.724-4.042-1.61-4.042-1.61C4.422 18.07 3.633 17.7 3.633 17.7c-1.087-.744.084-.729.084-.729 1.205.084 1.838 1.236 1.838 1.236 1.07 1.835 2.809 1.305 3.495.998.108-.776.417-1.305.76-1.605-2.665-.3-5.466-1.332-5.466-5.93 0-1.31.465-2.38 1.235-3.22-.135-.303-.54-1.523.105-3.176 0 0 1.005-.322 3.3 1.23.96-.267 1.98-.399 3-.405 1.02.006 2.04.138 3 .405 2.28-1.552 3.285-1.23 3.285-1.23.645 1.653.24 2.873.12 3.176.765.84 1.23 1.91 1.23 3.22 0 4.61-2.805 5.625-5.475 5.92.42.36.81 1.096.81 2.22 0 1.606-.015 2.896-.015 3.286 0 .315.21.69.825.57C20.565 22.092 24 17.592 24 12.297c0-6.627-5.373-12-12-12"
      />
    </svg>
  );
}

function useStarCount(): number | null {
  const [count, setCount] = useState<number | null>(null);
  useEffect(() => {
    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), 4000);
    let cancelled = false;
    void (async () => {
      try {
        const response = await fetch(REPO_API, {
          headers: { Accept: "application/vnd.github+json" },
          signal: controller.signal,
        });
        if (!response.ok) return;
        const countFromApi = readStarCount(await response.json());
        if (!cancelled && countFromApi !== null) setCount(countFromApi);
      } catch {
        // Réseau, quota ou dépôt injoignable : le lien reste, sans chiffre.
      } finally {
        clearTimeout(timer);
      }
    })();
    return () => {
      cancelled = true;
      controller.abort();
      clearTimeout(timer);
    };
  }, []);
  return count;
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
