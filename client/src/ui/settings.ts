import type { Action } from "../protocol/Action";
import type { BotSpeed } from "../protocol/BotSpeed";
import type { PlayerView } from "../protocol/PlayerView";
import { SFX_THEMES, type SfxTheme } from "../scene/sfx";

/** Quick play settings, kept per browser. */
export type QuickSettings = {
  autoWin: boolean; noCalls: boolean; autoDiscard: boolean; autoSort: boolean; oneTapDiscard: boolean;
  /** Confirm a riichi with its tile, waits and a furiten warning before sending it. */
  riichiConfirm: boolean;
};

const KEY = "trickcal.quickSettings";
export const defaultSettings: QuickSettings = {
  autoWin: false, noCalls: false, autoDiscard: false, autoSort: true, oneTapDiscard: false, riichiConfirm: true,
};

export function loadSettings(storage: Pick<Storage, "getItem"> | undefined = safeStorage()): QuickSettings {
  try {
    const raw = storage?.getItem(KEY);
    if (!raw) return { ...defaultSettings };
    const parsed = JSON.parse(raw) as Partial<QuickSettings>;
    return {
      autoWin: parsed.autoWin === true, noCalls: parsed.noCalls === true, autoDiscard: parsed.autoDiscard === true,
      autoSort: parsed.autoSort !== false, oneTapDiscard: parsed.oneTapDiscard === true,
      riichiConfirm: parsed.riichiConfirm !== false,
    };
  } catch {
    return { ...defaultSettings };
  }
}

export function saveSettings(settings: QuickSettings, storage: Pick<Storage, "setItem"> | undefined = safeStorage()): void {
  try {
    storage?.setItem(KEY, JSON.stringify(settings));
  } catch {
    // private mode or blocked storage: the toggles still work for this page view
  }
}

// --- Options window (설정). Sound, motion and low-spec live beside the quick toggles. ---

/** Sound and screen options. Volumes are 0-100. `reducedMotion` null follows the device setting. */
export type OptionSettings = {
  bgmVolume: number; bgmMuted: boolean; sfxVolume: number; sfxMuted: boolean; reducedMotion: boolean | null;
  botSpeed: BotSpeed | null; sfxTheme: SfxTheme;
};
export const SFX_THEME_LABELS = { default: "기본", soft: "부드러움", retro: "레트로" } satisfies Record<SfxTheme, string>;
export const BOT_SPEED_LABELS = { normal: "보통", fast: "빠름", instant: "즉시" } satisfies Record<BotSpeed, string>;

function isBotSpeed(value: unknown): value is BotSpeed {
  return typeof value === "string" && Object.hasOwn(BOT_SPEED_LABELS, value);
}
export const OPTIONS_KEY = "trickcal.options";
export const LOW_SPEC_KEY = "trickcal.lowSpec";
export const defaultOptions: OptionSettings = {
  bgmVolume: 100, bgmMuted: false, sfxVolume: 100, sfxMuted: false, reducedMotion: null,
  botSpeed: null, sfxTheme: "default",
};

/** 0-100 integer; anything that is not a finite number falls back to `fallback`. */
export function clampPercent(value: unknown, fallback = 100): number {
  return typeof value === "number" && Number.isFinite(value) ? Math.min(100, Math.max(0, Math.round(value))) : fallback;
}

/** The old 효과음끔 flag, kept readable so a saved "sound off" survives the move to the options window. */
function legacySoundOff(storage: Pick<Storage, "getItem"> | undefined): boolean {
  try {
    const raw = storage?.getItem(KEY);
    return raw ? (JSON.parse(raw) as { soundOff?: unknown }).soundOff === true : false;
  } catch {
    return false;
  }
}

export function loadOptions(storage: Pick<Storage, "getItem"> | undefined = safeStorage()): OptionSettings {
  const legacy = legacySoundOff(storage);
  try {
    const raw = storage?.getItem(OPTIONS_KEY);
    if (!raw) return { ...defaultOptions, sfxMuted: legacy };
    const parsed = JSON.parse(raw) as Partial<Record<keyof OptionSettings, unknown>>;
    return {
      bgmVolume: clampPercent(parsed.bgmVolume), bgmMuted: parsed.bgmMuted === true,
      sfxVolume: clampPercent(parsed.sfxVolume),
      sfxMuted: typeof parsed.sfxMuted === "boolean" ? parsed.sfxMuted : legacy,
      reducedMotion: typeof parsed.reducedMotion === "boolean" ? parsed.reducedMotion : null,
      botSpeed: isBotSpeed(parsed.botSpeed) ? parsed.botSpeed : null,
      sfxTheme: SFX_THEMES.includes(parsed.sfxTheme as SfxTheme) ? parsed.sfxTheme as SfxTheme : "default",
    };
  } catch {
    return { ...defaultOptions, sfxMuted: legacy };
  }
}

export function saveOptions(options: OptionSettings, storage: Pick<Storage, "setItem"> | undefined = safeStorage()): void {
  try {
    storage?.setItem(OPTIONS_KEY, JSON.stringify(options));
  } catch {
    // private mode or blocked storage: the options still apply for this page view
  }
}

/** Saved low-spec choice: true on, false off, null when the player has not chosen (auto). */
export function loadLowSpec(storage: Pick<Storage, "getItem"> | undefined = safeStorage()): boolean | null {
  try {
    const raw = storage?.getItem(LOW_SPEC_KEY);
    if (raw === "1") return true;
    if (raw === "0") return false;
    return null;
  } catch {
    return null;
  }
}

export function saveLowSpec(on: boolean, storage: Pick<Storage, "setItem"> | undefined = safeStorage()): void {
  try {
    storage?.setItem(LOW_SPEC_KEY, on ? "1" : "0");
  } catch {
    // private mode or blocked storage: the toggle still applies to this page
  }
}

