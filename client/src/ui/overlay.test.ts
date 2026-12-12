import { afterEach, expect, test, vi } from "vitest";
import { liveOptions } from "./settings";
import { artFor } from "../overlay/art";
import { clipFor, preloadClips } from "../overlay/clips";
import { domOverlay } from "./overlay";
import { apostleLine } from "../lines";

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  document.body.replaceChildren();
});

test("call popup lives on body, survives the stage being rebuilt and removes itself", async () => {
  vi.useFakeTimers();
  const stage = document.createElement("div");
  stage.className = "table-stage";
  document.body.append(stage);
  const overlay = domOverlay(() => document.querySelector<HTMLElement>(".table-stage"));
  const done = overlay.callPopup(1, "깡");
  const popup = document.body.querySelector<HTMLElement>(".table-popup")!;
  expect(popup.textContent).toBe("깡");
  expect(popup.dataset.call).toBe("깡");
  expect(popup.style.getPropertyValue("--popup-scale")).toBe("1.3");
  stage.remove(); // a re-render drops the old screen
  expect(popup.isConnected).toBe(true);
  await vi.advanceTimersByTimeAsync(700);
  await done;
  expect(document.querySelector(".table-popup")).toBeNull();
});

test("cutIn removes itself after resolve", async () => {
  vi.useFakeTimers();
  const stage = document.createElement("div");
  document.body.append(stage);
  const overlay = domOverlay(() => stage);
  const done = overlay.cutIn(0, "riichi");
  const cutin = document.querySelector(".table-cutin");
  expect(cutin?.textContent).toBe("리치");
  stage.remove();
  await vi.advanceTimersByTimeAsync(899);
  expect(cutin?.isConnected).toBe(true);
  await vi.advanceTimersByTimeAsync(1);
  await done;
  expect(cutin?.isConnected).toBe(false);
});

test.each(["riichi", "ability"] as const)("%s uses the acting apostle portrait and recovers if it is missing", async kind => {
  vi.useFakeTimers();
  const overlay = domOverlay(() => document.body, () => ({ name: "요미" }));
  const done = overlay.cutIn(1, kind);
  const image = document.querySelector<HTMLImageElement>(".cutin-frame img")!;
  expect(image.parentElement?.dataset.motif).toBe(kind === "ability" ? "moon" : undefined);
  expect(image.src).toContain("/apostles/portraits/yomi.webp");
  image.dispatchEvent(new Event("error"));
  expect(image.getAttribute("src")).toBe(artFor(1, "요미").still);
  await vi.advanceTimersByTimeAsync(1400);
  await done;
  expect(image.isConnected).toBe(false);
});

test("the saved reduced motion setting shortens a cut-in without hiding its label", async () => {
  vi.useFakeTimers();
  const options = liveOptions();
  const saved = options.reducedMotion;
  try {
    options.reducedMotion = true;
    const done = domOverlay(() => document.body).cutIn(0, "riichi");
    expect(document.querySelector(".cutin-notice")?.textContent).toBe("리치");
    await vi.advanceTimersByTimeAsync(200);
    expect(document.querySelector(".cutin-notice")).toBeNull();
    await done;
  } finally {
    options.reducedMotion = saved;
  }
});

test("ability notices use the acting apostle's catalog type unless a named motif applies", async () => {
  vi.useFakeTimers();
  const overlay = domOverlay(() => document.body, () => ({ name: "가비아", kind: "방어" }));
  for (const [apostle, motif] of [["가비아", "shield"], ["다야", "gem"], ["미등록", "tiles"]]) {
    const notice = { seat: 0, apostle, ability: "능력", target: null, expires: Date.now() + 1400 } as const;
    const done = overlay.cutIn(0, "ability", undefined, undefined, notice);
    expect(document.querySelector(`[data-motif="${motif}"] svg[aria-hidden="true"]`)).not.toBeNull();
    await vi.advanceTimersByTimeAsync(1400);
    await done;
  }
});

test("artFor is stable per seat and per apostle name", () => {
  expect(artFor(2)).toEqual(artFor(2));
  expect(artFor(0)).not.toEqual(artFor(1));
  expect(artFor(0, "요미")).toEqual(artFor(3, "요미"));
  expect(new Set(["요미", "다야", "에르핀", "다야(퓨어샤인)"].map(name => artFor(0, name).still)).size)
    .toBeGreaterThan(1);
});

