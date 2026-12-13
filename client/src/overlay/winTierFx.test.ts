import { afterEach, expect, test, vi } from "vitest";
import { layerFrame, mobileTier, playWinTierFx, visibleLayers, type FxLayer, type FxTierDef } from "./winTierFx";

const layer = (p: Partial<FxLayer>): FxLayer => ({
  id: "back", sheet: "a.webp", frames: 10, cols: 8, fps: 10, blend: "add", start: 0, w: 512, h: 512, ...p,
});
const def: FxTierDef = {
  duration: 1.6,
  layers: [layer({ id: "back" }), layer({ id: "front" }), layer({ id: "stamp", variant: "haneman" }), layer({ id: "stamp_b", variant: "baiman" })],
};

afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

test("mobile tiers preserve frame grids and variant timing without changing desktop sheets", () => {
  const mobile = mobileTier(def);
  const stamp = visibleLayers(mobile, "baiman", true)[1];
  expect(stamp).toEqual({ ...def.layers[3], sheet: "mobile/a.webp", w: 256, h: 256 });
  expect(mobile.layers.some(l => l.id === "front")).toBe(false);
  expect(def.layers[3].w).toBe(512);
});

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

import { layerWithTiming, setWinFxSound, shakeAmplitude, STAMP_AT } from "./winTierFx";

test("stamp starts are offset in code; other layers keep the manifest start", () => {
  expect(layerWithTiming(layer({ id: "stamp", start: 0.7 }), "t4").start).toBe(0.65);
  expect(layerWithTiming(layer({ id: "stamp_b", start: 0.3 }), "t1").start).toBe(0.35);
  expect(layerWithTiming(layer({ id: "back", start: 0.2 }), "t3").start).toBe(0.2);
  expect(STAMP_AT).toEqual({ t1: 0.35, t2: 0.45, t3: 0.55, t4: 0.65 });
});

test("shake: none t1, grows by tier, t4 short and decaying", () => {
  expect(shakeAmplitude("t1", 0.4)).toBe(0);
  const at = (k: "t2" | "t3" | "t4") => shakeAmplitude(k, STAMP_AT[k]);
  expect(at("t2")).toBeLessThan(at("t3"));
  expect(at("t3")).toBeLessThan(at("t4"));
  expect(shakeAmplitude("t4", 0.85)).toBeLessThan(at("t4"));
  expect(shakeAmplitude("t4", 1.01)).toBe(0);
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

test.each([
  ["haneman", false, false, 3, 192],
  ["baiman", false, false, 3, 234.24],
  ["baiman", true, false, 2, 234.24],
  ["haneman", false, true, 1, 192],
] as const)("draws %s layers at the moving tile, low=%s reduced=%s", async (variant, lowGraphics, reducedMotion, count, size) => {
  vi.useFakeTimers();
  const host = document.createElement("div");
  host.getBoundingClientRect = () => new DOMRect(0, 0, 640, 360);
  const tile = new DOMRect(100, 64, 24, 32);
  const drawImage = vi.fn();
  const ctx = { drawImage, clearRect() {}, setTransform() {}, fillRect: vi.fn(),
    createRadialGradient: () => ({ addColorStop() {} }) };
  const spy = vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(ctx as unknown as CanvasRenderingContext2D);
  const run = playWinTierFx({
    host, tile, plan: { tier: "t2", variant }, lowGraphics, reducedMotion,
    tiers: { def, images: new Map([["a.webp", new Image()]]) },
  });
  try {
    await vi.advanceTimersByTimeAsync(480);
    tile.x = 20;
    if (!reducedMotion) drawImage.mockClear();
    ctx.fillRect.mockClear();
    await vi.advanceTimersByTimeAsync(16);
    expect(drawImage).toHaveBeenCalledTimes(count);
    expect(ctx.fillRect).toHaveBeenCalledTimes(reducedMotion ? 0 : 1);
    const frame = drawImage.mock.calls[0];
    expect(frame[7]).toBeCloseTo(size);
    if (reducedMotion) expect(frame[1]).toBe(512); // Held final frame 9, column 1.
    else expect(frame[5] + frame[7] / 2).toBeCloseTo(32);

    await vi.advanceTimersByTimeAsync(1000);
    drawImage.mockClear();
    ctx.fillRect.mockClear();
    await vi.advanceTimersByTimeAsync(100);
    expect(drawImage).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(64);
    if (lowGraphics) {
      expect(drawImage).not.toHaveBeenCalled();
      const canvas = document.querySelector<HTMLCanvasElement>(".win-tier-fx")!;
      expect(Number(canvas.style.opacity)).toBeGreaterThan(0);
      expect(Number(canvas.style.opacity)).toBeLessThan(1);
    } else expect(drawImage.mock.calls.length).toBeGreaterThan(1);
    expect(ctx.fillRect).not.toHaveBeenCalled();
  } finally {
    run.skip();
    spy.mockRestore();
  }
});

test("hiding the document releases a pending tier animation without another frame", async () => {
  vi.useFakeTimers();
  const hidden = vi.spyOn(document, "hidden", "get").mockReturnValue(false);
  const host = document.createElement("div");
  document.body.append(host);
  try {
    const run = playWinTierFx({
      host, tile: null, plan: { tier: "t1" }, tiers: { def, images: new Map([["a.webp", new Image()]]) },
      lowGraphics: true, reducedMotion: false,
    });
    expect(document.querySelector(".win-tier-fx")).not.toBeNull();
    hidden.mockReturnValue(true);
    document.dispatchEvent(new Event("visibilitychange"));
    await run.done;
    expect(document.querySelector(".win-tier-fx")).toBeNull();
    expect(vi.getTimerCount()).toBe(0);
  } finally {
    hidden.mockRestore();
  }
});
