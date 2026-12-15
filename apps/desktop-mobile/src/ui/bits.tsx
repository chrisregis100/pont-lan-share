import type { Peer } from "@pont/protocol";
import { fileBadge, fileTone, formatBytes } from "../lib/format";
import { IconGlobe, IconMonitor, IconPhone, PontMark } from "./icons";

export function DeviceGlyph({ type, size = 20 }: { type: string; size?: number }) {
  if (type === "mobile") return <IconPhone size={size} />;
  if (type === "web") return <IconGlobe size={size} />;
  return <IconMonitor size={size} />;
}

export function FileMark({ name }: { name: string }) {
  return <span className={`mark t-${fileTone(name)}`}>{fileBadge(name)}</span>;
}

export function Toggle({
  on,
  label,
  onToggle,
}: {
  on: boolean;
  label: string;
  onToggle: () => void;
}) {
  return (
    <button
      type="button"
      className={on ? "tg on" : "tg"}
      role="switch"
      aria-checked={on}
      aria-label={label}
      onClick={onToggle}
    >
      <span className="kn" />
    </button>
  );
}

export function peerHint(peer: Pick<Peer, "deviceModel" | "manual">): string {
  return peer.manual ? `${peer.deviceModel} · ajouté` : `${peer.deviceModel} · même Wi-Fi`;
}

export function FileLine({ name, detail }: { name: string; detail: string }) {
  return (
    <div className="frow">
      <FileMark name={name} />
      <div className="grow">
        <div className="bs ell">{name}</div>
        <div className="cap muted">{detail}</div>
      </div>
    </div>
  );
}

export function bytesLabel(size: number): string {
  return formatBytes(size);
}

export function Radar({ spinning }: { spinning: boolean }) {
  return (
    <div className="radar" aria-hidden="true">
      <span className="ring r3" />
      <span className="ring r2" />
      <span className="ring r1" />
      {spinning ? <span className="sweep" /> : null}
      <span className="logo">
        <PontMark width={36} />
      </span>
    </div>
  );
}
