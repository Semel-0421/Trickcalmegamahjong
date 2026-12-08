import { call } from "../progression";

export type ProfileFilter = {
  opponents: "all" | "human";
  length: "all" | "tonpuu" | "hanchan";
  recent: number;
};

export type ProfileRates = {
  win: number | null; deal_in: number | null; riichi: number | null; call: number | null;
  tsumo: number | null; ron: number | null;
  win_riichi: number | null; win_dama: number | null; win_open: number | null;
  ron_riichi: number | null; ron_dama: number | null; ron_open: number | null;
  tsumo_riichi: number | null; tsumo_dama: number | null; tsumo_open: number | null;
  riichi_success: number | null; ippatsu: number | null; draw: number | null; dama: number | null;
};

export type ProfileStats = {
  nickname: string;
  title: string | null;
  rank: { rank_stage: number; rank_name: string; rank_points: number; next_promo_points: number | null };
  games: number;
  places: [number, number, number, number];
  avg_place: number | null;
  top2_rate: number | null;
  tobi_rate: number | null;
  rounds: number;
  rates: ProfileRates;
  avg_win_points: number | null;
  avg_deal_in_points: number | null;
  max_deal_in: number | null;
  max_renchan: number | null;
  avg_win_turn: number | null;
  han_buckets: Record<string, number>;
  yaku: Record<string, number>;
  recent_places: number[];
  top_apostle: string | null;
};

/** Resolves to "login-required" on 401; throws on any other failure. */
export async function fetchProfileStats(filter: ProfileFilter): Promise<ProfileStats | "login-required"> {
  const qs = new URLSearchParams({
    opponents: filter.opponents,
    length: filter.length,
    recent: String(filter.recent),
  });
  const res = await call(`/me/profile/stats?${qs}`);
  if (!res) throw new Error("profile stats: network error");
  if (res.status === 401) return "login-required";
  if (!res.ok) throw new Error(`profile stats: HTTP ${res.status}`);
  return (await res.json()) as ProfileStats;
}
