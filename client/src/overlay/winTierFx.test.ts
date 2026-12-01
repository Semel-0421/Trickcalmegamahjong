import { afterEach, expect, test, vi } from "vitest";
import { layerFrame, playWinTierFx, visibleLayers, type FxLayer, type FxTierDef } from "./winTierFx";

const layer = (p: Partial<FxLayer>): FxLayer => ({
  id: "back", sheet: "a.webp", frames: 10, cols: 8, fps: 10, blend: "add", start: 0, w: 512, h: 512, ...p,
});
const def: FxTierDef = {
  duration: 1.6,
  layers: [layer({ id: "back" }), layer({ id: "front" }), layer({ id: "stamp", variant: "haneman" }), layer({ id: "stamp_b", variant: "baiman" })],
};

afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

test("variant picks the stamp sheet, low graphics drops front", () => {
  expect(visibleLayers(def, "haneman", false).map(l => l.id)).toEqual(["back", "front", "stamp"]);
  expect(visibleLayers(def, "baiman", true).map(l => l.id)).toEqual(["back", "stamp_b"]);
});

test("frame index: waits for start, ends after the last frame, stamp holds", () => {
  const back = layer({ start: 0.5 });
  expect(layerFrame(back, 0.4)).toBeNull();
  expect(layerFrame(back, 0.75)).toBe(2);
  expect(layerFrame(back, 2)).toBeNull();
  expect(layerFrame(layer({ id: "stamp" }), 2)).toBe(9);
  expect(layerFrame(back, 3.25, true)).toBe(7);
});

test("tap skips: canvas removed, shake reset, done resolves", async () => {
  vi.useFakeTimers();
  const host = document.createElement("div");
  document.body.append(host);
  const run = playWinTierFx({
    host, tile: null, plan: { tier: "t3" }, tiers: { def, images: new Map() }, lowGraphics: false, reducedMotion: false,
  });
  const canvas = document.querySelector("canvas.win-tier-fx")!;
  expect(canvas).not.toBeNull();
  canvas.dispatchEvent(new Event("pointerdown"));
  await run.done;
  expect(document.querySelector("canvas.win-tier-fx")).toBeNull();
  expect(host.style.transform).toBe("");
});

test("ends by itself after the duration", async () => {
  vi.useFakeTimers();
  const host = document.createElement("div");
  document.body.append(host);
  const run = playWinTierFx({
    host, tile: null, plan: { tier: "t2", variant: "haneman" }, tiers: { def, images: new Map() }, lowGraphics: true, reducedMotion: true,
  });
  await vi.advanceTimersByTimeAsync(2100);
  await run.done;
  expect(host.querySelector("canvas")).toBeNull();
});

test("clampAnchor keeps the whole frame (stamp above the tile) inside the viewport", async () => {
  const { clampAnchor, fxBounds } = await import("./winTierFx");
  const layer: FxLayer = { id: "stamp", sheet: "s", frames: 1, cols: 1, fps: 1, blend: "normal", start: 0, w: 512, h: 512, anchor: [0.5, 0.7], scale: 8 };
  const b = fxBounds([layer], 50, 0);
  expect([b.l, b.t, b.r, b.b].map(Math.round)).toEqual([-200, -280, 200, 120]);
  // Tile near the top-right corner: shifted down-left until the frame fits.
  const c = clampAnchor(780, 40, b, 800, 600);
  expect(c.x + b.r).toBeLessThanOrEqual(800);
  expect(c.y + b.t).toBeGreaterThanOrEqual(0);
  // Already inside: untouched. Larger than the viewport: stays on the tile (overflows) rather than moving away from it.
  expect(clampAnchor(400, 350, b, 800, 600)).toEqual({ x: 400, y: 350 });
  expect(clampAnchor(10, 10, b, 300, 300)).toEqual({ x: 10, y: 10 });
});

import { dimAlpha, flashAlpha, layerWithTiming, setWinFxSound, shakeAmplitude, STAMP_AT } from "./winTierFx";

test("stamp starts are offset in code; other layers keep the manifest start", () => {
  expect(layerWithTiming(layer({ id: "stamp", start: 0.7 }), "t4").start).toBe(0.65);
  expect(layerWithTiming(layer({ id: "stamp_b", start: 0.3 }), "t1").start).toBe(0.35);
  expect(layerWithTiming(layer({ id: "back", start: 0.2 }), "t3").start).toBe(0.2);
  expect(STAMP_AT).toEqual({ t1: 0.35, t2: 0.45, t3: 0.55, t4: 0.65 });
});

test("dim eases in and out to the tier alpha, none for t1/t2", () => {
  expect(dimAlpha("t1", 1, 2)).toBe(0);
  expect(dimAlpha("t3", 0, 2)).toBe(0);
  expect(dimAlpha("t3", 1, 2)).toBeCloseTo(0.35);
  expect(dimAlpha("t4", 1, 2)).toBeCloseTo(0.55);
  expect(dimAlpha("t4", 0.125, 2)).toBeGreaterThan(0);
  expect(dimAlpha("t4", 0.125, 2)).toBeLessThan(0.55);
  expect(dimAlpha("t4", 2, 2)).toBe(0);
});

test("shake: none t1, grows by tier, t4 short and decaying; flash t3/t4 only", () => {
  expect(shakeAmplitude("t1", 0.4)).toBe(0);
  const at = (k: "t2" | "t3" | "t4") => shakeAmplitude(k, STAMP_AT[k]);
  expect(at("t2")).toBeLessThan(at("t3"));
  expect(at("t3")).toBeLessThan(at("t4"));
  expect(shakeAmplitude("t4", 0.85)).toBeLessThan(at("t4"));
  expect(shakeAmplitude("t4", 1.01)).toBe(0);
  expect(flashAlpha("t2", 0.45)).toBe(0);
  expect(flashAlpha("t3", 0.55)).toBeGreaterThan(0);
  expect(flashAlpha("t4", 0.74)).toBe(0);
});

test("sound fires once each; reducedMotion removes shake", async () => {
  vi.useFakeTimers();
  const winFx = vi.fn();
  setWinFxSound({ winFx });
  const host = document.createElement("div");
  document.body.append(host);
  const run = playWinTierFx({
    host, tile: null, plan: { tier: "t4" }, tiers: { def, images: new Map() }, lowGraphics: false, reducedMotion: true,
  });
  const seen = new Set<string>();
  for (let i = 0; i < 40; i++) {
    await vi.advanceTimersByTimeAsync(50);
    seen.add(host.style.transform);
  }
  expect([...seen]).toEqual([""]);
  run.skip();
  await run.done;
  expect(winFx.mock.calls.filter(c => c[0] === "rise")).toHaveLength(1);
  expect(winFx.mock.calls.filter(c => c[0] === "impact")).toHaveLength(1);
  setWinFxSound(null);
});
