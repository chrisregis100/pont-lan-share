const UNITS = ["o", "Ko", "Mo", "Go", "To"];

/** Taille lisible en français : `700 Mo`, `1,2 Go`. */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 o";
  let value = bytes;
  let unit = 0;
  while (value >= 1024 && unit < UNITS.length - 1) {
    value /= 1024;
    unit += 1;
  }
  const rounded = value >= 10 || unit === 0 ? Math.round(value) : Math.round(value * 10) / 10;
  const text = Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1).replace(".", ",");
  return `${text} ${UNITS[unit]}`;
}

export function formatSpeed(bytesPerSecond: number): string {
  if (!Number.isFinite(bytesPerSecond) || bytesPerSecond <= 0) return "0 o/s";
  return `${formatBytes(bytesPerSecond)}/s`;
}

export function formatEta(seconds: number | null): string {
  if (seconds === null || !Number.isFinite(seconds)) return "";
  if (seconds < 60) return `≈ ${Math.max(1, Math.round(seconds))} s restantes`;
  const minutes = Math.round(seconds / 60);
  return `≈ ${minutes} min restantes`;
}

export function formatCount(count: number, singular: string, plural: string): string {
  return `${count} ${count > 1 ? plural : singular}`;
}

export function shortDir(path: string): string {
  const parts = path.split(/[\\/]/).filter(Boolean);
  if (parts.length === 0) return path;
  return parts.slice(-2).join("/");
}

export function dayLabel(unixSeconds: number): string {
  const date = new Date(unixSeconds * 1000);
  const start = (value: Date) => new Date(value.getFullYear(), value.getMonth(), value.getDate()).getTime();
  const diff = Math.round((start(new Date()) - start(date)) / 86_400_000);
  if (diff === 0) return "Aujourd'hui";
  if (diff === 1) return "Hier";
  return date.toLocaleDateString("fr-FR", { day: "numeric", month: "long" });
}

export function fileTone(name: string): string {
  const extension = name.split(".").pop()?.toLowerCase() ?? "";
  if (["jpg", "jpeg", "png", "gif", "webp", "heic"].includes(extension)) return "teal";
  if (["mp4", "mov", "mkv", "webm"].includes(extension)) return "brand";
  if (extension === "pdf") return "danger";
  if (["zip", "tar", "gz", "7z"].includes(extension)) return "warn";
  return "brand";
}

export function fileBadge(name: string): string {
  const extension = name.split(".").pop()?.toLowerCase() ?? "fic";
  return extension.slice(0, 3).toUpperCase();
}

export function statusLabel(status: string): string {
  const labels: Record<string, string> = {
    done: "Terminé",
    refused: "Refusé",
    cancelled: "Annulé",
    error: "Erreur",
    transferring: "En cours",
    preparing: "Préparation",
  };
  return labels[status] ?? status;
}

export function directionLabel(direction: string): string {
  return direction === "out" ? "Envoyé" : "Reçu";
}

export function percentOf(done: number, total: number): number {
  if (total <= 0) return 0;
  return Math.max(0, Math.min(100, Math.round((done / total) * 100)));
}
