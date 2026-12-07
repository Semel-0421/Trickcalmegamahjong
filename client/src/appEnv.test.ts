import { afterEach, describe, expect, it, vi } from "vitest";
import {
  fetchDownloadMeta,
  formatBytesMb,
  isIosBrowser,
  isPlayerAppWebView,
  resetDownloadMetaCache,
} from "./appEnv";

afterEach(() => {
  resetDownloadMetaCache();
  vi.unstubAllGlobals();
});

describe("isPlayerAppWebView", () => {
  it("matches only the official TrickcalPlayerApp bridge or UA token, never generic Android wv", () => {
    const plainWin = {} as Window;
    expect(
      isPlayerAppWebView(plainWin, {
        userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 Chrome/131.0.0.0 Mobile Safari/537.36",
      }),
    ).toBe(false);

    // KakaoTalk / Discord / Instagram Android in-app browsers contain `; wv)` and MUST NOT be treated as player-app.
    expect(
      isPlayerAppWebView(plainWin, {
        userAgent:
          "Mozilla/5.0 (Linux; Android 14; SM-S928N Build/UP1A.231005.007; wv) AppleWebKit/537.36 Chrome/131.0.0.0 Mobile Safari/537.36 KAKAOTALK/11.0.0",
      }),
    ).toBe(false);

    expect(
      isPlayerAppWebView(plainWin, {
        userAgent:
          "Mozilla/5.0 (Linux; Android 14; Pixel 8; wv) AppleWebKit/537.36 Mobile Safari/537.36 TrickcalPlayerApp/0.1.11-alpha (code=6)",
      }),
    ).toBe(true);

    const bridgeWin = { TrickcalPlayerApp: { getVersionName: () => "0.1.11-alpha", getVersionCode: () => 6 } } as unknown as Window;
    expect(isPlayerAppWebView(bridgeWin, { userAgent: "Mozilla/5.0" })).toBe(true);
  });
});

describe("isIosBrowser", () => {
  it("detects iPhone, iPad, iPod, and desktop-UA iPadOS", () => {
    expect(isIosBrowser({ userAgent: "Mozilla/5.0 (iPhone; CPU iPhone OS 17_5 like Mac OS X)", maxTouchPoints: 5 })).toBe(true);
    expect(isIosBrowser({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", maxTouchPoints: 5 })).toBe(true);
    expect(isIosBrowser({ userAgent: "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)", maxTouchPoints: 0 })).toBe(false);
    expect(isIosBrowser({ userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8)", maxTouchPoints: 5 })).toBe(false);
  });
});

describe("formatBytesMb", () => {
  it("formats positive byte sizes in MB with one decimal place", () => {
    expect(formatBytesMb(0)).toBe("0.0 MB");
    expect(formatBytesMb(12_000)).toBe("0.1 MB");
    expect(formatBytesMb(8_912_896)).toBe("8.5 MB");
  });
});

describe("fetchDownloadMeta", () => {
  it("sends same-origin credentials, caches 200 JSON per session, and deduplicates concurrent requests", async () => {
    const fetchMock = vi.fn(async (_path: string, init?: RequestInit) => {
      expect(init?.credentials).toBe("same-origin");
      return new Response(
        JSON.stringify({
          available: true,
          filename: "trickcal-mahjong.apk",
          download_url: "/download/trickcal-mahjong.apk",
          version_code: 6,
          version_name: "0.1.11-alpha",
          size_bytes: 7_340_032,
          sha256: "abc123",
          built_at: "2026-12-07T00:00:00Z",
          min_sdk: 26,
          guest_only: true,
        }),
        { status: 200 },
      );
    });
    vi.stubGlobal("fetch", fetchMock);

    const [first, second] = await Promise.all([fetchDownloadMeta(), fetchDownloadMeta()]);
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(first).toMatchObject({
      available: true,
      version_code: 6,
      version_name: "0.1.11-alpha",
      size_bytes: 7_340_032,
    });
    expect(second).toEqual(first);

    const third = await fetchDownloadMeta();
    expect(fetchMock).toHaveBeenCalledTimes(1);
    expect(third).toEqual(first);
  });

  it("returns null on network error or non-200 without poisoning a subsequent retry", async () => {
    const fetchMock = vi
      .fn()
      .mockRejectedValueOnce(new TypeError("offline"))
      .mockResolvedValueOnce(new Response(null, { status: 502 }))
      .mockResolvedValueOnce(
        new Response(
          JSON.stringify({
            available: false,
            filename: "trickcal-mahjong.apk",
            download_url: null,
            version_code: null,
            version_name: null,
            size_bytes: null,
            sha256: null,
            built_at: null,
            min_sdk: 26,
            guest_only: true,
          }),
          { status: 200 },
        ),
      );
    vi.stubGlobal("fetch", fetchMock);

    expect(await fetchDownloadMeta()).toBeNull();
    expect(await fetchDownloadMeta()).toBeNull();
    expect(await fetchDownloadMeta()).toMatchObject({ available: false });
    expect(fetchMock).toHaveBeenCalledTimes(3);
  });
});
