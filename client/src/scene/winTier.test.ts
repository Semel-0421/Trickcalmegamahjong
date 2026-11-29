import { describe, expect, it } from "vitest";
import type { WinResult } from "../protocol/WinResult";
import { drawTier, winTier } from "./winTier";

function result(p: Partial<WinResult>): WinResult {
  return { yaku: [["Riichi", 1]], dora: 0, red: 0, ura: 0, honba_han: 0, han: 1, fu: 30, base: 0, ...p };
}

describe("winTier", () => {
  it("below mangan is tier 1", () => expect(winTier(result({ han: 3, fu: 30 }))).toBe(1));
  it("4han 40fu is mangan", () => expect(winTier(result({ han: 4, fu: 40 }))).toBe(2));
  it("3han 70fu is mangan", () => expect(winTier(result({ han: 3, fu: 70 }))).toBe(2));
  it("honba han is excluded", () => expect(winTier(result({ han: 6, honba_han: 1, fu: 30 }))).toBe(2));
  it("8han is tier 3", () => expect(winTier(result({ han: 8 }))).toBe(3));
  it("counted yakuman is tier 4", () => expect(winTier(result({ han: 13 }))).toBe(4));
  it("yakuman yaku is tier 5", () =>
    expect(winTier(result({ han: 13, yaku: [["Kokushi", 13]] }))).toBe(5));
  it("ability-only 13 han (no 13-han yaku) stays tier 4", () =>
    expect(winTier(result({ han: 14, yaku: [["Riichi", 1], ["Tanyao", 1]] }))).toBe(4));
  it("draw tier is 1", () => expect(drawTier).toBe(1));
});
