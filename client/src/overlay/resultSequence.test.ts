import { afterEach, expect, test, vi } from "vitest";
import type { HandResult } from "../state";
import { initialState } from "../state";
import { winEvent } from "../scene/fixtures";
import { buildResultDialog } from "./winScreen";

afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

function dialog(han: number, next = vi.fn()) {
  const event = winEvent(1);
  if ("Win" in event) {
    event.Win.hand = [0, 4, 8, 12, 16, 20, 36, 40, 44, 72, 76, 80, 108, 109];
    event.Win.win_tile = 109;
    event.Win.result.han = han;
    event.Win.result.yaku = [["Riichi", 1], ["Tanyao", 1], ["Pinfu", 1]];
    event.Win.deltas = [0, 8000, -8000, 0];
  }
  const layer = buildResultDialog({ event, before: [0, 0, 0, 0], after: [0, 0, 0, 0] } as HandResult, initialState, next);
  document.body.append(layer);
  return { layer, next };
}

test("winning tile is set apart with ロン and no longer in the hand row", () => {
  const { layer } = dialog(5);
  expect(layer.querySelector(".result-win span")?.textContent).toBe("ロン");
  expect(layer.querySelectorAll(".result-win .winning-tile")).toHaveLength(1);
  expect(layer.querySelectorAll(".result-tiles > .tile")).toHaveLength(13);
});

test("mangan shows a stamp, below mangan does not", () => {
  expect(dialog(5).layer.querySelector(".result-stamp")?.getAttribute("aria-label")).toBe("満貫");
  document.body.replaceChildren();
  expect(dialog(3).layer.querySelector(".result-stamp")).toBeNull();
});

test("yaku slide in 0.15 s apart, counts run, one tap finishes, a second continues", async () => {
  vi.useFakeTimers();
  const { layer, next } = dialog(5);
  await vi.advanceTimersByTimeAsync(1);
  const lines = [...layer.querySelectorAll(".yaku-lines li")];
  expect(lines[0].classList.contains("seq-hidden")).toBe(false);
  expect(lines[1].classList.contains("seq-hidden")).toBe(true);
  await vi.advanceTimersByTimeAsync(160);
  expect(lines[1].classList.contains("seq-hidden")).toBe(false);
  expect(lines[2].classList.contains("seq-hidden")).toBe(true);
  expect(layer.querySelector(".result-points")?.textContent).toBe("0");
  layer.querySelector<HTMLElement>(".result-total")!.click();
  expect(lines.every(li => !li.classList.contains("seq-hidden"))).toBe(true);
  expect(layer.querySelector(".result-points")?.textContent).toBe("8,000");
  expect(layer.querySelector(".result-han")?.textContent).toBe("5");
  expect(layer.querySelector(".result-stamp")?.classList.contains("seq-hidden")).toBe(false);
  expect(next).not.toHaveBeenCalled();
  await vi.advanceTimersByTimeAsync(400);
  layer.querySelector<HTMLElement>(".result-total")!.click();
  expect(next).toHaveBeenCalledOnce();
  layer.querySelector<HTMLElement>(".result-total")!.click();
  expect(next).toHaveBeenCalledOnce();
});

test("the sequence ends by itself with the stamp shown", async () => {
  vi.useFakeTimers();
  const { layer } = dialog(13);
  await vi.advanceTimersByTimeAsync(3000);
  expect(layer.querySelector(".result-points")?.textContent).toBe("8,000");
  expect(layer.querySelector(".result-stamp")?.classList.contains("seq-hidden")).toBe(false);
  expect(layer.querySelector(".hand-result")?.classList.contains("result-shake")).toBe(false);
});

test("buildResultDialog starts the sequence: lines hidden right after start, then revealed", () => {
  vi.useFakeTimers();
  const { layer } = dialog(5);
  vi.advanceTimersByTime(1);
  expect(layer.querySelectorAll(".yaku-lines li.seq-hidden").length).toBeGreaterThan(0);
  vi.advanceTimersByTime(5000);
  expect(layer.querySelectorAll(".yaku-lines li.seq-hidden")).toHaveLength(0);
});
