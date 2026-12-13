import { afterEach, expect, test, vi } from "vitest";
import type { Event } from "../protocol/Event";
import type { HandResult } from "../state";
import { winEvent } from "../scene/fixtures";
import { apostleLine } from "../lines";
import { portraitFile } from "../ui/apostle";
import * as settings from "../ui/settings";
import { makeCutIn } from "./cutin";
import { makeWinScreen } from "./winScreen";

afterEach(() => {
  vi.restoreAllMocks();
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

test.each([false, true])("one tap skips a high-score win with cut-in active = %s", async active => {
  vi.useFakeTimers();
  const cutIn = vi.fn(async (...args: Parameters<Parameters<typeof makeWinScreen>[1]>) => {
    const signal = args[6]!;
    await new Promise<void>(resolve => signal.addEventListener("abort", () => resolve(), { once: true }));
  });
  const screen = makeWinScreen(() => document.body, cutIn, () => 0);
  const done = screen(winEvent(2), 2, 0, { tier: "t1" });
  if (active) await vi.advanceTimersByTimeAsync(500);
  const layer = document.querySelector(".round-presentation")!;
  layer.dispatchEvent(new globalThis.Event("pointerdown", { bubbles: true }));
  await done;
  expect(cutIn).toHaveBeenCalledTimes(active ? 1 : 0);
  expect(layer.isConnected).toBe(false);
});

test.each([false, true])("a tap clears the portrait cut-in with low spec %s", async compact => {
  vi.spyOn(settings, "lowSpecOn").mockReturnValue(compact);
  vi.useFakeTimers();
  const name = "죠안";
  vi.spyOn(Math, "random").mockReturnValue(0);
  const cutIn = makeCutIn(() => document.body, () => ({ name }), () => 0);
  const screen = makeWinScreen(() => document.body, cutIn, () => 0);
  const done = screen(winEvent(2), 2, 0, { tier: "t1" });
  await vi.advanceTimersByTimeAsync(500);
  const portrait = document.querySelector(".table-cutin");
  expect(portrait?.classList.contains("compact-cutin")).toBe(compact);
  const image = portrait?.querySelector("img");
  expect(image?.getAttribute("src")).toContain(`/apostles/portraits/${portraitFile(name)}.webp`);
  expect(portrait?.querySelector(".cutin-line")?.textContent).toBe(apostleLine(name, "ron", () => 0));
  image?.dispatchEvent(new globalThis.Event("error"));
  expect(image?.getAttribute("src")).toContain("/art/placeholder/");

  const layer = document.querySelector(".round-presentation")!;
  layer.dispatchEvent(new globalThis.Event("pointerdown", { bubbles: true }));
  await done;
  expect(portrait?.isConnected).toBe(false);
  expect(layer.isConnected).toBe(false);
});

test.each([null, 1])("win tile impact precedes hand reveal (from %s)", async from => {
  vi.useFakeTimers();
  const event = winEvent(0);
  if (!("Win" in event)) throw new Error("expected win fixture");
  Object.assign(event.Win, { from, hand: [0, 5] });
  const own = document.createElement("div");
  own.className = "own-hand";
  own.innerHTML = '<button class="hand-tile" data-tile="5"></button>';
  document.body.append(own);
  vi.spyOn(own.firstElementChild!, "getBoundingClientRect").mockReturnValue(new DOMRect(10, 20, 24, 32));
  const locate = vi.fn(() => new DOMRect(110, 20, 24, 32));
  const done = makeWinScreen(() => document.body, async () => {}, () => 0, undefined, undefined, locate)(event, 1, 0);
  const layer = document.querySelector<HTMLElement>(".round-presentation")!;
  const reveal = layer.querySelector<HTMLElement>(".presentation-reveal")!;
  expect(document.querySelector<HTMLElement>(".win-impact-tile")?.style.left).toBe("122px");
  expect(reveal.hidden).toBe(true);
  await vi.advanceTimersByTimeAsync(450);
  expect(reveal.hidden).toBe(false);
  expect(reveal.querySelector(".winning-tile")).not.toBeNull();
  expect(document.querySelector(".win-impact-tile")).toBeNull();
  await vi.runAllTimersAsync();
  await done;
  expect(layer.isConnected).toBe(false);
});

test("a 3D reveal skips the duplicate hand and measures before inserting the overlay", async () => {
  vi.useFakeTimers();
  const name = vi.fn(() => "winner");
  const locate = vi.fn(() => new DOMRect(10, 20, 24, 32));
  const screen = makeWinScreen(() => document.body, async () => {}, () => 1, name, undefined, locate);
  const append = vi.spyOn(document.body, "append");
  const done = screen(winEvent(0), 1, 0, undefined, true);
  expect(locate.mock.invocationCallOrder[0]).toBeLessThan(append.mock.invocationCallOrder[0]);
  expect(name).not.toHaveBeenCalled();
  expect(document.querySelector(".win-impact-tile")).not.toBeNull();
  await vi.runAllTimersAsync();
  await done;
});