export type SettingsChange = "quick" | "options" | "lowSpec" | "reset";
type Listener = (change: SettingsChange, key?: string) => void;
const listeners = new Set<Listener>();
/** Listen to every settings change (options window, quick bar, audio, stage). Returns the unsubscribe. */
export function subscribeSettings(fn: Listener): () => void {
  listeners.add(fn);
  return () => { listeners.delete(fn); };
}
export function notifySettings(change: SettingsChange, key?: string): void {
  for (const fn of [...listeners]) fn(change, key);
}

// One live object per kind, mutated in place: the table keeps a reference across re-renders.
const quickLive: QuickSettings = loadSettings();
const optionsLive: OptionSettings = loadOptions();

/** The shared objects as they are now, without touching storage (storage may be blocked). */
export const liveQuick = (): QuickSettings => quickLive;
export const liveOptions = (): OptionSettings => optionsLive;

/** Re-read the saved settings into the shared objects (call when a screen is built). */
export function currentQuick(): QuickSettings {
  Object.assign(quickLive, loadSettings());
  return quickLive;
}
export function currentOptions(): OptionSettings {
  Object.assign(optionsLive, loadOptions());
  return optionsLive;
}

export function updateQuick(patch: Partial<QuickSettings>): void {
  Object.assign(quickLive, patch);
  saveSettings(quickLive);
  notifySettings("quick", Object.keys(patch)[0]);
}

export function updateOptions(patch: Partial<OptionSettings>): void {
  Object.assign(optionsLive, patch);
  saveOptions(optionsLive);
  applyDocumentOptions();
  notifySettings("options", Object.keys(patch)[0]);
}

/** Low-spec lives in the table's scene; the table registers how to read and change it. */
export type LowSpecBridge = { get(): boolean; set(on: boolean): void; reset(): void };
let lowSpecBridge: LowSpecBridge | undefined;
export function registerLowSpec(bridge: LowSpecBridge | undefined): void {
  lowSpecBridge = bridge;
}
export function lowSpecOn(): boolean {
  return lowSpecBridge ? lowSpecBridge.get() : loadLowSpec() === true;
}
export function setLowSpecOption(on: boolean): void {
  if (lowSpecBridge) lowSpecBridge.set(on);
  else saveLowSpec(on);
  notifySettings("lowSpec");
}

/** Effective reduced motion: the saved choice, else the device setting. */
export function reducedMotionOn(options: OptionSettings = optionsLive): boolean {
  if (options.reducedMotion !== null) return options.reducedMotion;
  try {
    return !!globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
  } catch {
    return false;
  }
}

/** Mirror the options that CSS needs onto <html>. */
export function applyDocumentOptions(): void {
  if (typeof document === "undefined") return;
  const root = document.documentElement;
  if (reducedMotionOn()) root.dataset.motion = "reduce";
  else delete root.dataset.motion;
}

/** 설정 초기화: everything the options window shows goes back to its default. */
export function resetAllSettings(storage: Pick<Storage, "removeItem"> | undefined = safeStorage()): void {
  try {
    for (const key of [KEY, OPTIONS_KEY, LOW_SPEC_KEY]) storage?.removeItem(key);
  } catch {
    // blocked storage: only the live values reset
  }
  Object.assign(quickLive, defaultSettings);
  Object.assign(optionsLive, defaultOptions);
  lowSpecBridge?.reset();
  applyDocumentOptions();
  notifySettings("reset");
}

/** Old 효과음끔 users: write their choice into the new key once, since quick saves no longer carry it. */
function migrateLegacySound(): void {
  try {
    const storage = safeStorage();
    if (storage && !storage.getItem(OPTIONS_KEY) && legacySoundOff(storage)) saveOptions(optionsLive, storage);
  } catch {
    // ignore
  }
}
migrateLegacySound();
applyDocumentOptions();

function safeStorage(): Storage | undefined {
  try {
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}

/**
 * Riichi: the drawn tile is thrown automatically unless tsumo, a kan or an ability is possible.
 * The action the quick settings take for the player, or null to wait for them.
 * - autoWin: tsumo/ron as soon as it is legal (no check of yaku or points).
 * - noCalls: pass on chi/pon/kan chances; never passes a ron.
 * - autoDiscard: throw the drawn tile, but stop whenever something else is possible
 *   (win, riichi, closed or added kan).
 */
export function autoActionFor(view: PlayerView, settings: QuickSettings): Action | null {
  const legal = view.legal_actions;
  if (legal.length === 0) return null;
  const has = (name: "Tsumo" | "Ron" | "Pass") => legal.includes(name);
  if (settings.autoWin) {
    if (has("Tsumo")) return "Tsumo";
    if (has("Ron")) return "Ron";
  }
  if (settings.noCalls && has("Pass") && !has("Ron") && !has("Tsumo")) return "Pass";
  // After riichi the drawn tile goes out by itself; stop only for tsumo, a kan or an ability choice.
  if (view.riichi[view.seat] && view.my_draw !== null && !has("Tsumo") && !view.prompt) {
    const choice = legal.some(a => typeof a === "object" && ("Ankan" in a || "Kakan" in a || "UseAbility" in a));
    const discard = legal.find(a => typeof a === "object" && "Discard" in a && a.Discard === view.my_draw);
    if (!choice && discard) return discard;
  }
  if (settings.autoDiscard && view.my_draw !== null && !has("Tsumo") && !has("Ron")) {
    const blocking = legal.some(a => typeof a === "object" && ("Riichi" in a || "Ankan" in a || "Kakan" in a));
    const discard = legal.find(a => typeof a === "object" && "Discard" in a && a.Discard === view.my_draw);
    if (!blocking && discard) return discard;
  }
  return null;
}
