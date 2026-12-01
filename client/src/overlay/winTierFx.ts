import type { WinFxKey, WinFxPlan } from "../scene/winFxTier";

/** 2D canvas player for the tile-anchored win effects of docs/design/27 (no three.js). */
export interface FxLayer {
  id: string;
  sheet: string;
  frames: number;
  cols: number;
  fps: number;
  blend: "add" | "normal";
  start: number;
  w: number;
  h: number;
  anchor?: [number, number];
  /** Frame width divided by tile width. */
  scale?: number;
  variant?: "haneman" | "baiman";
}
export interface FxTierDef {
  duration: number;
  layers: FxLayer[];
  shake?: { start: number; power: number };
}
export type FxManifest = Record<WinFxKey, FxTierDef>;
export interface LoadedFxTier { def: FxTierDef; images: Map<string, CanvasImageSource> }

const BASE = `${import.meta.env.BASE_URL}fx/win/`;
const loaded = new Map<WinFxKey, LoadedFxTier>();
const loading = new Map<WinFxKey, Promise<LoadedFxTier | null>>();
let manifest: Promise<FxManifest | null> | undefined;

function loadManifest(): Promise<FxManifest | null> {
  manifest ??= fetch(`${BASE}manifest.json`).then(r => (r.ok ? (r.json() as Promise<FxManifest>) : null)).catch(() => null);
  return manifest;
}

function loadImage(url: string): Promise<HTMLImageElement> {
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => reject(new Error(url));
    image.src = url;
  });
}

/** Loads one tier's sheets once. Resolves null on any failure so callers fall back. */
export function loadWinFx(key: WinFxKey): Promise<LoadedFxTier | null> {
  let pending = loading.get(key);
  if (!pending) {
    pending = loadManifest().then(async m => {
      const def = m?.[key];
      if (!def) return null;
      const sheets = [...new Set(def.layers.map(l => l.sheet))];
      const images = await Promise.all(sheets.map(sheet => loadImage(BASE + sheet)));
      const tier = { def, images: new Map(sheets.map((s, i) => [s, images[i]] as const)) };
      loaded.set(key, tier);
      return tier;
    }).catch(() => { loading.delete(key); return null; });
    loading.set(key, pending);
  }
  return pending;
}

/** t1 and t2 right away (table start); t3 and t4 in the background once those are in. */
export function preloadWinFx(): void {
  if (typeof Image === "undefined" || typeof fetch === "undefined") return;
  void Promise.all([loadWinFx("t1"), loadWinFx("t2")]).then(() => {
    void loadWinFx("t3");
    void loadWinFx("t4");
  });
}

/** The tier's sheets when loaded, else t1's (and the missing tier starts loading); null when nothing is ready. */
export function resolveWinFx(key: WinFxKey): LoadedFxTier | null {
  const hit = loaded.get(key);
  if (hit) return hit;
  void loadWinFx(key);
  return loaded.get("t1") ?? null;
}

/** Layers to draw: matching variant only, and no 'front' in low-graphics mode. */
export function visibleLayers(def: FxTierDef, variant: WinFxPlan["variant"], lowGraphics: boolean): FxLayer[] {
  return def.layers.filter(l => (!l.variant || l.variant === variant) && !(lowGraphics && l.id === "front"));
}

/** Frame index at `t` seconds, null before the layer starts or after a non-stamp layer ends. */
export function layerFrame(layer: FxLayer, t: number, loop = false): number | null {
  const lt = t - layer.start;
  if (lt < 0) return null;
  const f = Math.floor(lt * layer.fps);
  if (loop) return f % layer.frames;
  if (f < layer.frames) return f;
  return layer.id.startsWith("stamp") ? layer.frames - 1 : null;
}

/** Draws one frame so the sheet's anchor lands on the centre of `tile` (coordinates of ctx). */
export function drawLayer(
  ctx: CanvasRenderingContext2D, image: CanvasImageSource, layer: FxLayer, frame: number,
  tile: { x: number; y: number; w: number }, minWidth = 0,
): void {
  const [ax, ay] = layer.anchor ?? [0.5, 0.7];
  const dw = Math.max(tile.w * (layer.scale ?? 8), minWidth);
  const dh = (dw * layer.h) / layer.w;
  ctx.globalCompositeOperation = layer.blend === "add" ? "lighter" : "source-over";
  ctx.drawImage(
    image, (frame % layer.cols) * layer.w, Math.floor(frame / layer.cols) * layer.h, layer.w, layer.h,
    tile.x - dw * ax, tile.y - dh * ay, dw, dh,
  );
  ctx.globalCompositeOperation = "source-over";
}

