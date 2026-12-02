import { afterEach, expect, test } from "vitest";
import type { Action } from "../protocol/Action";
import type { PlayerView } from "../protocol/PlayerView";
import { ownActions } from "./actions";

function mount(legal: Action[]) {
  const view: PlayerView = {
    seat: 2, dealer: 0, my_hand: [8, 4, 0], my_draw: 12, others_hand_sizes: [13, 13, 4, 13],
    melds: [[], [], [], []], riichi: [false, false, false, false],
    rivers: [[], [], [], []],
    scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    dora_indicators: [31], round: [27, 1], deposits: 0, honba: 0,
    wall_remaining: 52, wall_break: { seat: 0, stacks: 7 }, legal_actions: legal,
    sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
  };
  const section = ownActions(view, false, () => true, []);
  document.body.append(section);
  const bar = section.querySelector(".action-bar")!;
  const defaults = () => Array.from(bar.querySelectorAll<HTMLButtonElement>("button.is-default"));
  return { defaults, pass: bar.querySelector<HTMLButtonElement>('[data-action="Pass"]')! };
}

afterEach(() => { document.body.replaceChildren(); });

test("Ron is the default and focused; Pass stays", async () => {
  const { defaults, pass } = mount(["Ron", "Pass"]);
  await Promise.resolve();
  expect(defaults().map(b => b.dataset.action)).toEqual(["Ron"]);
  expect(document.activeElement).toBe(defaults()[0]);
  expect(pass.textContent).toBe("취소");
  expect(pass.classList.contains("is-default")).toBe(false);
});

test("first call (Pon) is the default over Chi", async () => {
  const { defaults, pass } = mount([{ Pon: [0, 1] }, { Chi: [4, 8] }, "Pass"]);
  await Promise.resolve();
  expect(defaults().map(b => b.dataset.action)).toEqual(["Pon"]);
  expect(document.activeElement).toBe(defaults()[0]);
  expect(pass.classList.contains("is-default")).toBe(false);
});

test("Riichi is the default when only Riichi and Pass are offered", async () => {
  const { defaults, pass } = mount([{ Riichi: 8 }, "Pass"]);
  await Promise.resolve();
  expect(defaults().map(b => b.dataset.action)).toEqual(["Riichi"]);
  expect(document.activeElement).toBe(defaults()[0]);
  expect(pass.classList.contains("is-default")).toBe(false);
});

test("chi choice buttons render actual tile-face images and mark red fives", () => {
  const redChi: Action = { Chi: [88, 92] }; // 0s(red 5s) + 6s
  const normalChi: Action = { Chi: [89, 92] }; // 5s + 6s
  mount([redChi, normalChi, "Pass"]);
  document.querySelector<HTMLButtonElement>('[data-action="Chi"]')!.click();
  const choices = [...document.querySelectorAll<HTMLButtonElement>("[data-choice]")];
  expect(choices).toHaveLength(2);
  expect(choices[0].querySelectorAll(".tile-face")).toHaveLength(2);
  expect(choices[0].querySelectorAll(".tile-face.is-red")).toHaveLength(1);
  expect(choices[0].getAttribute("aria-label")).toContain("적5삭");
  expect(choices[1].querySelectorAll(".tile-face")).toHaveLength(2);
  expect(choices[1].querySelectorAll(".tile-face.is-red")).toHaveLength(0);
  expect(choices[1].getAttribute("aria-label")).not.toContain("적5삭");
});
