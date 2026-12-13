import { lowSpecOn } from "../ui/settings";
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
const loaded = new Map<string, LoadedFxTier>();
const loading = new Map<string, Promise<LoadedFxTier | null>>();

// Mobile sheets keep the same grid and display size, with half-size cells on each axis.
export function mobileTier(def: FxTierDef): FxTierDef {
  return { ...def, layers: def.layers.filter(layer => layer.id !== "front").map(layer => ({
    ...layer, sheet: "mobile/" + layer.sheet, w: layer.w / 2, h: layer.h / 2,
  })) };
}

export function loadedWinFx(key: WinFxKey): LoadedFxTier | undefined {
  return loaded.get(lowSpecOn() ? "mobile/" + key : key);
}
let manifest: Promise<FxManifest | null> | undefined;

function loadManifest(): Promise<FxManifest | null> {
  manifest ??= fetch(`${BASE}manifest.json`).then(r => (r.ok ? (r.json() as Promise<FxManifest>) : null)).catch(() => null);
  return manifest;
}

const inFlight = new Map<string, Promise<CanvasImageSource>>();

function loadImage(url: string): Promise<CanvasImageSource> {
  const pending = inFlight.get(url);
  if (pending) return pending;
  const request = decodeSheet(url).finally(() => inFlight.delete(url));
  inFlight.set(url, request);
  return request;
}

async function decodeSheet(url: string): Promise<CanvasImageSource> {
  // HTMLImageElement.decode() still allows a lazy WebP decode in the first
  // canvas commit. Give the rasterizer ready pixels on budget devices.
  if (url.startsWith(BASE + "mobile/") && typeof createImageBitmap === "function") {
    try {
      const response = await fetch(url);
      if (response.ok) return await createImageBitmap(await response.blob());
    } catch {
      // Keep the image path for browsers without WebP bitmap support.
    }
  }
  return new Promise((resolve, reject) => {
    const image = new Image();
    image.decoding = "async";
    image.onload = () => {
      // Decode off the animation path. A failed decode can still fall back to drawImage.
      if (url.startsWith(BASE + "mobile/") && image.decode) void image.decode().then(() => resolve(image), () => resolve(image));
      else resolve(image);
    };
    image.onerror = () => reject(new Error(url));
    image.src = url;
  });
}

/** Loads one tier's sheets once. Resolves null on any failure so callers fall back. */
export function loadWinFx(key: WinFxKey): Promise<LoadedFxTier | null> {
  const mobile = lowSpecOn();
  const cacheKey = mobile ? "mobile/" + key : key;
  let pending = loading.get(cacheKey);
  if (!pending) {
    pending = loadManifest().then(async m => {
      const source = m?.[key];
      if (!source) return null;
      const def = mobile ? mobileTier(source) : source;
      const sheets = [...new Set(def.layers.filter(l => l.id.startsWith("stamp")).map(l => l.sheet))];
      const images = await Promise.all(sheets.map(sheet => loadImage(BASE + sheet)));
      const tier = { def, images: new Map(sheets.map((s, i) => [s, images[i]] as const)) };
      loaded.set(cacheKey, tier);
      return tier;
    }).catch(() => { loading.delete(cacheKey); return null; });
    loading.set(cacheKey, pending);
  }
  return pending;
}

// Keep only the common mobile back sheet (~6.6 MiB). Other particle sheets expire with the win.
function warmCommonBack(tier: LoadedFxTier | null): void {
  if (!tier || !lowSpecOn() || typeof requestIdleCallback !== "function") return;
  const sheet = tier.def.layers.find(l => l.id === "back")?.sheet;
  if (!sheet?.startsWith("mobile/") || tier.images.has(sheet)) return;
  requestIdleCallback(() => {
    if (document.hidden || !lowSpecOn() || tier.images.has(sheet)) return;
    void loadImage(BASE + sheet).then(image => tier.images.set(sheet, image)).catch(() => {});
  });
}

