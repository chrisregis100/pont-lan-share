import type { ReactNode } from "react";

interface IconProps {
  size?: number;
}

const stroke = {
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 2,
  strokeLinecap: "round" as const,
  strokeLinejoin: "round" as const,
};

function svg(size: number, children: ReactNode) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" {...stroke}>
      {children}
    </svg>
  );
}

export function PontMark({ width = 20 }: { width?: number }) {
  const height = (width * 17) / 24;
  return (
    <svg width={width} height={height} viewBox="0 -1 24 17" aria-hidden="true">
      <g fill="#F3EEE7">
        <path d="M4.8 16L0 16L0 12A12 12 0 0 1 8.71 0.46L9.87 5.12A7.2 7.2 0 0 0 4.8 12Z" />
        <path d="M14.13 5.12L15.29 0.46A12 12 0 0 1 24 12L24 16L19.2 16L19.2 12A7.2 7.2 0 0 0 14.13 5.12Z" />
      </g>
      <path fill="#FF7433" d="M10.65 4.93L9.24 -0.7A13 13 0 0 1 14.76 -0.7L13.35 4.93A7.2 7.2 0 0 0 10.65 4.93Z" />
    </svg>
  );
}

export function IconSend({ size = 20 }: IconProps) {
  return svg(size, <path d="M22 2 11 13M22 2l-7 20-4-9-9-4 20-7z" />);
}

export function IconInbox({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M22 12h-6l-2 3h-4l-2-3H2" />
    <path d="M5 5h14l3 7v6a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-6l3-7z" />
  </>);
}

export function IconClock({ size = 20 }: IconProps) {
  return svg(size, <>
    <circle cx="12" cy="12" r="9" />
    <path d="M12 7v6l4 2" />
  </>);
}

export function IconSettings({ size = 20 }: IconProps) {
  return svg(size, <>
    <circle cx="12" cy="12" r="3" />
    <path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4" />
  </>);
}

export function IconMonitor({ size = 20 }: IconProps) {
  return svg(size, <>
    <rect x="3" y="4" width="18" height="12" rx="2" />
    <path d="M8 20h8M12 16v4" />
  </>);
}

export function IconPhone({ size = 20 }: IconProps) {
  return svg(size, <>
    <rect x="7" y="2" width="10" height="20" rx="2" />
    <path d="M11 18h2" />
  </>);
}

export function IconGlobe({ size = 20 }: IconProps) {
  return svg(size, <>
    <circle cx="12" cy="12" r="9" />
    <path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
  </>);
}

export function IconSearch({ size = 20 }: IconProps) {
  return svg(size, <>
    <circle cx="11" cy="11" r="7" />
    <path d="m20 20-3.5-3.5" />
  </>);
}

export function IconQr({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h2v2h-2zM18 14h2v2h-2zM14 18h2v2h-2zM18 18h2v2h-2z" />
  </>);
}

export function IconFolder({ size = 20 }: IconProps) {
  return svg(size, <path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />);
}

export function IconFile({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z" />
    <path d="M14 3v5h5" />
  </>);
}

export function IconText({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M5 6h14M12 6v12M8 18h8" />
  </>);
}

export function IconCheck({ size = 20 }: IconProps) {
  return svg(size, <path d="m5 12 5 5L20 7" />);
}

export function IconX({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M6 6l12 12M18 6 6 18" />
  </>);
}

export function IconUpload({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M12 16V5M8 8l4-4 4 4" />
    <path d="M5 19h14" />
  </>);
}

export function IconShield({ size = 20 }: IconProps) {
  return svg(size, <path d="M12 3 5 6v6c0 5 3.2 7.6 7 9 3.8-1.4 7-4 7-9V6z" />);
}

export function IconWifi({ size = 20 }: IconProps) {
  return svg(size, <>
    <path d="M5 12.5a10 10 0 0 1 14 0" />
    <path d="M8 15.5a6 6 0 0 1 8 0" />
    <path d="M12 19h.01" />
  </>);
}
