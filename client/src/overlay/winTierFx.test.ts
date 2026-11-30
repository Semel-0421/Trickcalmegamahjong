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
  const canvas = host.querySelector("canvas")!;
  expect(canvas).not.toBeNull();
  canvas.dispatchEvent(new Event("pointerdown"));
  await run.done;
  expect(host.querySelector("canvas")).toBeNull();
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
