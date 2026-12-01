import { beforeEach, describe, expect, it } from "vitest";
import type { GameResult } from "./protocol/GameResult";
import type { RoomInfo } from "./protocol/RoomInfo";
import type { HandResult } from "./state";
import { emptyStats, loadStats, recordGame, recordHand, STATS_KEY, summarize } from "./stats";

function memory() {
  const data = new Map<string, string>();
  return {
    getItem: (k: string) => data.get(k) ?? null,
    setItem: (k: string, v: string) => { data.set(k, v); },
    removeItem: (k: string) => { data.delete(k); },
  };
}
const win = (winner: number, from: number | null, yaku: string[]): HandResult => ({
  event: { Win: { winner, from, result: { yaku: yaku.map(y => [y, 1]) } } },
  after: [0, 0, 0, 0],
} as unknown as HandResult);
const game = (ranks: number[]): GameResult => ({ ranks } as unknown as GameResult);
const room = { seats: [{ apostle: "A" }, { apostle: "B" }, {}, {}] } as unknown as RoomInfo;

describe("stats", () => {
  let store: ReturnType<typeof memory>;
  beforeEach(() => { store = memory(); });

  it("is empty with no storage or bad data", () => {
    expect(loadStats(undefined)).toEqual(emptyStats());
    store.setItem(STATS_KEY, "{bad");
    expect(loadStats(store)).toEqual(emptyStats());
    expect(summarize(emptyStats())).toMatchObject({ games: 0, avgPlacement: null, winRate: null, dealInRate: null });
  });

  it("counts wins, deal-ins and yaku for the local seat only", () => {
    recordHand(win(0, null, ["Riichi", "Tanyao"]), 0, store);
    recordHand(win(1, 0, ["Riichi"]), 0, store);
    recordHand(win(2, 1, ["Pinfu"]), 0, store);
    recordHand(win(0, 2, ["Riichi"]), 0, store);
    const s = summarize(loadStats(store));
    expect(s.hands).toBe(4);
    expect(s.winRate).toBe(0.5);
    expect(s.dealInRate).toBe(0.25);
    expect(s.topYaku[0]).toEqual({ name: "Riichi", count: 2 });
  });

  it("does not count the same hand or game twice", () => {
    const hand = win(0, null, ["Riichi"]);
    expect(recordHand(hand, 0, store)).toBe(true);
    expect(recordHand(hand, 0, store)).toBe(false);
    const result = game([1, 2, 3, 4]);
    expect(recordGame(result, 0, room, store)).toBe(true);
    expect(recordGame(result, 0, room, store)).toBe(false);
    expect(loadStats(store)).toMatchObject({ hands: 1, wins: 1, games: 1 });
  });

  it("summarizes placement and per-apostle first-place rate", () => {
    recordGame(game([1, 2, 3, 4]), 0, room, store);
    recordGame(game([3, 1, 2, 4]), 0, room, store);
    recordGame(game([2, 1, 3, 4]), 1, room, store);
    const s = summarize(loadStats(store));
    expect(s.avgPlacement).toBeCloseTo(5 / 3);
    expect(s.apostles).toEqual([{ name: "A", games: 2, firstRate: 0.5 }, { name: "B", games: 1, firstRate: 1 }]);
  });
});
