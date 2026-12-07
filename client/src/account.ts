import { validNickname } from "./nickname";

/** Optional account login (plan 21 task 5). Every request is same-origin; the server owns the session cookie. */
export type Stats = { games: number; firsts: number; rank_sum: number };
export type Account = { nickname: string; stats: Stats };
export type Providers = { google: boolean; kakao: boolean };

export const LOGIN_PATHS = { google: "/auth/google/start", kakao: "/auth/kakao/start" } as const;
export const PRIVACY_PATH = "/privacy";
const LAST_PROVIDER_KEY = "trickcal.lastProvider";

/** The provider used for the last login attempt, so its button can be listed first. */
export function lastProvider(): keyof Providers | null {
  try {
    const value = localStorage.getItem(LAST_PROVIDER_KEY);
    return value === "google" || value === "kakao" ? value : null;
  } catch {
    return null;
  }
}

export function rememberProvider(key: keyof Providers): void {
  try {
    localStorage.setItem(LAST_PROVIDER_KEY, key);
  } catch {
    // Storage may be unavailable; the order is only a convenience.
  }
}
const TIMEOUT_MS = 4000;

async function call(path: string, init: RequestInit = {}): Promise<Response | null> {
  try {
    return await fetch(path, { credentials: "same-origin", signal: AbortSignal.timeout(TIMEOUT_MS), ...init });
  } catch {
    return null;
  }
}

/** Which providers the server has configured. A network error means neither. */
export async function fetchProviders(): Promise<Providers> {
  const none = { google: false, kakao: false };
  const response = await call("/auth/providers");
  if (!response?.ok) return none;
  try {
    const body = await response.json() as Partial<Providers>;
    return { google: body.google === true, kakao: body.kakao === true };
  } catch {
    return none;
  }
}

export async function fetchMe(): Promise<Account | null> {
  const response = await call("/me");
  if (!response?.ok) return null;
  try {
    const body = await response.json() as Partial<Account>;
    if (typeof body.nickname !== "string") return null;
    const stats = body.stats ?? { games: 0, firsts: 0, rank_sum: 0 };
    return {
      nickname: body.nickname,
      stats: { games: Number(stats.games) || 0, firsts: Number(stats.firsts) || 0, rank_sum: Number(stats.rank_sum) || 0 },
    };
  } catch {
    return null;
  }
}

/** "대국 12 · 1위 3 · 평균 순위 2.41", or null before the first game. */
export function statsSummary(stats: Stats): string | null {
  if (stats.games <= 0) return null;
  return `대국 ${stats.games} · 1위 ${stats.firsts} · 평균 순위 ${(stats.rank_sum / stats.games).toFixed(2)}`;
}

/** The server gives new accounts a "손님…" name; the player is asked to pick a real one. */
export function needsNickname(account: Account | null): boolean {
  return account !== null && account.nickname.startsWith("손님");
}

// --- shared state ---
let current: Account | null = null;
const listeners = new Set<(account: Account | null) => void>();

export const getAccount = (): Account | null => current;
export function setAccount(account: Account | null): void {
  current = account;
  for (const fn of [...listeners]) fn(account);
}
export function subscribeAccount(fn: (account: Account | null) => void): () => void {
  listeners.add(fn);
  return () => { listeners.delete(fn); };
}
export async function refreshAccount(): Promise<Account | null> {
  const account = await fetchMe();
  setAccount(account);
  return account;
}

const post = (path: string, body?: unknown) => call(path, body === undefined ? { method: "POST" } : {
  method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body),
});

export async function changeNickname(nickname: string): Promise<boolean> {
  const name = nickname.trim();
  if (!validNickname(name)) return false;
  const response = await post("/me/nickname", { nickname: name });
  if (!response?.ok) return false;
  if (current) setAccount({ ...current, nickname: name });
  return true;
}

export async function logout(): Promise<boolean> {
  const response = await post("/auth/logout");
  if (!response?.ok) return false;
  setAccount(null);
  return true;
}

export async function deleteAccount(): Promise<boolean> {
  const response = await call("/me", { method: "DELETE" });
  if (!response?.ok) return false;
  setAccount(null);
  return true;
}
