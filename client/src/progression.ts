/** Outside-match progression client store (Plan 25): rank, currencies, daily missions, unlocks, shop & cosmetics. */

export type CosmeticSlot = "tile_back" | "table_mat" | "title";
export type Currency = "gold" | "stickers";

export type DailyMissionState = {
  id: string;
  label: string;
  count: number;
  target: number;
  claimed: boolean;
};

export type ApostleQuestState = {
  apostle: string;
  grade: number;
  difficulty: string;
  description: string;
  count: number;
  target: number;
  sticker_price: number;
  unlocked: boolean;
};

export type AchievementState = {
  id: string;           // "Q1" .. "Q30"
  name: string;
  meme: string;
  description: string;
  count: number;
  target: number;
  reward_gold: number;
  reward_stickers: number;
  unlocked: boolean;
  claimed: boolean;
};

export type Equipped = {
  tile_back: string | null;
  table_mat: string | null;
  title: string | null;
};

export type RankStageRule = {
  id: number;
  name: string;
  promo_points: number | null;
  start_points: number;
  bot_allowed: boolean;
  demote_allowed: boolean;
  deltas_tonpu?: [number, number, number, number];
  deltas_hanchan?: [number, number, number, number];
};

export type RankRules = {
  stages: RankStageRule[];
  deltas_tonpu: [number, number, number, number];
  deltas_hanchan: [number, number, number, number];
};

export type LastMatchReward = {
  at_unix: number;
  placement: number; // 1..4
  is_hanchan: boolean;
  all_human: boolean;
  prev_stage: number;
  prev_rank_name: string;
  prev_points: number;
  rank_delta: number;
  new_stage: number;
  new_rank_name: string;
  new_points: number;
  promoted: boolean;
  demoted: boolean;
  gold_gained: number;
  stickers_gained: number;
  newly_unlocked: string[];
};

export const DEFAULT_RANK_RULES: RankRules = {
  stages: [
    { id: 0, name: "사도", start_points: 0, promo_points: 100, bot_allowed: true, demote_allowed: false, deltas_tonpu: [50, 25, 0, 0], deltas_hanchan: [75, 38, 0, 0] },
    { id: 1, name: "이품사도", start_points: 100, promo_points: 200, bot_allowed: false, demote_allowed: true, deltas_tonpu: [45, 25, 0, -15], deltas_hanchan: [68, 38, 0, -23] },
    { id: 2, name: "삼품사도", start_points: 150, promo_points: 300, bot_allowed: false, demote_allowed: true, deltas_tonpu: [40, 20, -5, -20], deltas_hanchan: [60, 30, -8, -30] },
    { id: 3, name: "사제", start_points: 200, promo_points: 400, bot_allowed: false, demote_allowed: true },
    { id: 4, name: "사제장", start_points: 250, promo_points: 500, bot_allowed: false, demote_allowed: true },
    { id: 5, name: "교주", start_points: 250, promo_points: 500, bot_allowed: false, demote_allowed: true },
    ...Array.from("一二三四五六七八九", (digit, index) => ({
      id: index + 6, name: `교주 ${digit}段`, start_points: 250,
      promo_points: index < 8 ? 500 : null, bot_allowed: false, demote_allowed: true,
    })),
  ],
  deltas_tonpu: [30, 10, -10, -30],
  deltas_hanchan: [45, 15, -15, -45],
};

export type FullProgress = {
  rank_stage: number;
  rank_name: string;
  rank_points: number;
  next_promo_points: number | null;
  gold: number;
  stickers: number;
  day_kst: string;
  bot_games_rewarded_today: number;
  bot_daily_game_cap: number;
  daily_missions: DailyMissionState[];
  daily_bonus_claimed: boolean;
  first_win_sticker_claimed?: boolean;
  rank_rules?: RankRules;
  last_match_reward?: LastMatchReward | null;
  unlocked_apostles: string[];
  quests: ApostleQuestState[];
  achievements?: AchievementState[];
  inventory: string[];
  equipped: Equipped;
};

export type ShopItem = {
  id: string;
  slot: CosmeticSlot;
  name: string;
  currency: Currency;
  price: number;
  value: string;
  owned: boolean;
  equipped: boolean;
};

export type ClaimResult = {
  missions_claimed: number;
  bonus_claimed: boolean;
  gold_gained: number;
  stickers_gained: number;
};

export type AchievementClaimResult = {
  claimed_count: number;
  gold_gained: number;
  stickers_gained: number;
};

const TIMEOUT_MS = 4000;
let current: FullProgress | null = null;
let shopCache: ShopItem[] = [];
const listeners = new Set<(p: FullProgress | null) => void>();

export async function call(path: string, init: RequestInit = {}): Promise<Response | null> {
  try {
    return await fetch(path, { credentials: "same-origin", signal: AbortSignal.timeout(TIMEOUT_MS), ...init });
  } catch {
    return null;
  }
}

const post = (path: string, body?: unknown) =>
  call(
    path,
    body === undefined
      ? { method: "POST" }
      : { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) },
  );

export const getProgress = (): FullProgress | null => current;
export const getShopItems = (): ShopItem[] => shopCache;

