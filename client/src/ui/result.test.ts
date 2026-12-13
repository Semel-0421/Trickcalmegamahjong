import { expect, test, vi } from "vitest";
import { gameOver, handOverlay, verificationNote, yakuName } from "./result";
import type { AppState, HandResult } from "../state";
import { initialState } from "../state";
import { setAccount } from "../account";
import { setProgress, type FullProgress } from "../progression";
import type { GameResult } from "../protocol/GameResult";
import type { Yaku } from "../protocol/Yaku";
import yakuType from "../protocol/Yaku.ts?raw";

const win: HandResult = {
  event: { Win: {
    winner: 1, from: 2, win_tile: 0, hand: [0, 4, 8], melds: [], ura_indicators: [16],
    dealer: 0, honba: 1, deposits: 0, pao: [], deltas: [0, 1_234_500, -1_234_500, 0],
    scores_after: [25_000_000, 26_234_500, 23_765_500, 25_000_000],
    result: { yaku: [["Riichi", 1]], dora: 1, red: 0, ura: 1, honba_han: 1,
      han: 4, fu: 30, base: 1_920 },
  } },
  before: [0, 0, 0, 0],
  after: [0, 0, 0, 0],
};
const standings: GameResult = {
  final_scores: [22_000_000, 34_000_000, 20_000_000, 24_000_000],
  ranks: [3, 1, 4, 2], placement_points: [-16, 48, -40, 8], leftover_deposits: 1_000_000,
};

test("yaku_names_cover_all_variants", () => {
  const variants = [...yakuType.matchAll(/"([A-Za-z0-9]+)"/g)].map(match => match[1] as Yaku);
  expect(variants.length).toBeGreaterThan(50);
  variants.forEach(name => expect(yakuName(name)).toMatch(/[가-힣]/));
});

test("result_overlay_groups_header_hand_yaku_total_and_scores", () => {
  const overlay = handOverlay(win, initialState, vi.fn());
  expect(overlay.querySelector(".hand-result")?.getAttribute("role")).toBe("dialog");
  expect(overlay.querySelector(".result-header")?.textContent).toContain("론");
  expect(overlay.querySelector(".result-hand .winning-tile")).not.toBeNull();
  expect(overlay.querySelector(".yaku-lines")?.textContent).toContain("리치 1판");
  expect(overlay.querySelector(".result-total")?.textContent).toContain("4판 30부");
  expect(overlay.querySelector(".result-scores")?.tagName).toBe("TABLE");
});

test("win_overlay_shows_han_fu_points", () => {
  const next = vi.fn();
  const overlay = handOverlay(win, initialState, next);
  expect(overlay.textContent).toContain("론");
  expect(overlay.textContent).toContain("4판 30부");
  expect(overlay.textContent).toContain("1,234,500점");
  expect(overlay.querySelector(".winning-tile")).not.toBeNull();
  overlay.querySelector("button")!.click();
  expect(next).toHaveBeenCalledOnce();
});

test("score counting preserves unchanged cells, settles and stops when dismissed", () => {
  const frames: FrameRequestCallback[] = [];
  vi.stubGlobal("IntersectionObserver", undefined);
  vi.stubGlobal("requestAnimationFrame", (fn: FrameRequestCallback) => frames.push(fn));
  const root = document.createElement("div");
  document.body.append(root);
  try {
    root.append(handOverlay(win, initialState, vi.fn()));
    const scores = root.querySelector(".result-scores")!;
    const gain = scores.querySelector(".is-gain td:nth-child(2)")!;
    const final = scores.textContent;
    const unchanged = scores.querySelector("tbody tr td:nth-child(2)")!.firstChild;
    frames.shift()!(0);
    const zero = gain.firstChild;
    frames.shift()!(100);
    expect(gain.firstChild).toBe(zero);
    frames.shift()!(800);
    expect(gain.firstChild).toBe(zero);
    expect(gain.textContent).not.toBe("0");
    expect(scores.querySelector("tbody tr td:nth-child(2)")!.firstChild).toBe(unchanged);
    frames.shift()!(1300);
    expect(scores.textContent).toBe(final);
    expect(scores.classList.contains("is-settled")).toBe(true);
    root.replaceChildren(handOverlay(win, initialState, vi.fn()));
    frames.shift()!(1400);
    root.remove();
    frames.shift()!(1500);
    expect(frames).toHaveLength(0);
  } finally {
    root.remove();
    vi.unstubAllGlobals();
  }
});

