import type { WinResult } from "../protocol/WinResult";

export type WinTier = 1 | 2 | 3 | 4 | 5;

export const drawTier: WinTier = 1;

export function winTier(r: WinResult): WinTier {
  if (r.yaku.some(([, han]) => han >= 13)) return 5;
  const h = r.han - r.honba_han;
  if (h >= 11) return 4;
  if (h >= 6) return 3;
  const b = r.fu * 2 ** (h + 2);
  if (h >= 5 || b >= 2000) return 2;
  return 1;
}
