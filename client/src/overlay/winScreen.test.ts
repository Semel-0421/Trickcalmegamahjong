import { afterEach, expect, test, vi } from "vitest";
import type { Event } from "../protocol/Event";
import { winEvent } from "../scene/fixtures";
import { makeWinScreen } from "./winScreen";

afterEach(() => {
  vi.useRealTimers();
  document.body.replaceChildren();
});

test("draw shows tenpai hands", async () => {
  vi.useFakeTimers();
  const cutIn = vi.fn(async () => {});
  const screen = makeWinScreen(() => document.body, cutIn, () => 0);
  const event: Event = { Draw: {
    tenpai: [true, false, true, false], hands: [[0, 4], [8], [12], [16]],
    deltas: [1500, -1500, 1500, -1500], scores_after: [26500, 23500, 26500, 23500],
  } };
  const done = screen(event, 1, 0);
  const layer = document.querySelector(".round-presentation");
  expect(layer?.textContent).toContain("유국");
  expect(layer?.querySelectorAll(".tenpai-hand")).toHaveLength(2);
  expect(layer?.querySelectorAll(".tenpai-hand .tile")).toHaveLength(3);
  expect(cutIn).toHaveBeenCalledExactlyOnceWith(0, "win", 1, "exhaustive");
  await vi.advanceTimersByTimeAsync(1800);
  await done;
  expect(layer?.isConnected).toBe(false);
});

test.each([[1, 1800], [2, 3000], [3, 4000], [4, 5500], [5, 8000]] as const)(
  "tier %i retains its cumulative treatment for %i ms", async (tier, ms) => {
    vi.useFakeTimers();
    const cutIn = vi.fn(async () => {});
    const screen = makeWinScreen(() => document.body, cutIn, () => 0);
    const done = screen(winEvent(2), tier, 0);
    const layer = document.querySelector(".round-presentation");
    expect(layer?.textContent).toContain("론");
    await vi.advanceTimersByTimeAsync(500);
    if (tier >= 2) expect(cutIn).toHaveBeenCalledExactlyOnceWith(2, "win", tier, "ron");
    else expect(cutIn).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(ms - 501);
    expect(layer?.isConnected).toBe(true);
    await vi.advanceTimersByTimeAsync(1);
    await done;
    expect(layer?.isConnected).toBe(false);
  },
);
