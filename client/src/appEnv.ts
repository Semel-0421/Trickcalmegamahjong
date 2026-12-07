/**
 * Browser / player-app WebView environment detection and `/download/meta.json` client (Plan 29).
 */

export interface AvailableDownloadMeta {
  available: true;
  filename: string;
  download_url: string;
  version_code: number | null;
  version_name: string | null;
  size_bytes: number;
  sha256: string | null;
  built_at: string | null;
  min_sdk: number;
  guest_only: boolean;
}

export interface UnavailableDownloadMeta {
  available: false;
  filename: string;
  download_url: null;
  version_code: null;
  version_name: null;
  size_bytes: null;
  sha256: null;
  built_at: null;
  min_sdk: number;
  guest_only: boolean;
}

export type DownloadMeta = AvailableDownloadMeta | UnavailableDownloadMeta;

type PlayerBridgeWindow = Window & {
  TrickcalPlayerApp?: {
    getVersionName?: () => string;
    getVersionCode?: () => number;
  };
};

const TIMEOUT_MS = 4000;
const DEFAULT_FILENAME = "trickcal-mahjong.apk";
const DEFAULT_DOWNLOAD_URL = "/download/trickcal-mahjong.apk";

let cachedMeta: DownloadMeta | null = null;
let inFlight: Promise<DownloadMeta | null> | null = null;

/**
 * Returns true ONLY inside the official `dev.trickcal.player` Android WebView.
 * Never matches generic `; wv)` user agents so KakaoTalk / Discord in-app browsers still see the download UI.
 */
export function isPlayerAppWebView(
  win: Window | undefined = typeof window !== "undefined" ? window : undefined,
  nav: Pick<Navigator, "userAgent"> | undefined = typeof navigator !== "undefined" ? navigator : undefined,
): boolean {
  if (win && Boolean((win as PlayerBridgeWindow).TrickcalPlayerApp)) {
    return true;
  }
  const ua = nav?.userAgent ?? "";
  return /\bTrickcalPlayerApp\//.test(ua);
}

/** Detects iOS / iPadOS browsers so the install modal can warn that the file is an Android-only APK. */
export function isIosBrowser(
  nav: Pick<Navigator, "userAgent" | "maxTouchPoints"> | undefined =
    typeof navigator !== "undefined" ? navigator : undefined,
): boolean {
  if (!nav) return false;
  const ua = nav.userAgent ?? "";
  if (/\b(?:iPhone|iPad|iPod)\b/i.test(ua)) return true;
  return /\bMacintosh\b/.test(ua) && (nav.maxTouchPoints ?? 0) > 1;
}

/** Formats a positive byte count as megabytes with one decimal place (minimum `0.1 MB`). */
export function formatBytesMb(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0.0 MB";
  const mb = bytes / (1024 * 1024);
  return `${Math.max(0.1, mb).toFixed(1)} MB`;
}

function normalizeDownloadMeta(raw: unknown): DownloadMeta | null {
  if (!raw || typeof raw !== "object") return null;
  const record = raw as Record<string, unknown>;
  const filename = typeof record.filename === "string" && record.filename.length > 0
    ? record.filename
    : DEFAULT_FILENAME;
  const minSdk = typeof record.min_sdk === "number" && Number.isFinite(record.min_sdk)
    ? record.min_sdk
    : 26;
  const guestOnly = typeof record.guest_only === "boolean" ? record.guest_only : false;

  if (
    record.available === true
    && typeof record.size_bytes === "number"
    && Number.isFinite(record.size_bytes)
    && record.size_bytes > 0
  ) {
    return {
      available: true,
      filename,
      download_url: typeof record.download_url === "string" && record.download_url.length > 0
        ? record.download_url
        : DEFAULT_DOWNLOAD_URL,
      version_code: typeof record.version_code === "number" && Number.isFinite(record.version_code)
        ? record.version_code
        : null,
      version_name: typeof record.version_name === "string" && record.version_name.trim().length > 0
        ? record.version_name.trim()
        : null,
      size_bytes: record.size_bytes,
      sha256: typeof record.sha256 === "string" && record.sha256.length > 0 ? record.sha256 : null,
      built_at: typeof record.built_at === "string" && record.built_at.length > 0 ? record.built_at : null,
      min_sdk: minSdk,
      guest_only: guestOnly,
    };
  }

  if (record.available === false) {
    return {
      available: false,
      filename,
      download_url: null,
      version_code: null,
      version_name: null,
      size_bytes: null,
      sha256: null,
      built_at: null,
      min_sdk: minSdk,
      guest_only: guestOnly,
    };
  }

  return null;
}

/**
 * Fetches `/download/meta.json` once per session (`credentials: "same-origin"`).
 * Network errors or non-2xx responses return `null` without poisoning future retries.
 */
export async function fetchDownloadMeta(): Promise<DownloadMeta | null> {
  if (cachedMeta) return cachedMeta;
  if (inFlight) return inFlight;

  const request = (async (): Promise<DownloadMeta | null> => {
    try {
      const response = await fetch("/download/meta.json", {
        credentials: "same-origin",
        signal: AbortSignal.timeout(TIMEOUT_MS),
      });
      if (!response.ok) return null;
      const parsed = normalizeDownloadMeta(await response.json());
      if (parsed) cachedMeta = parsed;
      return parsed;
    } catch {
      return null;
    } finally {
      inFlight = null;
    }
  })();

  inFlight = request;
  return request;
}

/** Clears the session cache and any in-flight reference (used by unit test teardown). */
export function resetDownloadMetaCache(): void {
  cachedMeta = null;
  inFlight = null;
}
