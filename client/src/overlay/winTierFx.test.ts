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
