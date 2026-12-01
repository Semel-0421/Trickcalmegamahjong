import type { GameResult } from "./protocol/GameResult";
import type { RoomInfo } from "./protocol/RoomInfo";
import type { Seat } from "./protocol/Seat";
import type { HandResult } from "./state";

/** Local play statistics, kept per browser. Nothing leaves the device. */
export const STATS_KEY = "trickcal.stats";

export type ApostleStat = { games: number; firsts: number };
export type Stats = {
  hands: number; wins: number; dealIns: number;
  yaku: Record<string, number>;
  games: number; placementSum: number;
  apostles: Record<string, ApostleStat>;
};

export const emptyStats = (): Stats => ({
  hands: 0, wins: 0, dealIns: 0, yaku: {}, games: 0, placementSum: 0, apostles: {},
});

type Store = Pick<Storage, "getItem" | "setItem" | "removeItem">;

function safeStorage(): Store | undefined {
  try {
    return globalThis.localStorage;
  } catch {
    return undefined;
  }
}

const count = (value: unknown): number => (typeof value === "number" && Number.isFinite(value) && value >= 0 ? Math.floor(value) : 0);

export function loadStats(storage: Pick<Storage, "getItem"> | undefined = safeStorage()): Stats {
  try {
    const raw = storage?.getItem(STATS_KEY);
    if (!raw) return emptyStats();
    const parsed = JSON.parse(raw) as Partial<Record<keyof Stats, unknown>>;
    const stats = emptyStats();
    stats.hands = count(parsed.hands);
    stats.wins = count(parsed.wins);
    stats.dealIns = count(parsed.dealIns);
    stats.games = count(parsed.games);
    stats.placementSum = count(parsed.placementSum);
    if (parsed.yaku && typeof parsed.yaku === "object") {
      for (const [name, n] of Object.entries(parsed.yaku)) if (count(n) > 0) stats.yaku[name] = count(n);
    }
    if (parsed.apostles && typeof parsed.apostles === "object") {
      for (const [name, value] of Object.entries(parsed.apostles as Record<string, Partial<ApostleStat>>)) {
        if (value && count(value.games) > 0) stats.apostles[name] = { games: count(value.games), firsts: count(value.firsts) };
      }
    }
    return stats;
  } catch {
    return emptyStats();
  }
}

function save(stats: Stats, storage: Pick<Storage, "setItem"> | undefined): void {
  try {
    storage?.setItem(STATS_KEY, JSON.stringify(stats));
  } catch {
    // private mode or blocked storage: statistics are simply not kept
  }
}

export function clearStats(storage: Pick<Storage, "removeItem"> | undefined = safeStorage()): void {
  try {
    storage?.removeItem(STATS_KEY);
  } catch {
    // ignore
  }
}

// Each hand/game result object is counted once, however often the state is redrawn or replayed.
const seenHands = new WeakSet<object>();
const seenGames = new WeakSet<object>();

/** Count one finished hand for the local seat. Returns false when it was already counted. */
export function recordHand(
  result: HandResult, seat: Seat | undefined, storage: Store | undefined = safeStorage(),
): boolean {
  if (seat === undefined || seenHands.has(result)) return false;
  seenHands.add(result);
  const stats = loadStats(storage);
  stats.hands++;
  const event = result.event;
  if ("Win" in event) {
    const win = event.Win;
    if (win.winner === seat) {
      stats.wins++;
      for (const [name] of win.result.yaku) stats.yaku[name] = (stats.yaku[name] ?? 0) + 1;
    } else if (win.from === seat) {
      stats.dealIns++;
    }
  }
  save(stats, storage);
  return true;
}

/** Count one finished game for the local seat. Returns false when it was already counted. */
export function recordGame(
  result: GameResult, seat: Seat | undefined, room: RoomInfo | undefined, storage: Store | undefined = safeStorage(),
): boolean {
  if (seat === undefined || seenGames.has(result)) return false;
  seenGames.add(result);
  const stats = loadStats(storage);
  const rank = result.ranks[seat];
  stats.games++;
  stats.placementSum += rank;
  const apostle = room?.seats[seat]?.apostle;
  if (apostle) {
    const entry = stats.apostles[apostle] ?? { games: 0, firsts: 0 };
    entry.games++;
    if (rank === 1) entry.firsts++;
    stats.apostles[apostle] = entry;
  }
  save(stats, storage);
  return true;
}

export type StatsSummary = {
  games: number; avgPlacement: number | null; winRate: number | null; dealInRate: number | null; hands: number;
  topYaku: Array<{ name: string; count: number }>;
  apostles: Array<{ name: string; games: number; firstRate: number }>;
};

export function summarize(stats: Stats): StatsSummary {
  return {
    games: stats.games, hands: stats.hands,
    avgPlacement: stats.games ? stats.placementSum / stats.games : null,
    winRate: stats.hands ? stats.wins / stats.hands : null,
    dealInRate: stats.hands ? stats.dealIns / stats.hands : null,
    topYaku: Object.entries(stats.yaku)
      .map(([name, n]) => ({ name, count: n }))
      .sort((a, b) => b.count - a.count || a.name.localeCompare(b.name)).slice(0, 5),
    apostles: Object.entries(stats.apostles)
      .map(([name, a]) => ({ name, games: a.games, firstRate: a.firsts / a.games }))
      .sort((a, b) => b.games - a.games || a.name.localeCompare(b.name)),
  };
}
