import { useEffect, useState } from "react";
import downloads from "../downloads.json";

type Os = "windows" | "macos-arm64" | "macos-x64" | "linux";
type Visitor = Os | "other";
type Presence = "checking" | "ready" | "missing";

interface DownloadFile {
  os: Os;
  filename: string;
  label: string;
  detail: string;
}

const FILES = downloads.files as DownloadFile[];
const VERSION = downloads.version;

const STEPS = [
  {
    title: "Installez Pont sur le PC",
    body: "Téléchargez l’installateur Windows. SmartScreen prévient que l’application n’est pas signée : Informations complémentaires, puis Exécuter quand même. Acceptez la demande d’administrateur : elle ouvre le pare-feu.",
  },
  {
    title: "Même Wi-Fi",
    body: "Le téléphone et le PC doivent être sur le même réseau. Un Wi-Fi invité, ou un réseau qui isole les appareils, bloque l’échange.",
  },
  {
    title: "Ouvrez Partager via navigateur",
    body: "Dans Pont, sur l’écran Envoyer, choisissez Partager via navigateur. Un grand QR et une adresse s’affichent.",
  },
  {
    title: "Scannez le QR",
    body: "L’appareil photo du téléphone suffit. Aucune application à installer. La page s’ouvre dans le navigateur.",
  },
  {
    title: "Envoyez une photo dans les deux sens",
    body: "Depuis le téléphone : Envoyer, puis Photos et vidéos. Depuis le PC : les fichiers proposés se téléchargent sur le téléphone.",
  },
];

const FAQ = [
  {
    q: "Faut-il Internet ?",
    a: "Non. Pont ne parle qu’au réseau local. Pas de compte, pas de serveur extérieur.",
  },
  {
    q: "Le téléphone doit-il avoir l’application ?",
    a: "Non pour un essai. Partager via navigateur ouvre une page sur le téléphone : envoi depuis la pellicule et téléchargement.",
  },
  {
    q: "Pourquoi la page ne s’ouvre pas ?",
    a: "Le plus souvent, les deux appareils ne sont pas sur le même Wi-Fi, le réseau invité isole les clients, ou le pare-feu Windows bloque Pont. L’adresse du QR doit être celle du réseau local (souvent 192.168…), pas une carte virtuelle comme WSL, Hyper-V ou un VPN.",
  },
  {
    q: "Windows affiche un avertissement",
    a: "L’installateur n’est pas signé. Cliquez Informations complémentaires, puis Exécuter quand même. Ce n’est pas un défaut du fichier.",
  },
  {
    q: "macOS et Linux ?",
    a: "Les images sont prévues. Tant que le fichier n’est pas déposé sur cette page, le bouton indique Bientôt.",
  },
];

