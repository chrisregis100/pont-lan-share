import type { PairingPayload } from "@pont/protocol";

export interface ParsedPeer {
  address: string;
  fingerprint?: string;
  alias?: string;
}

/** Lit un QR Pont (JSON) ou une adresse `IP:port`. */
export function parsePairing(raw: string): ParsedPeer | null {
  const text = raw.trim();
  if (!text) return null;
  if (text.startsWith("{")) {
    try {
      const payload = JSON.parse(text) as Partial<PairingPayload>;
      if (!payload.ip || !payload.port) return null;
      return {
        address: `${payload.ip}:${payload.port}`,
        fingerprint: payload.fingerprint,
        alias: payload.alias,
      };
    } catch {
      return null;
    }
  }
  if (/^[\d.a-fA-F:[\]]+:\d+$/.test(text) || /^\d{1,3}(\.\d{1,3}){3}$/.test(text)) {
    return { address: text };
  }
  return null;
}
