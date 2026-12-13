import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { masterGainFor } from "../audio/bgm";
import { Sfx } from "../scene/sfx";
import { resetDownloadMetaCache } from "../appEnv";
import { closeAppDownloadDialog } from "./appDownload";
import { closeOptions, openOptions, optionsButton } from "./options";
import {
  currentOptions, defaultOptions, loadOptions, OPTIONS_KEY, resetAllSettings, saveOptions, updateOptions, updateQuick,
} from "./settings";

const dialog = () => document.querySelector<HTMLDialogElement>("dialog.options-dialog");
const control = (selector: string) => dialog()!.querySelector<HTMLElement>(selector)!;
const slider = (index: number) => dialog()!.querySelectorAll<HTMLInputElement>(".opt-range")[index];
const keydown = (target: Element, key: string, shiftKey = false) =>
  target.dispatchEvent(new KeyboardEvent("keydown", { key, shiftKey, bubbles: true, cancelable: true }));

beforeEach(() => {
  localStorage.clear();
  resetAllSettings();
});
afterEach(() => {
  closeAppDownloadDialog();
  closeOptions();
  resetDownloadMetaCache();
  vi.unstubAllGlobals();
  document.body.innerHTML = "";
  localStorage.clear();
  resetAllSettings();
});

describe("persistence", () => {
  it("round trips and survives bad or blocked storage", () => {
    const store: Record<string, string> = {};
    const storage = { getItem: (k: string) => store[k] ?? null, setItem: (k: string, v: string) => { store[k] = v; } };
    const options = { bgmVolume: 30, bgmMuted: true, sfxVolume: 60, sfxMuted: false, reducedMotion: true, botSpeed: "fast" as const, sfxTheme: "retro" as const };
    saveOptions(options, storage);
    expect(loadOptions(storage)).toEqual(options);
    expect(loadOptions({ getItem: () => "{broken" })).toEqual(defaultOptions);
    expect(loadOptions({ getItem: () => { throw new Error("blocked"); } })).toEqual(defaultOptions);
    expect(() => saveOptions(options, { setItem: () => { throw new Error("blocked"); } })).not.toThrow();
  });

  it("clamps volumes read from storage", () => {
    const raw = JSON.stringify({ bgmVolume: 400, sfxVolume: -5 });
    expect(loadOptions({ getItem: () => raw })).toMatchObject({ bgmVolume: 100, sfxVolume: 0 });
  });

  it("reads the old sound-off flag until the new setting is saved", () => {
    localStorage.setItem("trickcal.quickSettings", JSON.stringify({ soundOff: true }));
    expect(loadOptions(localStorage).sfxMuted).toBe(true);
    localStorage.setItem(OPTIONS_KEY, JSON.stringify({ sfxMuted: false }));
    expect(loadOptions(localStorage).sfxMuted).toBe(false);
  });

  it("dialog changes are written to localStorage at once", () => {
    openOptions(null);
    const bgm = slider(0);
    bgm.value = "40";
    bgm.dispatchEvent(new Event("input"));
    expect(JSON.parse(localStorage.getItem(OPTIONS_KEY)!).bgmVolume).toBe(40);
    expect(currentOptions().bgmVolume).toBe(40);
    const speed = control("select[aria-label='봇 속도']") as HTMLSelectElement;
    expect(speed.value).toBe("normal");
    speed.value = "instant";
    speed.dispatchEvent(new Event("change"));
    expect(currentOptions().botSpeed).toBe("instant");
    const theme = control("select[aria-label='효과음 종류']") as HTMLSelectElement;
    expect(theme.value).toBe("default");
    theme.value = "soft";
    theme.dispatchEvent(new Event("change"));
    expect(currentOptions().sfxTheme).toBe("soft");
  });

  it("validates the saved sound theme", () => {
    expect(loadOptions({ getItem: () => JSON.stringify({ sfxTheme: "retro" }) }).sfxTheme).toBe("retro");
    expect(loadOptions({ getItem: () => JSON.stringify({ sfxTheme: "bogus" }) }).sfxTheme).toBe("default");
    expect(loadOptions({ getItem: () => null }).sfxTheme).toBe("default");
  });
});

