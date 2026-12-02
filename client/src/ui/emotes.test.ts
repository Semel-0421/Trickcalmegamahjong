import { readFileSync } from "node:fs";
import { afterEach, expect, test, vi } from "vitest";
import type { PlayerView } from "../protocol/PlayerView";
import { initialState, reduce } from "../state";
import { EMOTES, EMOTE_BUBBLE_MS, isEmotesMuted, resetEmotes, setEmotesMuted } from "./emotes";
import { resetStage, tableScreen } from "./table";

function baseView(): PlayerView {
  return {
    seat: 0,
    dealer: 0,
    my_hand: [0, 4, 8],
    my_draw: 12,
    others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []],
    riichi: [false, false, false, false],
    rivers: [[], [], [], []],
    scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    dora_indicators: [31],
    round: [27, 1],
    deposits: 0,
    honba: 0,
    wall_remaining: 52,
    wall_break: { seat: 0, stacks: 7 },
    legal_actions: [],
    sp: [0, 0, 0, 0],
    uses_left: [null, null, null, null],
    effects: [],
  };
}

afterEach(() => {
  resetStage();
  resetEmotes();
  localStorage.clear();
  document.body.innerHTML = "";
  vi.useRealTimers();
});

test("defines 6 Trickcal emotes with expected labels", () => {
  expect(EMOTES.map(e => e.label)).toEqual([
    "😊 헤헤, 좋아!",
    "😱 으악?!",
    "😏 덤벼봐~",
    "🙏 고마워요!",
    "😭 흐앙...",
    "🤔 음...",
  ]);
});

test("reduce records lastEmote with incrementing seq", () => {
  const s1 = reduce(initialState, { type: "emote", seat: 2, emote: 3 });
  expect(s1.lastEmote).toEqual({ seat: 2, emote: 3, seq: 1 });
  const s2 = reduce(s1, { type: "emote", seat: 0, emote: 1 });
  expect(s2.lastEmote).toEqual({ seat: 0, emote: 1, seq: 2 });
});

test("emote picker toggles, sends selected emote, and closes", () => {
  const send = vi.fn(() => true);
  const screen = tableScreen(baseView(), initialState, send);
  document.body.append(screen);

  const toggle = screen.querySelector<HTMLButtonElement>(".emote-toggle")!;
  const picker = screen.querySelector<HTMLElement>(".emote-picker")!;
  expect(toggle.textContent).toBe("이모티콘");
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  expect(picker.hidden).toBe(true);

  toggle.click();
  expect(toggle.getAttribute("aria-expanded")).toBe("true");
  expect(picker.hidden).toBe(false);

  const options = picker.querySelectorAll<HTMLButtonElement>(".emote-option");
  expect(options).toHaveLength(6);
  options[2].click();

  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "emote", emote: 2 });
  expect(picker.hidden).toBe(true);
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
});

test("mute toggle persists to localStorage and suppresses bubbles", () => {
  vi.useFakeTimers();
  const send = vi.fn(() => true);
  const screen = tableScreen(baseView(), initialState, send);
  document.body.append(screen);

  // Trigger a bubble first.
  reduce(initialState, { type: "emote", seat: 1, emote: 0 });
  expect(screen.querySelector('[data-seat="1"] .seat-emote-bubble')?.textContent).toBe("😊 헤헤, 좋아!");

  // Muting clears active bubble and persists.
  screen.querySelector<HTMLButtonElement>(".emote-toggle")!.click();
  const mute = screen.querySelector<HTMLButtonElement>(".emote-mute-toggle")!;
  expect(mute.textContent).toBe("이모티콘 끄기");
  expect(mute.getAttribute("aria-pressed")).toBe("false");

  mute.click();
  expect(isEmotesMuted()).toBe(true);
  expect(mute.getAttribute("aria-pressed")).toBe("true");
  expect(screen.querySelector(".seat-emote-bubble")).toBeNull();

  // Subsequent incoming emotes do not show while muted.
  reduce(initialState, { type: "emote", seat: 3, emote: 4 });
  expect(screen.querySelector(".seat-emote-bubble")).toBeNull();

  // Unmuting restores display for new emotes.
  mute.click();
  expect(isEmotesMuted()).toBe(false);
  reduce(initialState, { type: "emote", seat: 3, emote: 4 });
  expect(screen.querySelector('[data-seat="3"] .seat-emote-bubble')?.textContent).toBe("😭 흐앙...");
});

test("seat emote bubble shows on seat card and expires after 2.2s", async () => {
  vi.useFakeTimers();
  setEmotesMuted(false);
  const send = vi.fn(() => true);
  const screen = tableScreen(baseView(), initialState, send);
  // Simulate 3D HUD seat card present inside table-screen.
  const card = document.createElement("section");
  card.className = "seat-card";
  card.dataset.seat = "2";
  screen.append(card);
  document.body.append(screen);

  reduce(initialState, { type: "emote", seat: 2, emote: 5 });
  const bubble = card.querySelector<HTMLElement>(".seat-emote-bubble");
  expect(bubble?.textContent).toBe("🤔 음...");

  await vi.advanceTimersByTimeAsync(EMOTE_BUBBLE_MS - 100);
  expect(card.querySelector(".seat-emote-bubble")).not.toBeNull();

  await vi.advanceTimersByTimeAsync(150);
  expect(card.querySelector(".seat-emote-bubble")).toBeNull();
});

test("hud.css enforces 44px touch targets and styles emote bubble", () => {
  const css = readFileSync("src/styles/hud.css", "utf8");
  expect(css).toContain(".emote-toggle");
  expect(css).toContain(".emote-picker");
  expect(css).toContain(".seat-emote-bubble");
  expect(css).toContain("min-height: 44px");
});
