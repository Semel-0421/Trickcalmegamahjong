/** Optional social-login account (same-origin server API). Guests never touch this. */

export type Stats = { games: number; firsts: number; rank_sum: number };
export type Me = { id: string; nickname: string | null; stats: Stats };
export type Providers = { google: boolean; kakao: boolean };

const NICKNAME_FORBIDDEN = /[<>&"']/;

/** Same rule as the server: trimmed, 1-12 characters, no control characters, none of `<>&"'`. */
export function validAccountNickname(value: string): boolean {
  const text = value.trim();
  const size = Array.from(text).length;
  return size >= 1 && size <= 12 && !/\p{Cc}/u.test(text) && !NICKNAME_FORBIDDEN.test(text);
}

export const NICKNAME_RULE_KO = "1~12자, < > & \" ' 는 쓸 수 없습니다.";

/** "대국 n · 1등 n · 평균 순위 x.xx" ("-" until the first game). */
export function statsSummary(stats: Stats): string {
  const average = stats.games > 0 ? (stats.rank_sum / stats.games).toFixed(2) : "-";
  return `대국 ${stats.games} · 1등 ${stats.firsts} · 평균 순위 ${average}`;
}

const TIMEOUT_MS = 5_000;
const opts = (init: RequestInit = {}): RequestInit => ({
  credentials: "same-origin", ...init, signal: AbortSignal.timeout(TIMEOUT_MS),
});

export async function fetchProviders(): Promise<Providers> {
  try {
    const res = await fetch("/auth/providers", opts());
    if (!res.ok) return { google: false, kakao: false };
    const body = await res.json() as Partial<Providers>;
    return { google: body.google === true, kakao: body.kakao === true };
  } catch {
    return { google: false, kakao: false };
  }
}

/** The logged-in account, or null for 401/404/network trouble (= guest). */
export async function fetchMe(): Promise<Me | null> {
  try {
    const res = await fetch("/me", opts());
    if (!res.ok) return null;
    const body = await res.json() as Partial<Me>;
    if (typeof body.id !== "string") return null;
    const s: Partial<Stats> = body.stats ?? {};
    return {
      id: body.id,
      nickname: typeof body.nickname === "string" ? body.nickname : null,
      stats: { games: s.games ?? 0, firsts: s.firsts ?? 0, rank_sum: s.rank_sum ?? 0 },
    };
  } catch {
    return null;
  }
}

/** Returns the saved nickname, or null when the server rejected it or could not be reached. */
export async function postNickname(nickname: string): Promise<string | null> {
  try {
    const res = await fetch("/me/nickname", opts({
      method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify({ nickname }),
    }));
    if (!res.ok) return null;
    const body = await res.json() as { nickname?: unknown };
    return typeof body.nickname === "string" ? body.nickname : null;
  } catch {
    return null;
  }
}

export async function postLogout(): Promise<boolean> {
  try {
    return (await fetch("/auth/logout", opts({ method: "POST" }))).status === 204;
  } catch {
    return false;
  }
}

export async function deleteAccount(): Promise<boolean> {
  try {
    return (await fetch("/me", opts({ method: "DELETE" }))).status === 204;
  } catch {
    return false;
  }
}

export function loginUrl(provider: keyof Providers): string {
  return `/auth/${provider}/start`;
}

// --- shared state, so the home screen and the settings window agree ---

let me: Me | null = null;
let providers: Providers = { google: false, kakao: false };
const listeners = new Set<() => void>();

export const currentMe = (): Me | null => me;
export const currentProviders = (): Providers => providers;

function emit(): void {
  for (const fn of [...listeners]) fn();
}

/** Subscribe while `alive()` stays true; a rebuilt screen drops its old listener by itself. */
export function onAccountChange(fn: () => void, alive: () => boolean): void {
  const wrapped = () => {
    if (!alive()) {
      listeners.delete(wrapped);
      return;
    }
    fn();
  };
  listeners.add(wrapped);
}

export function setMe(next: Me | null): void {
  me = next;
  emit();
}

export async function refreshAccount(): Promise<void> {
  [providers, me] = await Promise.all([fetchProviders(), fetchMe()]);
  emit();
}
