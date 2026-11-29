/** Hybrid yakuman presentation: still images plus 2D effects (docs/design/24, sections 3, 5, 6). */
export type Vec3 = readonly [x: number, y: number, scale: number];
export type ShotTransition = "flash" | "invert" | "wipe";
export type Shot = {
  img: string;
  ms: number;
  pan?: { from: Vec3; to: Vec3 };
  /** Pan duration; defaults to the shot length (a shorter value freezes on the end frame). */
  panMs?: number;
  particles?: "embers" | "debris";
  /** `at` is a 0..1 position in the image; color is a palette key or a CSS color. */
  glow?: readonly { at: readonly [number, number]; color: string }[];
  shake?: "soft" | "hard";
  transitionIn?: ShotTransition;
};
export type ShotPalette = { main: string; sub: string };
export type YakumanMode = "video" | "hybrid";
export type LoadedShots = { images: HTMLImageElement[] };

export const SHOT_WAIT_MS = 1000;
const FLASH_MS = 220;

/** `?yakumanMode=video|hybrid`; anything else (or none) is the default, hybrid. */
export function yakumanMode(search: string = globalThis.location?.search ?? ""): YakumanMode {
  return new URLSearchParams(search).get("yakumanMode") === "video" ? "video" : "hybrid";
}

/** Start offset of every shot and the total length. */
export function shotTimeline(shots: readonly Shot[]): { starts: number[]; total: number } {
  const starts: number[] = [];
  let total = 0;
  for (const shot of shots) { starts.push(total); total += shot.ms; }
  return { starts, total };
}

const wait = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms));

/** Preloads every shot image; null if any fails or they are not all ready within SHOT_WAIT_MS. */
export function loadShots(shots: readonly Shot[] | undefined, baseUrl: string): Promise<LoadedShots | null> {
  if (!shots?.length) return Promise.resolve(null);
  const loads = shots.map(shot => new Promise<HTMLImageElement | null>(resolve => {
    const image = new Image();
    image.onload = () => resolve(image);
    image.onerror = () => resolve(null);
    image.src = `${baseUrl}fx/yakuman/${shot.img}.webp`;
  }));
  const all = Promise.all(loads).then(images =>
    images.every(image => image) ? { images: images as HTMLImageElement[] } : null);
  return Promise.race([all, wait(SHOT_WAIT_MS).then(() => null)]);
}

const vec = ([x, y, s]: Vec3) => `translate(${x * 100}%, ${y * 100}%) scale(${s})`;

function glowLayer(at: readonly [number, number], color: string, palette: ShotPalette): HTMLElement {
  const glow = document.createElement("div");
  glow.className = "yakuman-glow";
  const css = color === "main" ? palette.main : color === "sub" ? palette.sub : color;
  glow.style.background = `radial-gradient(circle at ${at[0] * 100}% ${at[1] * 100}%, ${css} 0, ${css}00 14%)`;
  return glow;
}

type Particle = { x: number; y: number; vx: number; vy: number; life: number; size: number };

/** One 2D canvas; returns a stop function. A missing 2D context (tests, odd browsers) just means no particles. */
function startParticles(canvas: HTMLCanvasElement, kind: "embers" | "debris", palette: ShotPalette): () => void {
  const ctx = canvas.getContext?.("2d");
  if (!ctx) return () => {};
  const w = (canvas.width = 640);
  const h = (canvas.height = 360);
  const count = kind === "embers" ? 90 : 60;
  const spawn = (): Particle => kind === "embers"
    ? { x: Math.random() * w, y: h + Math.random() * 20, vx: (Math.random() - 0.3) * 0.6, vy: -(0.5 + Math.random() * 1.2), life: 1, size: 1 + Math.random() * 2 }
    : (() => { const a = Math.random() * Math.PI * 2; const v = 2 + Math.random() * 5; return { x: w / 2, y: h / 2, vx: Math.cos(a) * v, vy: Math.sin(a) * v, life: 1, size: 2 + Math.random() * 4 }; })();
  const pool = Array.from({ length: count }, () => ({ ...spawn(), life: Math.random() }));
  let raf = 0;
  const step = () => {
    ctx.clearRect(0, 0, w, h);
    ctx.fillStyle = kind === "embers" ? palette.main : "#fff3c4";
    for (const p of pool) {
      p.x += p.vx; p.y += p.vy; p.life -= kind === "embers" ? 0.006 : 0.025;
      if (p.life <= 0) Object.assign(p, spawn());
      ctx.globalAlpha = Math.max(0, p.life);
      ctx.fillRect(p.x, p.y, p.size, p.size);
    }
    raf = requestAnimationFrame(step);
  };
  raf = requestAnimationFrame(step);
  return () => cancelAnimationFrame(raf);
}

/** Builds the stage and plays the shots; resolves after the last one (the caller waits for it or skips). */
export function playShots(stage: HTMLElement, shots: readonly Shot[], loaded: LoadedShots, palette: ShotPalette): { done: Promise<void>; stop: () => void } {
  const { starts } = shotTimeline(shots);
  const timers: ReturnType<typeof setTimeout>[] = [];
  let stopParticles = () => {};
  const flash = document.createElement("div");
  flash.className = "yakuman-flash";
  const canvas = document.createElement("canvas");
  canvas.className = "yakuman-particles";
  const view = document.createElement("div");
  view.className = "yakuman-shots";
  stage.append(view, canvas, flash);

  const show = (i: number) => {
    const shot = shots[i];
    const img = loaded.images[i].cloneNode() as HTMLImageElement;
    img.className = "yakuman-shot";
    img.alt = "";
    img.dataset.shot = shot.img;
    const frame = document.createElement("div");
    frame.className = "yakuman-shot-frame";
    frame.append(img, ...(shot.glow ?? []).map(g => glowLayer(g.at, g.color, palette)));
    if (shot.shake) frame.dataset.shake = shot.shake;
    view.replaceChildren(frame);
    stopParticles();
    stopParticles = shot.particles ? startParticles(canvas, shot.particles, palette) : () => {};
    canvas.style.display = shot.particles ? "" : "none";
    if (shot.pan) {
      frame.style.transform = vec(shot.pan.from);
      void frame.offsetWidth;
      frame.style.transition = `transform ${shot.panMs ?? shot.ms}ms cubic-bezier(.2,.7,.3,1)`;
      frame.style.transform = vec(shot.pan.to);
    }
    const t = shot.transitionIn;
    if (t === "flash" || t === "invert") {
      flash.dataset.kind = t;
      flash.style.animation = "none";
      void flash.offsetWidth;
      flash.style.animation = `yakuman-flash ${FLASH_MS}ms ease-out both`;
    } else if (t === "wipe") {
      frame.style.animation = `yakuman-wipe ${FLASH_MS * 2}ms ease-out both`;
    }
  };
  shots.forEach((_, i) => timers.push(setTimeout(() => show(i), starts[i])));
  const total = shotTimeline(shots).total;
  const done = new Promise<void>(resolve => timers.push(setTimeout(resolve, total)));
  const stop = () => { timers.forEach(clearTimeout); stopParticles(); };
  return { done, stop };
}