/** Union of every layer's frame, relative to the tile centre (the anchor point). */
export function fxBounds(layers: FxLayer[], tileW: number, minWidth: number): { l: number; t: number; r: number; b: number } {
  let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
  for (const layer of layers) {
    const [ax, ay] = layer.anchor ?? [0.5, 0.7];
    const dw = Math.max(tileW * (layer.scale ?? 8), minWidth);
    const dh = (dw * layer.h) / layer.w;
    l = Math.min(l, -dw * ax); r = Math.max(r, dw * (1 - ax));
    t = Math.min(t, -dh * ay); b = Math.max(b, dh * (1 - ay));
  }
  return layers.length ? { l, t, r, b } : { l: 0, t: 0, r: 0, b: 0 };
}

/** Shifts the anchor so the whole union frame (stamp included) stays inside width x height. When the frame is larger
 * than the host on an axis it stays on the tile (overflowing) instead of being re-centred away from it. */
export function clampAnchor(
  x: number, y: number, bounds: { l: number; t: number; r: number; b: number }, width: number, height: number,
): { x: number; y: number } {
  const fit = (p: number, lo: number, hi: number, size: number) => {
    if (hi - lo >= size) return 0;
    if (p + lo < 0) return -(p + lo);
    if (p + hi > size) return size - (p + hi);
    return 0;
  };
  return { x: x + fit(x, bounds.l, bounds.r, width), y: y + fit(y, bounds.t, bounds.b, height) };
}

/** Where the stamp lands (s), slightly after the pillar peaks. Applied in code so the manifest stays untouched. */
export const STAMP_AT: Record<WinFxKey, number> = { t1: 0.35, t2: 0.45, t3: 0.55, t4: 0.65 };
const DIM_ALPHA: Record<WinFxKey, number> = { t1: 0, t2: 0, t3: 0.35, t4: 0.55 };
const SHAKE: Record<WinFxKey, { px: number; dur: number }> = {
  t1: { px: 0, dur: 0 }, t2: { px: 3, dur: 0.3 }, t3: { px: 7, dur: 0.35 }, t4: { px: 14, dur: 0.35 },
};
const FLASH_S = 0.08;
const smooth = (x: number) => { const c = Math.min(1, Math.max(0, x)); return c * c * (3 - 2 * c); };

/** The stamp layers start at STAMP_AT[tier]; every other layer keeps its manifest start. */
export function layerWithTiming(layer: FxLayer, tier: WinFxKey): FxLayer {
  return layer.id.startsWith("stamp") ? { ...layer, start: STAMP_AT[tier] } : layer;
}

/** Screen dim alpha: 0.25 s ease-in, 0.3 s ease-out ending at `end`, never a hard cut. */
export function dimAlpha(tier: WinFxKey, t: number, end: number): number {
  return DIM_ALPHA[tier] * Math.min(smooth(t / 0.25), smooth((end - t) / 0.3));
}

/** Shake amplitude in px at `t`: 0 for t1 and outside the short decaying window after the stamp impact. */
export function shakeAmplitude(tier: WinFxKey, t: number): number {
  const { px, dur } = SHAKE[tier];
  const k = (t - STAMP_AT[tier]) / (dur || 1);
  return px > 0 && k >= 0 && k < 1 ? px * (1 - k) ** 2 : 0;
}

/** White flash alpha (t3 and t4 only): 0.08 s fade starting at the stamp impact. */
export function flashAlpha(tier: WinFxKey, t: number): number {
  if (tier !== "t3" && tier !== "t4") return 0;
  const k = (t - STAMP_AT[tier]) / FLASH_S;
  return k >= 0 && k < 1 ? 0.7 * (1 - k) : 0;
}

/** Sound hook (set by the table to its Sfx); `rise` fires when the effect starts, `impact` at the stamp. */
export interface WinFxSound { winFx(kind: "rise" | "impact", tier: WinFxKey, duration?: number): void }
let sound: WinFxSound | null = null;
export function setWinFxSound(s: WinFxSound | null): void { sound = s; }

