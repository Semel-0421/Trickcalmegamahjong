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

/** Shifts the anchor so the whole union frame (stamp included) stays inside width x height; centres it when larger. */
export function clampAnchor(
  x: number, y: number, bounds: { l: number; t: number; r: number; b: number }, width: number, height: number,
): { x: number; y: number } {
  const fit = (p: number, lo: number, hi: number, size: number) => {
    if (hi - lo >= size) return size / 2 - (lo + hi) / 2 - p;
    if (p + lo < 0) return -(p + lo);
    if (p + hi > size) return size - (p + hi);
    return 0;
  };
  return { x: x + fit(x, bounds.l, bounds.r, width), y: y + fit(y, bounds.t, bounds.b, height) };
}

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
  const layers = visibleLayers(def, o.plan.variant, o.lowGraphics);
  const hostRect = o.host.getBoundingClientRect();
  const width = Math.max(1, hostRect.width);
  const height = Math.max(1, hostRect.height);
  const dpr = Math.min(globalThis.devicePixelRatio || 1, 2);
  const canvas = document.createElement("canvas");
  canvas.className = "win-tier-fx";
  canvas.width = Math.round(width * dpr);
  canvas.height = Math.round(height * dpr);
  Object.assign(canvas.style, {
    position: "absolute", inset: "0", width: "100%", height: "100%", pointerEvents: "auto", touchAction: "manipulation",
  });
  canvas.setAttribute("aria-hidden", "true");
  o.host.append(canvas);
  const ctx = canvas.getContext("2d");
  const tile = o.tile
    ? { x: o.tile.left - hostRect.left + o.tile.width / 2, y: o.tile.top - hostRect.top + o.tile.height / 2, w: o.tile.width }
    : { x: width / 2, y: height * 0.6, w: width / 20 };
  if (o.tile) {
    const shifted = clampAnchor(tile.x, tile.y, fxBounds(layers, tile.w, Math.min(width, height * 1.2) * 0.28), width, height);
    tile.x = shifted.x;
    tile.y = shifted.y;
  }
  const dims = o.plan.tier === "t3" || o.plan.tier === "t4";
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
    if (ctx) {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, width, height);
      if (dims) {
        const a = Math.min(t / 0.3, 1, Math.max(0, (total + 0.3 - t) / 0.3)) * 0.5;
        ctx.fillStyle = `rgba(0,0,0,${a})`;
        ctx.fillRect(0, 0, width, height);
      }
      for (const layer of layers) {
        const f = layerFrame(layer, t);
        const image = o.tiers.images.get(layer.sheet);
        if (f !== null && image) drawLayer(ctx, image, layer, f, tile, Math.min(width, height * 1.2) * 0.28);
      }
    }
    const shake = def.shake;
    if (shake && shake.power > 0 && !o.reducedMotion && t > shake.start && t < shake.start + 0.4) {
      const p = shake.power * 12;
      o.host.style.transform = `translate(${(Math.random() - 0.5) * p}px, ${(Math.random() - 0.5) * p}px)`;
    } else {
      o.host.style.transform = originalTransform;
    }
    frameId = requestAnimationFrame(tick);
  };
  canvas.addEventListener("pointerdown", end);
  frameId = requestAnimationFrame(tick);
  return { done, skip: end };
}

/** Repeats the t1 'back' layer on `canvas`, following `target`'s rect every frame. Returns stop(). */
export function loopGlow(canvas: HTMLCanvasElement, target: HTMLElement, tiers: LoadedFxTier, factor = 0.5): () => void {
  const layer = tiers.def.layers.find(l => l.id === "back");
  const image = layer && tiers.images.get(layer.sheet);
  const ctx = canvas.getContext("2d");
  if (!layer || !image || !ctx) return () => {};
  let id = 0;
  let stopped = false;
  const start = performance.now();
  const tick = (now: number) => {
    if (stopped || !canvas.isConnected) return;
    const host = canvas.getBoundingClientRect();
    const dpr = Math.min(globalThis.devicePixelRatio || 1, 2);
    if (canvas.width !== Math.round(host.width * dpr)) {
      canvas.width = Math.round(host.width * dpr);
      canvas.height = Math.round(host.height * dpr);
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, host.width, host.height);
    const r = target.getBoundingClientRect();
    const f = layerFrame({ ...layer, start: 0 }, (now - start) / 1000, true);
    if (f !== null && r.width > 0) {
      drawLayer(ctx, image, { ...layer, scale: (layer.scale ?? 8) * factor }, f,
        { x: r.left - host.left + r.width / 2, y: r.top - host.top + r.height / 2, w: r.width });
    }
    id = requestAnimationFrame(tick);
  };
  id = requestAnimationFrame(tick);
  return () => { stopped = true; cancelAnimationFrame(id); };
}
