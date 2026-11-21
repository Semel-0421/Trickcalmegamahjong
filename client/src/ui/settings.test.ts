import { describe, expect, it } from "vitest";
import type { Action } from "../protocol/Action";
import { dealtView } from "../scene/fixtures";
import { autoActionFor, defaultSettings, loadSettings, saveSettings } from "./settings";

const on = { autoWin: true, noCalls: true, autoDiscard: true, autoSort: false, soundOff: true, oneTapDiscard: true, riichiConfirm: false };
const view = (legal: Action[], draw: number | null = 13) => dealtView({ legal_actions: legal, my_draw: draw });

describe("quick settings", () => {
  it("does nothing while everything is off", () => {
    expect(autoActionFor(view(["Tsumo", { Discard: 13 }]), defaultSettings)).toBeNull();
  });

  it("auto win prefers tsumo, then ron", () => {
    expect(autoActionFor(view(["Tsumo", { Discard: 13 }]), { ...defaultSettings, autoWin: true })).toBe("Tsumo");
    expect(autoActionFor(view(["Ron", "Pass"], null), { ...defaultSettings, autoWin: true })).toBe("Ron");
  });

  it("no calls passes calls but never a ron", () => {
    const s = { ...defaultSettings, noCalls: true };
    expect(autoActionFor(view(["Pass", { Pon: [1, 2] }], null), s)).toBe("Pass");
    expect(autoActionFor(view(["Ron", "Pass"], null), s)).toBeNull();
  });

  it("auto discard throws the drawn tile and stops for anything special", () => {
    const s = { ...defaultSettings, autoDiscard: true };
    expect(autoActionFor(view([{ Discard: 13 }, { Discard: 2 }]), s)).toEqual({ Discard: 13 });
    expect(autoActionFor(view(["Tsumo", { Discard: 13 }]), s)).toBeNull();
    expect(autoActionFor(view([{ Riichi: 2 }, { Discard: 13 }]), s)).toBeNull();
    expect(autoActionFor(view([{ Ankan: 3 }, { Discard: 13 }]), s)).toBeNull();
    expect(autoActionFor(view([{ Discard: 2 }], null), s)).toBeNull();
  });

  it("all on: win beats discard", () => {
    expect(autoActionFor(view(["Tsumo", { Discard: 13 }]), on)).toBe("Tsumo");
  });

  it("settings round trip and survive bad storage", () => {
    const store: Record<string, string> = {};
    const storage = { getItem: (k: string) => store[k] ?? null, setItem: (k: string, v: string) => { store[k] = v; } };
    saveSettings(on, storage);
    expect(loadSettings(storage)).toEqual(on);
    expect(loadSettings({ getItem: () => "{broken" })).toEqual(defaultSettings);
    expect(() => saveSettings(on, { setItem: () => { throw new Error("blocked"); } })).not.toThrow();
  });
});

describe("riichi auto-tsumogiri", () => {
  const riichiView = (legal: Action[], extra = {}) =>
    dealtView({ legal_actions: legal, my_draw: 13, riichi: [true, false, false, false], ...extra });
  it("throws the drawn tile after riichi even with autoDiscard off", () => {
    expect(autoActionFor(riichiView([{ Discard: 13 }]), defaultSettings)).toEqual({ Discard: 13 });
  });
  it("stops for tsumo, kan or an ability choice", () => {
    expect(autoActionFor(riichiView([{ Discard: 13 }, "Tsumo"]), defaultSettings)).toBeNull();
    expect(autoActionFor(riichiView([{ Discard: 13 }, { Ankan: 3 } as unknown as Action]), defaultSettings)).toBeNull();
    expect(autoActionFor(riichiView([{ Discard: 13 }], { prompt: { kind: "wall_choice", tiles: [1, 2] } }), defaultSettings)).toBeNull();
  });
});