test("deltas_from_server_event", () => {
  const result = handOverlay(win, initialState, vi.fn());
  expect(result.textContent).toContain("+1,234,500");
  expect(result.textContent).toContain("−1,234,500");
});

test("draw_overlay_lists_tenpai", () => {
  const draw: HandResult = { event: { Draw: {
    tenpai: [false, true, false, false], hands: [[], [12, 20], [], []],
    deltas: [-1_000_000, 3_000_000, -1_000_000, -1_000_000],
    scores_after: [24_000_000, 28_000_000, 24_000_000, 24_000_000],
  } }, after: [24_000_000, 28_000_000, 24_000_000, 24_000_000] };
  const result = handOverlay(draw, initialState, vi.fn());
  expect(result.textContent).toContain("유국");
  expect(result.querySelectorAll(".tenpai-hand .tile")).toHaveLength(2);
  expect(result.textContent).toContain("+3,000,000");
});

test("gameover_ranking_and_points", () => {
  const back = vi.fn();
  const state: AppState = { ...initialState, game: { result: standings, seedHex: "abcd" } };
  const result = gameOver(state, state.game!, back);
  const first = result.querySelector("tbody tr")!;
  expect(first.textContent).toContain("1위");
  expect(first.textContent).toContain("34,000,000");
  expect(first.textContent).toContain("+48.0");
  expect(first.textContent).toContain("+30");
  expect(result.textContent).toContain("abcd");
  result.querySelector("button")!.click();
  expect(back).toHaveBeenCalledOnce();
});

test("verification_note requires all matching reveals", () => {
  expect(verificationNote(initialState)).toBe("패산 검증: 일부 국 확인 불가");
  const known: AppState = { ...initialState, commits: { 0: "a", 1: "b" }, verification: { 0: "matched" } };
  expect(verificationNote(known)).toBe("패산 검증: 일부 국 확인 불가");
  expect(verificationNote({ ...known, verification: { 0: "matched", 1: "matched" } })).toBe("패산 검증: 모든 국 일치");
  expect(verificationNote({ ...known, verification: { 0: "matched", 1: "mismatch" } })).toContain("불일치");
});

test("reward box has a close button and sits after the standings table", async () => {
  setAccount({ nickname: "테스트", stats: { games: 0, firsts: 0, rank_sum: 0 } });
  const reward = {
    at_unix: 0, placement: 1, is_hanchan: true, all_human: true, prev_stage: 0, prev_rank_name: "초심", prev_points: 0,
    rank_delta: 5, new_stage: 0, new_rank_name: "초심", new_points: 5, promoted: false, demoted: false,
    gold_gained: 10, stickers_gained: 0, newly_unlocked: [],
  };
  setProgress({ rank_name: "초심", next_promo_points: 100, last_match_reward: reward } as unknown as FullProgress);
  const state: AppState = { ...initialState, game: { result: standings, seedHex: "abcd" } };
  const screen = gameOver(state, state.game!, vi.fn());
  const box = screen.querySelector<HTMLElement>(".game-over-rewards")!;
  expect(box.textContent).toContain("계정 등급 · 획득 보상");
  expect(screen.querySelector(".game-over-table")!.compareDocumentPosition(box) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  const close = box.querySelector<HTMLButtonElement>(".game-over-rewards-close")!;
  expect(close.getAttribute("aria-label")).toBe("보상 내역 닫기");
  close.click();
  expect(box.hidden).toBe(true);
  setAccount(null);
  setProgress(null);
});
