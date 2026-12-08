import { describe, expect, it } from "vitest";
import { fmtAvg, fmtInt, fmtRate, HAN_BUCKET_LABELS, HAN_BUCKET_ORDER, sortedYaku, yakuLabel } from "./format";

describe("profile format", () => {
  it("formats rates", () => {
    expect(fmtRate(0.2344)).toBe("23.44%");
    expect(fmtRate(0)).toBe("0.00%");
    expect(fmtRate(null)).toBe("—");
  });
  it("formats averages and ints", () => {
    expect(fmtAvg(2.5477)).toBe("2.55");
    expect(fmtAvg(2.5477, 1)).toBe("2.5");
    expect(fmtAvg(null)).toBe("—");
    expect(fmtInt(12000)).toBe("12,000");
    expect(fmtInt(null)).toBe("—");
  });
  it("labels han buckets in order", () => {
    expect(HAN_BUCKET_ORDER).toEqual(["1", "2", "3", "4", "mangan", "haneman", "baiman", "sanbaiman", "han13", "yakuman", "double_yakuman"]);
    expect(HAN_BUCKET_ORDER.map((k) => HAN_BUCKET_LABELS[k])).toEqual(
      ["1판", "2판", "3판", "4판", "만관", "하네만", "배만", "삼배만", "13판 이상", "역만", "더블 역만"],
    );
  });
  it("labels yaku", () => {
    expect(yakuLabel("dora")).toBe("도라");
    expect(yakuLabel("ura")).toBe("뒷도라");
    expect(yakuLabel("red")).toBe("적도라");
    expect(yakuLabel("Riichi")).toBe("리치");
    expect(yakuLabel("Unknown")).toBe("Unknown");
  });
  it("sorts yaku by count then label", () => {
    expect(sortedYaku({ a: 1, b: 3 })[0][0]).toBe("b");
    expect(sortedYaku({ Tanyao: 2, Riichi: 2, Pinfu: 5 }).map(([k]) => k)).toEqual(["Pinfu", "Riichi", "Tanyao"]);
  });
});
