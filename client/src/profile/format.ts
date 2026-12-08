import type { Yaku } from "../protocol/Yaku";
import { yakuName } from "../overlay/winScreen";

const DASH = "—";

export function fmtRate(v: number | null): string {
  return v === null ? DASH : `${(v * 100).toFixed(2)}%`;
}

export function fmtAvg(v: number | null, digits = 2): string {
  return v === null ? DASH : v.toFixed(digits);
}

export function fmtInt(v: number | null): string {
  return v === null ? DASH : v.toLocaleString("en-US");
}

export const HAN_BUCKET_ORDER: readonly string[] = [
  "1", "2", "3", "4", "mangan", "haneman", "baiman", "sanbaiman", "han13", "yakuman", "double_yakuman",
];

export const HAN_BUCKET_LABELS: Record<string, string> = {
  "1": "1판", "2": "2판", "3": "3판", "4": "4판",
  mangan: "만관", haneman: "하네만", baiman: "배만", sanbaiman: "삼배만",
  han13: "13판 이상", yakuman: "역만", double_yakuman: "더블 역만",
};

const EXTRA_LABELS: Record<string, string> = { dora: "도라", ura: "뒷도라", red: "적도라" };

export function yakuLabel(key: string): string {
  return EXTRA_LABELS[key] ?? yakuName(key as Yaku) ?? key;
}

export function sortedYaku(yaku: Record<string, number>): [string, number][] {
  return Object.entries(yaku).sort(
    (a, b) => b[1] - a[1] || yakuLabel(a[0]).localeCompare(yakuLabel(b[0]), "ko"),
  );
}