export function isApostleUnlocked(name: string): boolean {
  return current?.unlocked_apostles.includes(name) ?? false;
}

export function setProgress(progress: FullProgress | null): void {
  current = progress;
  applyCosmeticsToDocument(progress, shopCache);
  for (const fn of [...listeners]) fn(progress);
}

export function subscribeProgress(fn: (p: FullProgress | null) => void): () => void {
  listeners.add(fn);
  return () => { listeners.delete(fn); };
}

export async function fetchProgress(): Promise<FullProgress | null> {
  const res = await call("/me/progress");
  if (!res?.ok) return null;
  try {
    return (await res.json()) as FullProgress;
  } catch {
    return null;
  }
}

export async function fetchShop(): Promise<ShopItem[]> {
  const res = await call("/shop");
  if (!res?.ok) return [];
  try {
    const body = (await res.json()) as { items?: ShopItem[] };
    shopCache = Array.isArray(body.items) ? body.items : [];
    applyCosmeticsToDocument(current, shopCache);
    return shopCache;
  } catch {
    return [];
  }
}

export async function refreshProgress(): Promise<FullProgress | null> {
  const [prog] = await Promise.all([fetchProgress(), fetchShop()]);
  setProgress(prog);
  return prog;
}

export async function claimMissions(): Promise<ClaimResult | null> {
  const res = await post("/me/missions/claim");
  if (!res?.ok) return null;
  const result = (await res.json()) as ClaimResult;
  await refreshProgress();
  return result;
}

export async function claimAchievements(): Promise<AchievementClaimResult | null> {
  const res = await post("/me/achievements/claim");
  if (!res?.ok) return null;
  const result = (await res.json()) as AchievementClaimResult;
  await refreshProgress();
  return result;
}

export async function unlockApostleWithStickers(apostle: string): Promise<{ ok: boolean; status: number }> {
  const res = await post("/me/apostles/unlock", { apostle });
  if (!res) return { ok: false, status: 0 };
  if (res.ok) await refreshProgress();
  return { ok: res.ok, status: res.status };
}

export async function buyShopItem(itemId: string): Promise<{ ok: boolean; status: number }> {
  const res = await post("/shop/buy", { item_id: itemId });
  if (!res) return { ok: false, status: 0 };
  if (res.ok) await refreshProgress();
  return { ok: res.ok, status: res.status };
}

export async function equipCosmetic(slot: CosmeticSlot, itemId: string | null): Promise<boolean> {
  const res = await post("/me/equip", { slot, item_id: itemId });
  if (!res?.ok) return false;
  await refreshProgress();
  return true;
}

export type ResolvedCosmetics = {
  tileBack: string | null;
  tableMat: string | null;
  title: string | null;
};

const DEFAULT_COSMETIC_VALUES: Record<string, string> = {
  back_gold_coin: "#c9962c",
  back_royal_plum: "#6b3a6e",
  back_forest_moss: "#2f6b4f",
  back_crepe_pink: "#c85b7a",
  mat_worldtree: "#1b4d3a",
  mat_midnight: "#1b2b4a",
  mat_crimson: "#59202b",
  mat_crepe_cream: "#4a3b2c",
  title_cheek_pinch: "볼따구 수집가",
  title_riichi_lover: "리치 애호가",
  title_worldtree_guard: "세계수 수호자",
  title_crepe_favorite: "크레페의 애제자",
  title_elias_master: "엘리아스 대마작사",
};

function resolveCosmeticValue(id: string | null | undefined, byId: Map<string, ShopItem>): string | null {
  if (!id) return null;
  return byId.get(id)?.value ?? DEFAULT_COSMETIC_VALUES[id] ?? null;
}

/** Resolves equipped cosmetic item IDs to concrete colors/title strings using shop items or built-in defaults. */
export function resolveCosmetics(progress: FullProgress | null, shop: ShopItem[] = shopCache): ResolvedCosmetics {
  if (!progress?.equipped) return { tileBack: null, tableMat: null, title: null };
  const byId = new Map(shop.map(item => [item.id, item]));
  return {
    tileBack: resolveCosmeticValue(progress.equipped.tile_back, byId),
    tableMat: resolveCosmeticValue(progress.equipped.table_mat, byId),
    title: resolveCosmeticValue(progress.equipped.title, byId),
  };
}

/** Returns the currently equipped cosmetic values (colors/title), falling back to default shop IDs before `/shop` loads. */
export function getEquippedCosmetics(): ResolvedCosmetics {
  return resolveCosmetics(current, shopCache);
}

/** Applies equipped cosmetic CSS custom properties & title dataset onto the document root. */
export function applyCosmeticsToDocument(progress: FullProgress | null, shop: ShopItem[]): void {
  const root = document.documentElement;
  const { tileBack, tableMat, title } = resolveCosmetics(progress, shop);

  if (tileBack) root.style.setProperty("--cosmetic-tile-back", tileBack);
  else root.style.removeProperty("--cosmetic-tile-back");

  if (tableMat) root.style.setProperty("--cosmetic-table-mat", tableMat);
  else root.style.removeProperty("--cosmetic-table-mat");

  if (title) root.dataset.equippedTitle = title;
  else delete root.dataset.equippedTitle;
}