test("ability name and the apostle's own line appear; tier 5 has two stages", async () => {
  vi.useFakeTimers();
  const overlay = domOverlay(() => document.body, () => ({ name: "요미", ability: "보름달" }));
  const ability = overlay.cutIn(0, "ability");
  expect(document.querySelector(".table-cutin")?.textContent).toContain("보름달");
  // 요미's ability line from docs/design/16 (apostle-lines.json), not a placeholder.
  expect(document.querySelector(".table-cutin .cutin-line")?.textContent).toBe(apostleLine("요미", "ability", () => 0));
  expect(document.querySelector(".table-cutin")?.textContent).not.toContain("임시 대사");
  await vi.advanceTimersByTimeAsync(1400);
  await ability;
  await overlay.cutIn(0, "win", 1);
  expect(document.querySelector(".table-cutin")).toBeNull();
  const win = overlay.cutIn(0, "win", 5);
  expect(document.querySelector(".table-cutin .cutin-caption")?.firstChild?.textContent).toBe("화료");
  expect(document.querySelector(".table-cutin .cutin-line")?.textContent).toBe(apostleLine("요미", "ron", () => 0));
  await vi.advanceTimersByTimeAsync(900);
  expect(document.querySelector(".table-cutin .cutin-caption")?.firstChild?.textContent).toBe("승리");
  await vi.advanceTimersByTimeAsync(900);
  await win;
});

test("Daya clips use manifest timing and each play creates a fresh image", async () => {
  vi.useFakeTimers();
  const daya = "다야(퓨어샤인)";
  const fetcher = vi.fn().mockResolvedValue({ ok: true, json: async () => ({
    riichi: { file: "clips/riichi.webp", milliseconds: 1400, loop: false },
    idle: { file: "clips/idle.webp", milliseconds: 1500, loop: true },
    ability: { file: "clips/ability.webp", milliseconds: 4000, loop: false },
  }) });
  vi.stubGlobal("fetch", fetcher);
  await preloadClips(["요미"]);
  expect(fetcher).not.toHaveBeenCalled();
  await preloadClips([daya, daya]);
  await preloadClips([daya]);
  expect(fetcher).toHaveBeenCalledTimes(1);
  expect(clipFor(daya, "idle")).toMatchObject({ ms: 1500, loop: true });
  expect(clipFor("요미", "idle")).toBeNull();
  const overlay = domOverlay(() => document.body, () => ({ name: daya }));
  const first = overlay.cutIn(0, "riichi");
  const image = document.querySelector<HTMLImageElement>(".table-cutin img");
  expect(image?.src).toContain("/daya/clips/riichi.webp");
  await vi.advanceTimersByTimeAsync(1399);
  expect(image?.isConnected).toBe(true);
  await vi.advanceTimersByTimeAsync(1);
  await first;
  expect(image?.isConnected).toBe(false);
  const second = overlay.cutIn(0, "riichi");
  expect(document.querySelector(".table-cutin img")).not.toBe(image);
  await vi.advanceTimersByTimeAsync(1400);
  await second;

  const notice = { seat: 0, apostle: daya, ability: "능력 이름", target: null, expires: Date.now() + 3000 } as const;
  await vi.advanceTimersByTimeAsync(1000);
  const ability = overlay.cutIn(0, "ability", undefined, undefined, notice);
  const cutin = document.querySelector(".table-cutin");
  expect(cutin?.querySelector(".cutin-caption")?.firstChild?.textContent).toBe(notice.ability);
  expect(apostleLine(daya, "ability", () => 0)).not.toBeNull();
  expect(cutin?.querySelector(".cutin-line")?.textContent).toBe(apostleLine(daya, "ability", () => 0));
  await vi.advanceTimersByTimeAsync(1999);
  expect(cutin?.isConnected).toBe(true);
  await vi.advanceTimersByTimeAsync(1);
  await ability;
  expect(cutin?.isConnected).toBe(false);
  await overlay.cutIn(0, "ability", undefined, undefined, notice);
  expect(document.querySelector(".table-cutin")).toBeNull();
});

test("a failed manifest leaves Daya on fallback art", async () => {
  vi.resetModules();
  vi.stubGlobal("fetch", vi.fn().mockRejectedValue(new Error("offline")));
  const clips = await import("../overlay/clips");
  await clips.preloadClips(["다야(퓨어샤인)"]);
  expect(clips.clipFor("다야(퓨어샤인)", "riichi")).toBeNull();
});
