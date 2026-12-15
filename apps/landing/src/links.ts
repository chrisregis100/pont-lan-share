export const REPO_URL = "https://github.com/chrisregis100/pont-lan-share";
export const REPO_API = "https://api.github.com/repos/chrisregis100/pont-lan-share";
export const LICENSE_URL = `${REPO_URL}/blob/main/LICENSE`;
export const CONTRIBUTING_URL = `${REPO_URL}/blob/main/CONTRIBUTING.md`;
export const ISSUES_URL = `${REPO_URL}/issues/new/choose`;

export function readStarCount(payload: unknown): number | null {
  if (!payload || typeof payload !== "object") return null;
  const count = (payload as { stargazers_count?: unknown }).stargazers_count;
  if (typeof count !== "number" || !Number.isFinite(count) || count < 0) return null;
  return Math.trunc(count);
}

export function formatStarCount(count: number): string {
  return new Intl.NumberFormat("fr-FR").format(count);
}