describe("volume wiring", () => {
  it("maps percent and mute to a master gain", () => {
    expect(masterGainFor(50, false)).toBe(0.5);
    expect(masterGainFor(50, true)).toBe(0);
    expect(masterGainFor(500, false)).toBe(1);
  });

  it("the effects slider changes the Sfx master gain", () => {
    const gains: Array<{ gain: { value: number }; to?: unknown }> = [];
    const destination = {};
    const node = () => ({ to: undefined as unknown, connect(n: unknown) { this.to = n; return n; }, gain: { value: 1, setValueAtTime() {}, exponentialRampToValueAtTime() {} } });
    const ctx = {
      currentTime: 0, sampleRate: 8000, state: "running", destination,
      createGain: () => { const g = node(); gains.push(g); return g; },
      createBuffer: () => ({ getChannelData: () => new Float32Array(800) }),
      createBufferSource: () => ({ ...node(), start() {}, stop() {} }),
      createBiquadFilter: () => ({ ...node(), frequency: {}, Q: {} }),
      createOscillator: () => ({ ...node(), frequency: { setValueAtTime() {}, exponentialRampToValueAtTime() {} }, start() {}, stop() {} }),
    };
    const sfx = new Sfx(() => false, () => ctx as unknown as AudioContext);
    const buffers = vi.spyOn(ctx, "createBuffer");
    sfx.prepare();
    expect(gains).toHaveLength(0);
    sfx.setVolume(0.25);
    sfx.play("discard");
    expect(buffers).toHaveBeenCalledOnce();
    const master = gains.find(g => g.to === destination)!;
    expect(master.gain.value).toBe(0.25);
    openOptions(null);
    const range = slider(1);
    range.value = "80";
    range.dispatchEvent(new Event("input"));
    sfx.setVolume(currentOptions().sfxVolume / 100);
    expect(currentOptions().sfxVolume).toBe(80);
    expect(master.gain.value).toBe(0.8);
  });

  it("the music slider drives the bgm master gain", async () => {
    vi.resetModules();
    const gains: Array<{ gain: { value: number } }> = [];
    class FakeCtx {
      state = "running"; destination = {}; currentTime = 0;
      createGain() { const g = { connect() {}, gain: { value: 1 } }; gains.push(g); return g; }
    }
    vi.stubGlobal("AudioContext", FakeCtx);
    vi.stubGlobal("fetch", vi.fn(async () => ({
      ok: true, json: async () => ({ title: "t", base: ["a"], riichi: ["r"] }),
    })));
    const bgm = await import("../audio/bgm");
    const settings = await import("./settings");
    const made = bgm.createBgm(true);
    await vi.waitFor(() => expect(gains.length).toBe(1));
    settings.updateOptions({ bgmVolume: 35 });
    expect(gains[0].gain.value).toBe(0.35);
    settings.updateOptions({ bgmMuted: true });
    expect(gains[0].gain.value).toBe(0);
    made.setMasterVolume(0.6);
    expect(gains[0].gain.value).toBe(0.6);
    vi.unstubAllGlobals();
  });
});