export function App() {
  const visitor = useVisitorOs();
  const presence = usePresence();
  const primary: Os = visitor === "other" ? "windows" : visitor;
  const secondary = FILES.filter((file) => file.os !== primary);

  return (
    <div className="min-h-screen">
      <header className="mx-auto flex max-w-5xl items-center justify-between px-5 py-5">
        <a href="#telecharger" className="flex items-center gap-3 text-ink no-underline">
          <Logo />
          <span className="text-lg font-bold tracking-tight">Pont</span>
        </a>
        <span className="font-mono text-xs font-semibold tracking-widest text-sec">A3F1</span>
      </header>

      <main>
        <section id="telecharger" className="mx-auto max-w-5xl px-5 pb-16 pt-6 md:pt-12">
          <div className="grid items-center gap-10 md:grid-cols-[1.3fr_0.7fr]">
            <div>
              <p className="mb-4 inline-flex items-center gap-2 rounded-full bg-teal-soft px-3 py-1 text-sm font-semibold text-teal">
                <span className="size-2 rounded-full bg-teal" aria-hidden="true" />
                Réseau local · sans compte
              </p>
              <h1 className="m-0 max-w-xl text-4xl font-bold leading-tight tracking-tight text-ink md:text-5xl">
                Envoyez des fichiers entre vos appareils, sur le même Wi-Fi.
              </h1>
              <p className="mt-4 max-w-lg text-lg leading-relaxed text-sec">
                Sans Internet. Sans compte. Pont relie le PC et le téléphone directement, chez vous.
              </p>
              <div className="mt-8 flex flex-col items-stretch gap-3 sm:items-start">
                <DownloadButton file={fileFor(primary)} presence={presence[primary] ?? "checking"} prominent />
                <div className="flex flex-col flex-wrap gap-2 sm:flex-row">
                  {secondary.map((file) => (
                    <DownloadButton key={file.os} file={file} presence={presence[file.os] ?? "checking"} prominent={false} />
                  ))}
                </div>
                <p className="m-0 text-sm text-sec">Version {VERSION} · licence MIT · installateur non signé</p>
              </div>
            </div>
            <TrustCard />
          </div>
        </section>

        <section id="fonctionnement" className="border-y border-line bg-white">
          <div className="mx-auto grid max-w-5xl gap-4 px-5 py-14 md:grid-cols-3">
            <StepCard index="1" title="Même Wi-Fi" body="Les appareils se voient tout seuls. Rien ne sort de la maison." />
            <StepCard index="2" title="Un code à comparer" body="Quatre caractères, par exemple A3F1, relient l’expéditeur à son certificat." />
            <StepCard index="3" title="Vous acceptez" body="Les fichiers passent en flux. Le téléphone peut aussi utiliser seulement le navigateur." />
          </div>
        </section>

        <section id="telephone" className="mx-auto max-w-5xl px-5 py-14">
          <h2 className="m-0 text-3xl font-bold tracking-tight">Tester avec ton téléphone</h2>
          <p className="mt-2 max-w-2xl text-sec">Pas d’application sur le téléphone. Le PC sert la page, le QR l’ouvre.</p>
          <ol className="mt-8 grid list-none gap-4 p-0">
            {STEPS.map((step, index) => (
              <li key={step.title} className="flex gap-4 rounded-2xl border border-line bg-white p-4">
                <span className="grid size-9 shrink-0 place-items-center rounded-full bg-brand text-sm font-bold text-white">{index + 1}</span>
                <span>
                  <span className="block font-semibold">{step.title}</span>
                  <span className="mt-1 block text-sm leading-relaxed text-sec">{step.body}</span>
                </span>
              </li>
            ))}
          </ol>
        </section>

        <section id="smartscreen" className="mx-auto max-w-5xl px-5 pb-14">
          <div className="rounded-3xl border border-amber-200 bg-warn-soft p-6 text-warn md:p-8">
            <h2 className="m-0 text-2xl font-bold text-ink">Windows SmartScreen</h2>
            <p className="mt-3 max-w-2xl leading-relaxed">
              Pont n’est pas signé pour l’instant. Windows affiche « Windows a protégé votre ordinateur ». Cliquez <strong>Informations complémentaires</strong>, puis <strong>Exécuter quand même</strong>.
            </p>
            <p className="mt-3 max-w-2xl leading-relaxed">
              L’installateur demande ensuite les droits administrateur. C’est lui qui ajoute la règle de pare-feu : découverte UDP, serveur sur le port 53317, et la page ouverte par le téléphone.
            </p>
          </div>
        </section>

        <section id="faq" className="mx-auto max-w-5xl px-5 pb-16">
          <h2 className="m-0 text-3xl font-bold tracking-tight">Questions</h2>
          <div className="mt-6 grid gap-3">
            {FAQ.map((item) => (
              <details key={item.q} className="rounded-2xl border border-line bg-white px-4 py-3">
                <summary className="cursor-pointer font-semibold">{item.q}</summary>
                <p className="mb-1 mt-2 text-sm leading-relaxed text-sec">{item.a}</p>
              </details>
            ))}
          </div>
        </section>
      </main>

      <footer className="border-t border-line">
        <div className="mx-auto flex max-w-5xl flex-col gap-2 px-5 py-8 text-sm text-sec md:flex-row md:items-center md:justify-between">
          <p className="m-0">Pont {VERSION} · licence MIT</p>
          <p className="m-0">Fait par Régis KIKI · construit avec des outils d’IA, dont Cursor</p>
        </div>
      </footer>
    </div>
  );
}

function DownloadButton({ file, presence, prominent }: { file: DownloadFile; presence: Presence; prominent: boolean }) {
  const ready = presence === "ready" && file.filename.length > 0;
  const soon = !ready && file.os !== "windows";
  const label = soon ? `${file.label} — bientôt` : `Télécharger pour ${file.label}`;
  const detail = ready
    ? file.filename
    : presence === "checking"
      ? "Vérification du fichier…"
      : soon
        ? "Fichier pas encore publié"
        : "Pas encore en ligne";
  const className = prominent
    ? "inline-flex min-h-14 w-full flex-col items-start justify-center rounded-2xl bg-brand px-5 py-3 text-left text-white no-underline shadow-[0_10px_24px_rgba(79,70,229,0.28)] sm:w-auto"
    : "inline-flex min-h-12 w-full flex-col items-start justify-center rounded-xl border border-line bg-white px-4 py-2 text-left text-ink no-underline sm:w-auto";
  const disabledClass = ready ? "" : " cursor-default opacity-80";

  if (!ready) {
    return (
      <button type="button" className={className + disabledClass} disabled aria-disabled="true">
        <span className="text-base font-bold">{label}</span>
        <span className={prominent ? "font-mono text-xs text-white/80" : "font-mono text-xs text-sec"}>{detail}</span>
      </button>
    );
  }

  return (
    <a className={className} href={downloadUrl(file.filename)} download>
      <span className="text-base font-bold">{label}</span>
      <span className={prominent ? "font-mono text-xs text-white/80" : "font-mono text-xs text-sec"}>{file.filename}</span>
    </a>
  );
}

