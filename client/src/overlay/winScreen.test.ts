import { afterEach, expect, test, vi } from "vitest";
import type { Event } from "../protocol/Event";
import type { HandResult } from "../state";
import { winEvent } from "../scene/fixtures";
import { makeWinScreen } from "./winScreen";

afterEach(() => {
  vi.useRealTimers();
  document.body.replaceChildren();
});

test("the 론/쯔모 title sits on the winner's side relative to my seat", () => {
  vi.useFakeTimers();
  const sides: string[] = [];
  for (const winner of [1, 2, 3, 0]) {
    const screen = makeWinScreen(() => document.body, async () => {}, () => 1);
    void screen(winEvent(winner), 1, 0);
    const layer = document.querySelector<HTMLElement>(".round-presentation")!;
    sides.push(layer.querySelector<HTMLElement>("h2")!.dataset.side!);
    layer.remove();
  }
  expect(sides).toEqual(["bottom", "right", "top", "left"]);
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

test("round result: 다음 button sits after the scroll region, outside it and not positioned", async () => {
  const { buildResultDialog } = await import("./winScreen");
  const { initialState } = await import("../state");
  const { readFileSync } = await import("node:fs");
  const roomCss = readFileSync("src/styles/room.css", "utf8");
  const hudCss = readFileSync("src/styles/hud.css", "utf8");
  const result = { event: winEvent(1), before: [0, 0, 0, 0], after: [0, 0, 0, 0] } as HandResult;
  const dialog = buildResultDialog(result, initialState, vi.fn());
  const panel = dialog.querySelector<HTMLElement>(".hand-result")!;
  const content = panel.querySelector<HTMLElement>(".hand-result-content")!;
  const button = [...panel.children].find((child): child is HTMLButtonElement => child instanceof HTMLButtonElement)!;
  expect(button.textContent).toBe("다음");
  expect(content.contains(button)).toBe(false);
  expect(content.compareDocumentPosition(button) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  const rule = (css: string, selector: string) =>
    css.split("}").map(block => block.split("{")).filter(([head]) => head?.trim().split("\n").pop()?.trim() === selector)
      .map(([, body]) => body).join(";");
  const scroller = rule(roomCss, ".hand-result-content");
  expect(scroller).toMatch(/min-height:\s*0/);
  expect(scroller).toMatch(/overflow:\s*auto/);
  const buttonRule = rule(roomCss, ".hand-result > button") + rule(hudCss, ".hand-result > button");
  expect(buttonRule).toMatch(/flex:\s*none/);
  expect(buttonRule).not.toMatch(/position:\s*(absolute|fixed|sticky)/);
  expect(rule(roomCss, ".hand-result")).toMatch(/grid-template-columns/);
});

test("round result win: character on the right, 다음 under it outside the scroll region", async () => {
  const { buildResultDialog } = await import("./winScreen");
  const { initialState } = await import("../state");
  const result = { event: winEvent(1), before: [0, 0, 0, 0], after: [0, 0, 0, 0] } as HandResult;
  const panel = buildResultDialog(result, initialState, vi.fn()).querySelector<HTMLElement>(".hand-result")!;
  const content = panel.querySelector(".hand-result-content")!;
  const art = panel.querySelector(".result-character")!;
  const button = panel.querySelector(":scope > button")!;
  expect(panel.classList.contains("has-character")).toBe(true);
  expect(art.parentElement).toBe(panel);
  expect(content.contains(art)).toBe(false);
  expect(art.querySelector(".result-nameplate")).not.toBeNull();
  expect(art.compareDocumentPosition(button) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

test("round result exhaustive draw: no character, tenpai list on the left, 다음 present", async () => {
  const { buildResultDialog } = await import("./winScreen");
  const { initialState } = await import("../state");
  const event: Event = { Draw: {
    tenpai: [true, false, false, false], hands: [[0, 4], [8], [12], [16]],
    deltas: [3000, -1000, -1000, -1000], scores_after: [28000, 24000, 24000, 24000],
  } };
  const panel = buildResultDialog({ event, before: [0, 0, 0, 0], after: [0, 0, 0, 0] }, initialState, vi.fn())
    .querySelector<HTMLElement>(".hand-result")!;
  expect(panel.querySelector(".result-character")).toBeNull();
  expect(panel.classList.contains("has-character")).toBe(false);
  expect(panel.querySelector(".hand-result-content .tenpai-hand")).not.toBeNull();
  expect(panel.querySelector(":scope > button")?.textContent).toBe("다음");
});
