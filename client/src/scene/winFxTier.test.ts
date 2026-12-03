import { describe, expect, it } from "vitest";
import { resultStamp } from "../overlay/resultStamp";
import type { WinResult } from "../protocol/WinResult";
import { highestWinFx, winFxLabel, winFxPlan } from "./winFxTier";

function result(p: Partial<WinResult>): WinResult {
  return { yaku: [["Riichi", 1]], dora: 0, red: 0, ura: 0, honba_han: 0, han: 1, fu: 30, base: 0, ...p };
}

describe("winFxPlan", () => {
  it("below mangan is null", () => {
    expect(winFxPlan(result({ han: 3, fu: 30 }))).toBeNull();
    expect(winFxPlan(result({ han: 4, fu: 30 }))).toBeNull();
  });
  it("mangan is t1 by han or by fu", () => {
    expect(winFxPlan(result({ han: 5 }))).toEqual({ tier: "t1" });
    expect(winFxPlan(result({ han: 4, fu: 40 }))).toEqual({ tier: "t1" });
  });
  it("haneman and baiman are t2 with a variant", () => {
    expect(winFxPlan(result({ han: 7 }))).toEqual({ tier: "t2", variant: "haneman" });
    expect(winFxPlan(result({ han: 8 }))).toEqual({ tier: "t2", variant: "baiman" });
    expect(winFxPlan(result({ han: 10 }))).toEqual({ tier: "t2", variant: "baiman" });
  });
  it("sanbaiman is t3", () => expect(winFxPlan(result({ han: 12 }))).toEqual({ tier: "t3" }));
  it("counted yakuman and yakuman yaku are t4", () => {
    expect(winFxPlan(result({ han: 13 }))).toEqual({ tier: "t4" });
    expect(winFxPlan(result({ han: 26, yaku: [["Kokushi", 13], ["Suuankou", 13]] }))).toEqual({ tier: "t4", yakumanMultiple: 2 });
  });
  it("honba han does not count", () => expect(winFxPlan(result({ han: 6, honba_han: 1 }))).toEqual({ tier: "t1" }));
  it("labels seven stacked yakuman independently of dora and honba", () => {
    const plan = winFxPlan(result({
      yaku: [["Daisuushii", 26], ["SuuankouTanki", 26], ["Tsuuiisou", 13], ["Suukantsu", 13], ["SekijouSannen", 13]],
      han: 104, dora: 10, honba_han: 3,
    }))!;
    expect(winFxLabel(plan)).toBe("7배 역만");
    const stamp = resultStamp(plan);
    expect(stamp.getAttribute("aria-label")).toBe("7배 역만");
    expect(stamp.textContent).toBe("7배 역만");
    expect(stamp.classList.contains("result-stamp-multiple")).toBe(true);
  });
  it("labels", () => {
    expect(winFxLabel({ tier: "t2", variant: "baiman" })).toBe("倍満");
    expect(winFxLabel({ tier: "t2", variant: "haneman" })).toBe("跳満");
    expect(winFxLabel({ tier: "t4" })).toBe("役満");
  });
});

describe("highestWinFx", () => {
  it("double ron plays the higher tier, first on a tie", () => {
    expect(highestWinFx([result({ han: 5 }), result({ han: 12 })])).toBe(1);
    expect(highestWinFx([result({ han: 8 }), result({ han: 6 })])).toBe(0);
    expect(highestWinFx([result({ han: 5 }), result({ han: 5 })])).toBe(0);
  });
  it("is -1 when nothing reaches mangan", () => expect(highestWinFx([result({ han: 2 })])).toBe(-1));
});