function TrustCard() {
  return (
    <aside className="rounded-3xl border border-line bg-white p-6 shadow-[0_20px_50px_rgba(15,23,42,0.06)]" aria-label="Code de confiance">
      <p className="m-0 text-xs font-bold tracking-[0.14em] text-sec uppercase">Code de confiance</p>
      <p className="mt-3 font-mono text-4xl font-semibold tracking-[0.12em] text-ink">A3F1</p>
      <p className="mt-3 text-sm leading-relaxed text-sec">
        Les quatre premiers caractères du certificat. On les compare avant d’accepter un envoi.
      </p>
      <div className="mt-5 flex flex-wrap gap-2">
        {["7C2E", "B91D", "04AA"].map((code) => (
          <span key={code} className="rounded-lg bg-brand-soft px-2 py-1 font-mono text-xs font-semibold tracking-widest text-brand">
            {code}
          </span>
        ))}
        <span className="rounded-lg bg-teal-soft px-2 py-1 font-mono text-xs font-semibold tracking-widest text-teal">local</span>
      </div>
    </aside>
  );
}

function StepCard({ index, title, body }: { index: string; title: string; body: string }) {
  return (
    <article className="rounded-2xl bg-canvas p-5">
      <p className="m-0 font-mono text-sm font-semibold text-teal">{index}</p>
      <h2 className="mt-2 mb-0 text-xl font-bold">{title}</h2>
      <p className="mt-2 mb-0 text-sm leading-relaxed text-sec">{body}</p>
    </article>
  );
}

function Logo() {
  return (
    <span className="grid size-9 place-items-center rounded-xl bg-brand text-white" aria-hidden="true">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2">
        <path d="M10 13a5 5 0 0 0 7.5.5l1-1a5 5 0 0 0-7-7l-1 1" strokeLinecap="round" />
        <path d="M14 11a5 5 0 0 0-7.5-.5l-1 1a5 5 0 0 0 7 7l1-1" strokeLinecap="round" />
      </svg>
    </span>
  );
}

function fileFor(os: Os): DownloadFile {
  const found = FILES.find((file) => file.os === os);
  if (found) return found;
  return { os, filename: "", label: os, detail: "" };
}

function downloadUrl(filename: string): string {
  return `/downloads/${filename.split("/").map((part) => encodeURIComponent(part)).join("/")}`;
}

type NavigatorWithUAData = Navigator & {
  userAgentData?: {
    platform?: string;
    getHighEntropyValues?: (hints: string[]) => Promise<{ architecture?: string }>;
  };
};

function useVisitorOs(): Visitor {
  const [visitor, setVisitor] = useState<Visitor>("windows");
  useEffect(() => {
    let cancelled = false;
    const detected = detectOs();
    setVisitor(detected);
    if (detected === "macos-arm64") {
      const nav = navigator as NavigatorWithUAData;
      nav.userAgentData
        ?.getHighEntropyValues?.(["architecture"])
        .then(({ architecture }) => {
          if (!cancelled && architecture && /^x86/i.test(architecture)) {
            setVisitor("macos-x64");
          }
        })
        .catch(() => {});
    }
    return () => {
      cancelled = true;
    };
  }, []);
  return visitor;
}

function detectOs(): Visitor {
  const nav = navigator as NavigatorWithUAData;
  const ua = navigator.userAgent || "";
  if (/Android|iPhone|iPad|iPod/i.test(ua)) return "other";
  const platform = `${navigator.platform || ""} ${nav.userAgentData?.platform || ""} ${ua}`;
  if (/Win/i.test(platform)) return "windows";
  if (/Mac/i.test(platform)) return "macos-arm64";
  if (/Linux/i.test(platform)) return "linux";
  return "other";
}

function usePresence(): Partial<Record<Os, Presence>> {
  const [presence, setPresence] = useState<Partial<Record<Os, Presence>>>({});
  useEffect(() => {
    let cancelled = false;
    void (async () => {
      const next: Partial<Record<Os, Presence>> = {};
      for (const file of FILES) {
        next[file.os] = file.filename ? "checking" : "missing";
      }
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
