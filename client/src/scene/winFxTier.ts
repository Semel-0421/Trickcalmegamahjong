import type { WinResult } from "../protocol/WinResult";

/** Win-effect tiers of docs/design/27: t1 mangan, t2 haneman/baiman, t3 sanbaiman, t4 yakuman (counted or double). */
export type WinFxKey = "t1" | "t2" | "t3" | "t4";
export interface WinFxPlan {
  tier: WinFxKey;
  yakumanMultiple?: number;
  /** Only for t2: picks the haneman or baiman stamp sheet. */
  variant?: "haneman" | "baiman";
}

const ORDER: WinFxKey[] = ["t1", "t2", "t3", "t4"];

export function yakumanMultiple(result: WinResult): number {
  return result.yaku.reduce((sum, [, han]) => sum + Math.floor(han / 13), 0);
}

/** Reads the score result only; below mangan returns null. Honba han never counts. */
export function winFxPlan(r: WinResult): WinFxPlan | null {
  const multiple = yakumanMultiple(r);
  if (multiple > 0) return { tier: "t4", yakumanMultiple: multiple };
  const h = r.han - r.honba_han;
  if (h >= 13) return { tier: "t4" };
  if (h >= 11) return { tier: "t3" };
  if (h >= 8) return { tier: "t2", variant: "baiman" };
  if (h >= 6) return { tier: "t2", variant: "haneman" };
  if (h >= 5 || r.fu * 2 ** (h + 2) >= 2000) return { tier: "t1" };
  return null;
}

const rank = (p: WinFxPlan | null): number => (p ? ORDER.indexOf(p.tier) * 2 + (p.variant === "baiman" ? 1 : 0) : -1);

/** Index of the result that plays the effect: the highest tier, the first one on a tie. -1 when none reaches mangan. */
export function highestWinFx(results: WinResult[]): number {
  let best = -1;
  let bestRank = -1;
  results.forEach((r, i) => {
    const k = rank(winFxPlan(r));
    if (k > bestRank) { best = i; bestRank = k; }
  });
  return best;
}

export const WIN_FX_LABEL: Record<WinFxKey, string> = { t1: "満貫", t2: "跳満", t3: "三倍満", t4: "役満" };
export function winFxLabel(p: WinFxPlan): string {
  if (p.yakumanMultiple && p.yakumanMultiple > 1) return `${p.yakumanMultiple}배 역만`;
  return p.tier === "t2" && p.variant === "baiman" ? "倍満" : WIN_FX_LABEL[p.tier];
}
