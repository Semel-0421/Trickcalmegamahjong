import { describe, expect, it } from "vitest";
import { drawPanel, type PanelInfo } from "./panel";

describe("center panel", () => {
  it("draws no 2D riichi stick (the 3D stick is the only one)", () => {
    const calls: string[] = [];
    const ctx = new Proxy({}, {
      get: (_t, name: string) => {
        if (name === "measureText") return () => ({ width: 0 });
        return (...args: unknown[]) => { calls.push(`${name}:${args.length}`); };
      },
      set: () => true,
    });
    const canvas = { width: 0, height: 0, getContext: () => ctx } as unknown as HTMLCanvasElement;
    const info: PanelInfo = {
      round: "동1국", wallRemaining: 69, honba: 0, sticks: 2, scores: [25_000, 25_000, 25_000, 25_000],
      winds: ["동", "남", "서", "북"], riichi: [true, true, false, false], dealer: 0, me: 0,
    };
    drawPanel(canvas, info);
    expect(calls.some(c => c.startsWith("fillText"))).toBe(true);
    expect(calls.some(c => c.startsWith("roundRect"))).toBe(false);
  });
});
