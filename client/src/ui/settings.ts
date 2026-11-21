import type { Action } from "../protocol/Action";
import type { PlayerView } from "../protocol/PlayerView";

/** Quick play settings, kept per browser. */
export type QuickSettings = {
  autoWin: boolean; noCalls: boolean; autoDiscard: boolean; autoSort: boolean; soundOff: boolean; oneTapDiscard: boolean;
  /** Confirm a riichi with its tile, waits and a furiten warning before sending it. */
  riichiConfirm: boolean;
};

const KEY = "trickcal.quickSettings";
export const defaultSettings: QuickSettings = {
  autoWin: false, noCalls: false, autoDiscard: false, autoSort: true, soundOff: false, oneTapDiscard: false, riichiConfirm: true,
};

export function loadSettings(storage: Pick<Storage, "getItem"> | undefined = safeStorage()): QuickSettings {
  try {
    const raw = storage?.getItem(KEY);
    if (!raw) return { ...defaultSettings };
    const parsed = JSON.parse(raw) as Partial<QuickSettings>;
    return {
      autoWin: parsed.autoWin === true, noCalls: parsed.noCalls === true, autoDiscard: parsed.autoDiscard === true,
      autoSort: parsed.autoSort !== false, soundOff: parsed.soundOff === true, oneTapDiscard: parsed.oneTapDiscard === true,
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
