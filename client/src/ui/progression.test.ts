import { afterEach, describe, expect, it, vi } from "vitest";
import { setAccount } from "../account";
import {
  applyCosmeticsToDocument, getProgress, refreshProgress, setProgress,
  type FullProgress, type ShopItem,
} from "../progression";
import { isSelectableApostle } from "./apostle";
import { accountPanel } from "./account";
import { openMissionsDialog, openShopDialog, openUnlockDialog } from "./progressionDialogs";

const sampleProgress = (): FullProgress => ({
  rank_stage: 0,
  rank_name: "사도",
  rank_points: 60,
  next_promo_points: 100,
  gold: 350,
  stickers: 4,
  day_kst: "2026-12-01",
  bot_games_rewarded_today: 2,
  bot_daily_game_cap: 10,
  daily_missions: [
    { id: "play_game", label: "대국 1판 완주", count: 1, target: 1, claimed: false },
    { id: "win_hand", label: "화료 1회", count: 1, target: 1, claimed: false },
    { id: "ability_or_riichi", label: "능력 또는 리치 1회 사용", count: 1, target: 1, claimed: false },
  ],
  daily_bonus_claimed: false,
  unlocked_apostles: ["네르"],
  quests: [
    { apostle: "네르", grade: 3, difficulty: "★", description: "쯔모로 화료 누적 1회", count: 1, target: 1, sticker_price: 3, unlocked: true },
    { apostle: "로니", grade: 3, difficulty: "★", description: "점수 1위에게서 론 누적 1회", count: 0, target: 1, sticker_price: 3, unlocked: false },
  ],
  inventory: ["back_gold_coin"],
  equipped: { tile_back: "back_gold_coin", table_mat: null, title: null },
});

const sampleShop = (): ShopItem[] => [
  { id: "back_gold_coin", slot: "tile_back", name: "황금 골디 패 뒷면", currency: "gold", price: 300, value: "#c9962c", owned: true, equipped: true },
  { id: "mat_worldtree", slot: "table_mat", name: "세계수 숲 매트", currency: "gold", price: 400, value: "#1b4d3a", owned: false, equipped: false },
  { id: "title_cheek_pinch", slot: "title", name: "볼따구 수집가", currency: "gold", price: 200, value: "볼따구 수집가", owned: false, equipped: false },
];

afterEach(() => {
  setAccount(null);
  setProgress(null);
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

describe("outside-match progression UI (Plan 25)", () => {
  it("allows selecting unlocked unimplemented apostles and applies cosmetic CSS vars", () => {
    const locked = { name: "네르", race: "요정", personality: "cool", role: "", desc: "" } as never;
    expect(isSelectableApostle(locked)).toBe(false);

    const prog = sampleProgress();
    const shop = sampleShop();
    setProgress(prog);
    applyCosmeticsToDocument(prog, shop);

    expect(isSelectableApostle(locked)).toBe(true);
    expect(document.documentElement.style.getPropertyValue("--cosmetic-tile-back")).toBe("#c9962c");
  });

  it("renders rank, balances and missions/shop/unlock dialogs when logged in", async () => {
    const prog = sampleProgress();
    const shop = sampleShop();
    vi.stubGlobal("fetch", vi.fn(async (url: string) => {
      if (url === "/me/progress") return new Response(JSON.stringify(prog), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: shop }), { status: 200 });
      if (url === "/auth/providers") return new Response(JSON.stringify({ google: true, kakao: true }), { status: 200 });
      return new Response(null, { status: 204 });
    }));

    setAccount({ nickname: "교주님", stats: { games: 3, firsts: 1, rank_sum: 6 } });
    await refreshProgress();
    expect(getProgress()?.rank_name).toBe("사도");

    const panel = accountPanel();
    document.body.append(panel);
    expect(panel.textContent).toContain("[사도]");
    expect(panel.textContent).toContain("350G");
    expect(panel.querySelector("[data-missions-menu]")).not.toBeNull();
    expect(panel.querySelector("[data-shop-menu]")).not.toBeNull();
    expect(panel.querySelector("[data-unlock-menu]")).not.toBeNull();

    const mDlg = openMissionsDialog();
    expect(mDlg.querySelectorAll(".mission-row")).toHaveLength(3);
    expect(mDlg.querySelector<HTMLButtonElement>("[data-claim]")?.disabled).toBe(false);

    const sDlg = openShopDialog();
    expect(sDlg.querySelectorAll(".shop-tab")).toHaveLength(3);
    expect(sDlg.textContent).toContain("황금 골디 패 뒷면");

    const uDlg = openUnlockDialog();
    expect(uDlg.textContent).toContain("로니");
    expect(uDlg.querySelector('[data-unlock="로니"]')).not.toBeNull();
  });
});