describe("dialog", () => {
  it("is a labelled modal dialog and focuses its first control", () => {
    const gear = optionsButton();
    document.body.append(gear);
    gear.focus();
    gear.click();
    const el = dialog()!;
    expect(el.getAttribute("role")).toBe("dialog");
    expect(el.getAttribute("aria-modal")).toBe("true");
    expect(document.getElementById(el.getAttribute("aria-labelledby")!)!.textContent).toBe("설정");
    expect(el.contains(document.activeElement)).toBe(true);
    expect(["소리", "플레이", "화면", "기타"].every(name => el.textContent!.includes(name))).toBe(true);
  });

  it("Escape and the close button close it and return focus to the gear", () => {
    const gear = optionsButton();
    document.body.append(gear);
    gear.focus();
    gear.click();
    keydown(document.activeElement!, "Escape");
    expect(dialog()).toBeNull();
    expect(document.activeElement).toBe(gear);
    gear.click();
    control(".options-close").click();
    expect(dialog()).toBeNull();
    expect(document.activeElement).toBe(gear);
  });

  it("traps Tab inside the dialog", () => {
    openOptions(null);
    const items = [...dialog()!.querySelectorAll<HTMLElement>("button, input, a[href]")].filter(item => !item.closest("[hidden]"));
    items.at(-1)!.focus();
    keydown(items.at(-1)!, "Tab");
    expect(document.activeElement).toBe(items[0]);
    keydown(items[0], "Tab", true);
    expect(document.activeElement).toBe(items.at(-1));
  });

  it("opens once, however many times the gear is pressed", () => {
    const gear = optionsButton();
    document.body.append(gear);
    gear.click();
    gear.click();
    expect(document.querySelectorAll("dialog.options-dialog")).toHaveLength(1);
  });

  it("shows the fan remix BGM credit line", () => {
    openOptions(null);
    const credit = dialog()!.querySelector<HTMLElement>("[data-bgm-credit]");
    expect(credit?.textContent).toMatch(/비공식 팬 편곡/);
  });

  it("reset asks first, then restores the defaults", () => {
    updateOptions({ bgmVolume: 10, sfxMuted: true });
    updateQuick({ autoWin: true });
    openOptions(null);
    control(".opt-action:not(.opt-danger)").click();
    expect(control(".opt-confirm").hidden).toBe(false);
    expect(currentOptions().bgmVolume).toBe(10);
    control(".opt-danger").click();
    expect(currentOptions()).toEqual(defaultOptions);
    expect(localStorage.getItem(OPTIONS_KEY)).toBeNull();
    expect(slider(0).value).toBe("100");
  });
});

describe("re-render survival", () => {
  it("the dialog stays on <body> and keeps its state when the screen DOM is rebuilt", () => {
    const screen = document.createElement("section");
    const gear = optionsButton({ compact: true });
    screen.append(gear);
    document.body.append(screen);
    gear.click();
    slider(0).value = "55";
    slider(0).dispatchEvent(new Event("input"));
    const el = dialog()!;
    // the table throws its whole DOM away and builds it again
    screen.remove();
    const rebuilt = document.createElement("section");
    const gear2 = optionsButton({ compact: true });
    rebuilt.append(gear2);
    document.body.append(rebuilt);
    expect(dialog()).toBe(el);
    expect(el.parentElement).toBe(document.body);
    expect(slider(0).value).toBe("55");
    // closing falls back to the gear that exists now
    keydown(document.activeElement!, "Escape");
    expect(document.activeElement).toBe(gear2);
  });

  it("a quick toggle changed in the dialog is seen by the next render", () => {
    openOptions(null);
    const row = [...dialog()!.querySelectorAll<HTMLButtonElement>(".opt-switch")].find(b => b.textContent!.startsWith("자동 화료"))!;
    row.click();
    expect(row.getAttribute("aria-checked")).toBe("true");
    expect(JSON.parse(localStorage.getItem("trickcal.quickSettings")!).autoWin).toBe(true);
  });
});

describe("Android app download action in settings", () => {
  it("mounts after reset and before privacy on web browsers, and hides inside player-app WebView", async () => {
    const metaBody = {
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
    };
    vi.stubGlobal("fetch", vi.fn(async (path: string) => {
      if (path === "/download/meta.json") return new Response(JSON.stringify(metaBody), { status: 200 });
      return new Response(null, { status: 404 });
    }));

    openOptions(null);
    await new Promise(resolve => setTimeout(resolve, 0));

    expect(control(".opt-action:not(.opt-danger)").textContent).toBe("설정 초기화");
    const actions = [...dialog()!.querySelectorAll<HTMLElement>(".opt-section:last-child .opt-action")]
      .filter(el => !el.closest("[hidden]"));
    expect(actions.map(el => el.textContent)).toEqual([
      "설정 초기화",
      "안드로이드 앱 다운로드",
      "개인정보 처리 안내",
    ]);

    dialog()!.querySelector<HTMLButtonElement>("[data-open-app-download]")!.click();
    expect(document.querySelector(".app-download-dialog")).not.toBeNull();
    closeAppDownloadDialog();
    closeOptions();

    resetDownloadMetaCache();
    vi.stubGlobal("navigator", {
      userAgent: "Mozilla/5.0 (Linux; Android 14; Pixel 8; wv) TrickcalPlayerApp/0.1.11-alpha (code=6)",
    });
    openOptions(null);
    await new Promise(resolve => setTimeout(resolve, 0));
    expect(dialog()!.querySelector("[data-open-app-download]")).toBeNull();
  });
});
