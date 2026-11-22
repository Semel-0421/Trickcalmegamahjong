import { afterEach, expect, test, vi } from "vitest";
import { diceCaption, showDice, sideName, type DiceInfo } from "./dice";
import { domOverlay } from "../ui/overlay";

const dice: DiceInfo = { rolls: [[1, 2], [4, 4]], roller: 2, dealer: 1, break_at: 0 };

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

function stage() {
  const el = document.createElement("div");
  el.className = "table-stage";
  document.body.append(el);
  return () => el;
}

test("seats are named relative to me", () => {
  expect(sideName(1, 0)).toBe("오른쪽");
  expect(sideName(0, 3)).toBe("오른쪽");
  expect(diceCaption({ ...dice, dealer: 2 }, 2)).toBe("내가 친입니다");
  expect(diceCaption(dice, 0)).toBe("오른쪽 플레이어가 친입니다");
});

test("the overlay says 주사위, lasts 1.5 s and removes itself", async () => {
  vi.useFakeTimers();
  let finished = false;
  void showDice(stage(), dice, 0).then(() => { finished = true; });
  const node = document.body.querySelector(".dice-overlay")!;
  expect(node.textContent).toContain("주사위");
  await vi.advanceTimersByTimeAsync(1499);
  expect(finished).toBe(false);
  await vi.advanceTimersByTimeAsync(2);
  expect(finished).toBe(true);
  await vi.advanceTimersByTimeAsync(100);
  expect(document.querySelector(".dice-overlay")).toBeNull();
});

test("the dice settle on the rolled faces", async () => {
  vi.useFakeTimers();
  void showDice(stage(), dice, 0);
  await vi.advanceTimersByTimeAsync(800);
  const faces = [...document.querySelectorAll(".dice-face")].map(n => n.textContent);
  expect(faces).toEqual(["⚀", "⚁", "⚃", "⚃"]);
});

test("reduced motion shows the final faces at once without tumbling", () => {
  vi.useFakeTimers();
  vi.stubGlobal("matchMedia", () => ({ matches: true }));
  void showDice(stage(), dice, 0);
  const node = document.querySelector(".dice-overlay")!;
  expect(node.classList.contains("dice-calm")).toBe(true);
  expect([...node.querySelectorAll(".dice-face")].map(n => n.textContent)).toEqual(["⚀", "⚁", "⚃", "⚃"]);
});

test("domOverlay exposes the dice", async () => {
  vi.useFakeTimers();
  const overlay = domOverlay(stage());
  void overlay.dice!(dice, 1);
  expect(document.querySelector(".dice-overlay")).not.toBeNull();
  await vi.advanceTimersByTimeAsync(1600);
});

test("the overlay still appears when the stage is not mounted yet", () => {
  vi.useFakeTimers();
  void showDice(() => null, dice, 0);
  expect(document.body.querySelector(".dice-overlay")).not.toBeNull();
});