export interface PlayOptions {
  host: HTMLElement;
  /** Winning tile in viewport coordinates; null centres the effect on the host. */
  tile: DOMRect | null;
  plan: WinFxPlan;
  tiers: LoadedFxTier;
  lowGraphics: boolean;
  reducedMotion: boolean;
}
export interface FxRun { done: Promise<void>; skip(): void }

/** Plays one tier on a canvas covering `host`. Tap skips; the canvas and any shake are always cleaned up. */
export function playWinTierFx(o: PlayOptions): FxRun {
  const { def } = o.tiers;
  const tierKey = o.plan.tier;
  const layers = visibleLayers(def, o.plan.variant, o.lowGraphics).map(l => layerWithTiming(l, tierKey));
  const impactAt = STAMP_AT[tierKey];
  let rose = false;
  let hit = false;
  const hostRect = o.host.getBoundingClientRect();
  const width = Math.max(1, hostRect.width);
  const height = Math.max(1, hostRect.height);
  const dpr = Math.min(globalThis.devicePixelRatio || 1, 2);
  const canvas = document.createElement("canvas");
  canvas.className = "win-tier-fx";
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  Object.assign(canvas.style, {
    // Fixed on the body over the host's box with a top z-index, so the effect draws above every other layer
    // (cut-ins, "론" text, the presentation strip) whatever stacking context the host sits in.
    position: "fixed", left: `${hostRect.left}px`, top: `${hostRect.top}px`, width: `${width}px`, height: `${height}px`,
    zIndex: "2147483000", pointerEvents: "auto", touchAction: "manipulation",
  });
  canvas.setAttribute("aria-hidden", "true");
  document.body.append(canvas);
  const ctx = canvas.getContext("2d");
  const tile = o.tile
    ? { x: o.tile.left - hostRect.left + o.tile.width / 2, y: o.tile.top - hostRect.top + o.tile.height / 2, w: o.tile.width }
    : { x: width / 2, y: height * 0.6, w: width / 20 };
  if (o.tile) {
    const shifted = clampAnchor(tile.x, tile.y, fxBounds(layers, tile.w, Math.min(width, height * 1.2) * 0.28), width, height);
    tile.x = shifted.x;
    tile.y = shifted.y;
  }
  const total = def.duration;
  const originalTransform = o.host.style.transform;
  let finish!: () => void;
  const done = new Promise<void>(resolve => { finish = resolve; });
  let frameId = 0;
  let ended = false;
  const start = performance.now();
  const end = () => {
    if (ended) return;
    ended = true;
    cancelAnimationFrame(frameId);
    canvas.remove();
    o.host.style.transform = originalTransform;
    finish();
  };
  const tick = (now: number) => {
    if (ended) return;
    const t = (now - start) / 1000;
    if (t >= total + 0.3) return end();
    if (!rose) { rose = true; sound?.winFx("rise", tierKey, impactAt); }
    if (!hit && t >= impactAt) { hit = true; sound?.winFx("impact", tierKey); }
    if (ctx) {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);
      const a = dimAlpha(tierKey, t, total + 0.3);
      if (a > 0) {
        ctx.fillStyle = `rgba(0,0,0,${a})`;
        ctx.fillRect(0, 0, width, height);
      }
      for (const layer of layers) {
        const f = layerFrame(layer, t);
        const image = o.tiers.images.get(layer.sheet);
        if (f !== null && image) drawLayer(ctx, image, layer, f, tile, Math.min(width, height * 1.2) * 0.28);
      }
      const flash = o.reducedMotion ? 0 : flashAlpha(tierKey, t);
      if (flash > 0) {
        ctx.fillStyle = `rgba(255,255,255,${flash})`;
        ctx.fillRect(0, 0, width, height);
      }
    }
    const amp = o.reducedMotion ? 0 : shakeAmplitude(tierKey, t);
    if (amp > 0) {
      o.host.style.transform = `translate(${(Math.random() - 0.5) * 2 * amp}px, ${(Math.random() - 0.5) * 2 * amp}px)`;
    } else {
      o.host.style.transform = originalTransform;
    }
    frameId = requestAnimationFrame(tick);
  };
  canvas.addEventListener("pointerdown", end);
  frameId = requestAnimationFrame(tick);
  return { done, skip: end };
}