/** Prepare common stamps first and stagger less frequent decodes on budget devices. */
export function preloadWinFx(): void {
  if (typeof Image === "undefined" || typeof fetch === "undefined") return;
  if (lowSpecOn()) {
    void loadWinFx("t1").then(tier => {
      warmCommonBack(tier);
      return loadWinFx("t2");
    }).then(() => loadWinFx("t3")).then(() => loadWinFx("t4"));
  } else {
    void Promise.all([loadWinFx("t1"), loadWinFx("t2")]).then(() => {
      void loadWinFx("t3");
      void loadWinFx("t4");
    });
  }
}

/** The tier's sheets when loaded, else t1's (and the missing tier starts loading); null when nothing is ready. */
export function resolveWinFx(key: WinFxKey): LoadedFxTier | null {
  const hit = loadedWinFx(key);
  if (hit) return hit;
  void loadWinFx(key);
  const fallback = loadedWinFx("t1");
  // Never label a higher-scoring hand with the fallback mangan stamp.
  return fallback ? { ...fallback, def: { ...fallback.def, layers: fallback.def.layers.filter(l => !l.id.startsWith("stamp")) } } : null;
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
const SHAKE: Record<WinFxKey, { px: number; dur: number }> = {
  t1: { px: 0, dur: 0 }, t2: { px: 3, dur: 0.3 }, t3: { px: 7, dur: 0.35 }, t4: { px: 14, dur: 0.35 },
};

/** The stamp layers start at STAMP_AT[tier]; every other layer keeps its manifest start. */
export function layerWithTiming(layer: FxLayer, tier: WinFxKey): FxLayer {
  return layer.id.startsWith("stamp") ? { ...layer, start: STAMP_AT[tier] } : layer;
}

/** Shake amplitude in px at `t`: 0 for t1 and outside the short decaying window after the stamp impact. */
export function shakeAmplitude(tier: WinFxKey, t: number): number {
  const { px, dur } = SHAKE[tier];
  const k = (t - STAMP_AT[tier]) / (dur || 1);
  return px > 0 && k >= 0 && k < 1 ? px * (1 - k) ** 2 : 0;
}

/** Sound hook (set by the table to its Sfx); `rise` fires when the effect starts, `impact` at the stamp. */
export interface WinFxSound { winFx(kind: "rise" | "impact", tier: WinFxKey, duration?: number): void }
let sound: WinFxSound | null = null;
export function setWinFxSound(s: WinFxSound | null): void { sound = s; }

export interface PlayOptions {
  host: HTMLElement;
  hostRect?: DOMRect;
  /** Winning tile in viewport coordinates; null centres the effect on the host. */
  tile: DOMRect | null;
  plan: WinFxPlan;
  tiers: LoadedFxTier;
  lowGraphics: boolean;
  reducedMotion: boolean;
}
export interface FxRun { done: Promise<void>; skip(): void }

/** Keep the large particle sheets local to this win so four decoded tiers never stay pinned. */
export function playWinTierFx(o: PlayOptions): FxRun {
  const { def } = o.tiers;
  const tierKey = o.plan.tier;
  const layers = visibleLayers(def, o.plan.variant, o.lowGraphics)
    .filter(l => !o.reducedMotion || l.id.startsWith("stamp"))
    .map(l => layerWithTiming(l, tierKey));
  const images = new Map(o.tiers.images);
  for (const layer of layers) {
    if (!images.has(layer.sheet)) {
      void loadImage(BASE + layer.sheet).then(image => images.set(layer.sheet, image)).catch(() => {});
    }
  }
  const impactAt = STAMP_AT[tierKey];
  let rose = false;
  let hit = false;
  const hostRect = o.hostRect ?? o.host.getBoundingClientRect();
  const width = Math.max(1, hostRect.width);
  const height = Math.max(1, hostRect.height);
  const dpr = o.lowGraphics ? 1 : Math.min(globalThis.devicePixelRatio || 1, 2);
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
  const minWidth = Math.min(width, height * 1.2) * 0.28;
  const stamps = layers.filter(l => l.id.startsWith("stamp"));
  const particles = layers.filter(l => !l.id.startsWith("stamp"));
  const stamp = { ...tile, ...clampAnchor(tile.x, tile.y, fxBounds(stamps, tile.w, minWidth), width, height) };
  const scale = o.plan.variant === "baiman" ? 1.22 : 1;
  const light = { ...tile, w: tile.w * scale };
  const total = def.duration;
  const originalTransform = o.host.style.transform;
  let finish!: () => void;
  const done = new Promise<void>(resolve => { finish = resolve; });
  let frameId = 0;
  let ended = false;
  const start = performance.now();
  const onVisibility = () => { if (document.hidden) end(); };
  const end = () => {
    if (ended) return;
    ended = true;
    document.removeEventListener("visibilitychange", onVisibility);
    cancelAnimationFrame(frameId);
    canvas.remove();
    o.host.style.transform = originalTransform;
    finish();
  };
  const frames = new Map<FxLayer, number>();
  let shaking = false;
  ctx?.setTransform(dpr, 0, 0, dpr, 0, 0);
  const render = (t: number) => {
    if (!ctx) return;
    let changed = false;
    let hasParticles = false;
    for (const layer of layers) {
      const frame = !images.has(layer.sheet) ? null
        : o.reducedMotion ? (t >= impactAt ? layer.frames - 1 : null) : layerFrame(layer, t);
      if (frame !== (frames.get(layer) ?? null)) {
        if (frame === null) frames.delete(layer);
        else frames.set(layer, frame);
        changed = true;
      }
      if (frame !== null && !layer.id.startsWith("stamp")) hasParticles = true;
    }
    if (hasParticles && o.tile) {
      const x = o.tile.left - hostRect.left + o.tile.width / 2;
      const y = o.tile.top - hostRect.top + o.tile.height / 2;
      const w = o.tile.width * scale;
      if (x !== light.x || y !== light.y || w !== light.w) {
        Object.assign(light, { x, y, w });
        changed = true;
      }
    }
    // Fade the composited mobile canvas, keeping the last stamp cached during
    // the handoff to the yakuman video instead of repainting it every tick.
    const alpha = Math.min(1, (total + 0.3 - t) / 0.3);
    if (o.lowGraphics && t > total) canvas.style.opacity = String(alpha);
    if (!changed && (o.lowGraphics || t <= total || !frames.size)) return;
    ctx.clearRect(0, 0, width, height);
    if (!o.lowGraphics) ctx.globalAlpha = alpha;
    for (const layer of particles) {
      const f = frames.get(layer);
      const image = images.get(layer.sheet);
      if (f != null && image) drawLayer(ctx, image, layer, f, light, minWidth * scale);
    }
    // Feather the square sprite boundary before drawing the independently positioned stamp.
    if (hasParticles) {
      const size = Math.max(light.w * (particles[0].scale ?? 8), minWidth * scale);
      const y = light.y - size * ((particles[0].anchor?.[1] ?? .7) - .5);
      const fade = ctx.createRadialGradient(light.x, y, size * .34, light.x, y, size * .5);
      fade.addColorStop(0, "black");
      fade.addColorStop(1, "transparent");
      ctx.globalCompositeOperation = "destination-in";
      ctx.fillStyle = fade;
      ctx.fillRect(light.x - size / 2, y - size / 2, size, size);
      ctx.globalCompositeOperation = "source-over";
    }
    for (const layer of stamps) {
      const f = frames.get(layer);
      const image = images.get(layer.sheet);
      if (f != null && image) drawLayer(ctx, image, layer, f, stamp, minWidth);
    }
  };
  const tick = (now: number) => {
    if (ended) return;
    const t = (now - start) / 1000;
    if (t >= total + 0.3) return end();
    if (!rose) { rose = true; sound?.winFx("rise", tierKey, impactAt); }
    if (!hit && t >= impactAt) { hit = true; sound?.winFx("impact", tierKey); }
    render(t);
    const amp = o.reducedMotion ? 0 : shakeAmplitude(tierKey, t);
    if (amp > 0) {
      shaking = true;
      o.host.style.transform = `translate(${(Math.random() - 0.5) * 2 * amp}px, ${(Math.random() - 0.5) * 2 * amp}px)`;
    } else if (shaking) {
      shaking = false;
      o.host.style.transform = originalTransform;
    }
    frameId = requestAnimationFrame(tick);
  };
  canvas.addEventListener("pointerdown", end);
  document.addEventListener("visibilitychange", onVisibility);
  if (document.hidden) end();
  else frameId = requestAnimationFrame(tick);
  return { done, skip: end };
}
