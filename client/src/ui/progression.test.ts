import { afterEach, describe, expect, it, vi } from "vitest";
import { setAccount } from "../account";
import {
  applyCosmeticsToDocument, claimAchievements, getProgress, refreshProgress, setProgress,
  type AchievementState, type FullProgress, type ShopItem,
} from "../progression";
import { isSelectableApostle } from "./apostle";
import { accountDialog, accountPanel } from "./account";
import { openAchievementsDialog, openMissionsDialog, openShopDialog, openUnlockDialog } from "./progressionDialogs";
import { gameOver } from "./result";
import { initialState, type AppState } from "../state";
import type { GameResult } from "../protocol/GameResult";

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
  unlocked_apostles: ["미등록 사도"],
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
    const locked = { name: "미등록 사도", race: "요정", personality: "cool", role: "", desc: "" } as never;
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
    expect(panel.textContent).toContain("[사도 60/100pt]");
    expect(panel.textContent).toContain("350G");
    expect(panel.querySelector("[data-missions-menu]")).not.toBeNull();
    expect(panel.querySelector("[data-shop-menu]")).not.toBeNull();
    expect(panel.querySelector("[data-unlock-menu]")).not.toBeNull();

    const mDlg = openMissionsDialog();
    expect(mDlg.querySelectorAll(".mission-row")).toHaveLength(3);
    expect(mDlg.textContent).toContain("+30 골드");
    expect(mDlg.textContent).toContain("오늘 첫 1위 보너스");
    expect(mDlg.textContent).toContain("대기 — 대국 1위 시 자동 지급");
    expect(mDlg.querySelector<HTMLButtonElement>("[data-claim]")?.disabled).toBe(false);

    const sDlg = openShopDialog();
    expect(sDlg.querySelectorAll(".shop-tab")).toHaveLength(3);
    expect(sDlg.textContent).toContain("황금 골디 패 뒷면");

    const uDlg = openUnlockDialog();
    expect(uDlg.textContent).toContain("로니");
    expect(uDlg.querySelector('[data-unlock="로니"]')).not.toBeNull();
  });

  it("formats lobby HUD rank points for normal stages and top rank (교주)", async () => {
    const sado: FullProgress = { ...sampleProgress(), rank_name: "사도", rank_points: 30, next_promo_points: 100 };
    vi.stubGlobal("fetch", vi.fn(async (url: string) => {
      if (url === "/me/progress") return new Response(JSON.stringify(sado), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: [] }), { status: 200 });
      if (url === "/auth/providers") return new Response(JSON.stringify({ google: false, kakao: false }), { status: 200 });
      return new Response(null, { status: 204 });
    }));
    setAccount({ nickname: "교주님", stats: { games: 1, firsts: 1, rank_sum: 1 } });
    setProgress(sado);

    const panel = accountPanel();
    document.body.append(panel);
    expect(panel.textContent).toContain("[사도 30/100pt]");

    const topRank: FullProgress = { ...sampleProgress(), rank_stage: 14, rank_name: "교주 九段", rank_points: 280, next_promo_points: null };
    setProgress(topRank);
    expect(panel.textContent).toContain("[교주 九段 280pt]");
  });

  it("renders account dialog rank progress bar and collapsible rank rules with deltas", () => {
    const account = { nickname: "교주님", stats: { games: 5, firsts: 2, rank_sum: 9 } };
    setAccount(account);
    setProgress({ ...sampleProgress(), rank_stage: 1, rank_name: "이품사도", rank_points: 130, next_promo_points: 200 });

    const dlg = accountDialog(account);
    document.body.append(dlg);
    const rankBox = dlg.querySelector<HTMLElement>(".account-rank-box")!;
    expect(rankBox.hidden).toBe(false);
    expect(rankBox.textContent).toContain("이품사도 · 130 / 200 pt (승급까지 70pt)");
    expect(rankBox.querySelector<HTMLElement>(".rank-progress-fill")?.style.width).toBe("65%");

    const details = rankBox.querySelector<HTMLDetailsElement>(".rank-rules-details")!;
    expect(details).not.toBeNull();
    expect(details.textContent).toContain("사도(0→100)");
    expect(details.textContent).toContain("교주(250→500)");
    expect(details.textContent).toContain("교주 九段(250~)");
    expect(details.textContent).toContain("+50 / +25 / 0 / 0pt");
    expect(details.textContent).toContain("+68 / +38 / 0 / -23pt");
    expect(details.textContent).toContain("+30 / +10 / -10 / -30pt");
    expect(details.textContent).toContain("+45 / +15 / -15 / -45pt");
  });

  it("shows daily mission per-row +30 골드 and claimed first-win sticker status", async () => {
    const prog: FullProgress = { ...sampleProgress(), first_win_sticker_claimed: true };
    vi.stubGlobal("fetch", vi.fn(async (url: string) => {
      if (url === "/me/progress") return new Response(JSON.stringify(prog), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: [] }), { status: 200 });
      return new Response(null, { status: 204 });
    }));
    setProgress(prog);
    const dlg = openMissionsDialog();
    expect(dlg.querySelectorAll(".mission-reward")).toHaveLength(3);
    expect(dlg.textContent).toContain("+30 골드");
    expect(dlg.textContent).toContain("오늘 첫 1위 보너스");
    expect(dlg.textContent).toContain("달성 완료");
  });

  it("renders post-match rank transition, promotion, gold, and first-win sticker in gameOver", async () => {
    const standings: GameResult = {
      final_scores: [34_000_000, 24_000_000, 22_000_000, 20_000_000],
      ranks: [1, 2, 3, 4],
      placement_points: [48, 8, -16, -40],
      leftover_deposits: 0,
    };
    const state: AppState = { ...initialState, game: { result: standings, seedHex: "1234" } };

    const normalProg: FullProgress = {
      ...sampleProgress(),
      rank_stage: 0,
      rank_name: "사도",
      rank_points: 60,
      next_promo_points: 100,
      last_match_reward: {
        at_unix: 1_700_000_000,
        placement: 1,
        is_hanchan: false,
        all_human: true,
        prev_stage: 0,
        prev_rank_name: "사도",
        prev_points: 30,
        rank_delta: 30,
        new_stage: 0,
        new_rank_name: "사도",
        new_points: 60,
        promoted: false,
        demoted: false,
        gold_gained: 100,
        stickers_gained: 1,
        newly_unlocked: ["로니"],
      },
    };
    const promotedProg: FullProgress = {
      ...normalProg,
      rank_stage: 1,
      rank_name: "이품사도",
      rank_points: 100,
      next_promo_points: 200,
      last_match_reward: {
        ...normalProg.last_match_reward!,
        prev_stage: 0,
        prev_rank_name: "사도",
        prev_points: 85,
        rank_delta: 30,
        new_stage: 1,
        new_rank_name: "이품사도",
        new_points: 100,
        promoted: true,
      },
    };

    let currentProg = normalProg;
    vi.stubGlobal("fetch", vi.fn(async (url: string) => {
      if (url === "/me/progress") return new Response(JSON.stringify(currentProg), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: [] }), { status: 200 });
      return new Response(null, { status: 204 });
    }));

    setAccount({ nickname: "교주님", stats: { games: 2, firsts: 1, rank_sum: 3 } });
    setProgress(normalProg);

    const screen1 = gameOver(state, state.game!, vi.fn());
    const rewards1 = screen1.querySelector(".game-over-rewards")!;
    expect(rewards1).not.toBeNull();
    expect(rewards1.textContent).toContain("사도 30pt → 60pt (+30pt) / 100pt");
    expect(rewards1.textContent).toContain("+100 골드");
    expect(rewards1.textContent).toContain("+1 크레페 칭찬스티커 (오늘 첫 1위 보너스!)");
    expect(rewards1.textContent).toContain("사도 해금 달성: 로니");

    currentProg = promotedProg;
    setProgress(null);
    const screen2 = gameOver(state, state.game!, vi.fn());
    await new Promise(resolve => setTimeout(resolve, 0));
    const rewards2 = screen2.querySelector(".game-over-rewards")!;
    expect(rewards2.textContent).toContain("승급! 사도 → 이품사도 (100pt 시작)");
  });

  it("renders 업적 button badge, achievement list/bars, and claims rewards", async () => {
    const sampleAchievements = (): AchievementState[] => [
      { id: "Q1", name: "볼따구 인사", meme: "볼을 잡아당겨 보자", description: "대국 1판 완주", count: 1, target: 1, reward_gold: 50, reward_stickers: 0, unlocked: true, claimed: true },
      { id: "Q2", name: "크레페의 부름", meme: "칭찬스티커 주세요!", description: "화료 5회", count: 2, target: 5, reward_gold: 100, reward_stickers: 1, unlocked: false, claimed: false },
      { id: "Q3", name: "교주님의 첫 리치", meme: "리치 선언!", description: "리치 1회", count: 1, target: 1, reward_gold: 80, reward_stickers: 1, unlocked: true, claimed: false },
    ];
    let currentProg: FullProgress = { ...sampleProgress(), achievements: sampleAchievements() };

    const fetchMock = vi.fn(async (url: string, init?: RequestInit) => {
      if (url === "/me/progress") return new Response(JSON.stringify(currentProg), { status: 200 });
      if (url === "/shop") return new Response(JSON.stringify({ items: [] }), { status: 200 });
      if (url === "/auth/providers") return new Response(JSON.stringify({ google: false, kakao: false }), { status: 200 });
      if (url === "/me/achievements/claim" && init?.method === "POST") {
        currentProg = {
          ...currentProg,
          gold: currentProg.gold + 80,
          stickers: currentProg.stickers + 1,
          achievements: currentProg.achievements!.map(a => (a.id === "Q3" ? { ...a, claimed: true } : a)),
        };
        return new Response(JSON.stringify({ claimed_count: 1, gold_gained: 80, stickers_gained: 1 }), { status: 200 });
      }
      return new Response(null, { status: 204 });
    });
    vi.stubGlobal("fetch", fetchMock);

    setAccount({ nickname: "교주님", stats: { games: 3, firsts: 1, rank_sum: 6 } });
    setProgress(currentProg);

    const panel = accountPanel();
    document.body.append(panel);
    const achBtn = panel.querySelector<HTMLButtonElement>("[data-achievements-menu]")!;
    expect(achBtn).not.toBeNull();
    expect(achBtn.textContent).toContain("업적");
    expect(achBtn.querySelector(".account-badge")?.textContent).toBe("1");

    const dlg = openAchievementsDialog();
    expect(dlg.querySelector("h2")?.textContent).toContain("업적 (2/3)");
    const rows = dlg.querySelectorAll<HTMLElement>(".achievement-row");
    expect(rows).toHaveLength(3);
    // Claimable first (Q3), then in-progress (Q2), then claimed (Q1)
    expect(rows[0].dataset.achId).toBe("Q3");
    expect(rows[1].dataset.achId).toBe("Q2");
    expect(rows[2].dataset.achId).toBe("Q1");
    expect(rows[1].querySelector<HTMLElement>(".achievement-bar-fill")?.style.width).toBe("40%");

    const claimBtn = dlg.querySelector<HTMLButtonElement>("[data-claim-achievements]")!;
    expect(claimBtn.disabled).toBe(false);
    claimBtn.click();
    await new Promise(resolve => setTimeout(resolve, 0));
    await new Promise(resolve => setTimeout(resolve, 0));

    expect(fetchMock).toHaveBeenCalledWith("/me/achievements/claim", expect.objectContaining({ method: "POST" }));
    expect(dlg.querySelector('[role="status"]')?.textContent).toContain("+80 골드, +1 스티커");
    expect(dlg.querySelector<HTMLButtonElement>("[data-claim-achievements]")?.disabled).toBe(true);
    expect(panel.querySelector("[data-achievements-menu] .account-badge")).toBeNull();

    // Direct store helper also handles error gracefully
    vi.stubGlobal("fetch", vi.fn(async () => new Response(null, { status: 500 })));
    expect(await claimAchievements()).toBeNull();
  });
});
