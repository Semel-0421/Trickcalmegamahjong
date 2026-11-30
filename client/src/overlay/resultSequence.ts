import { winFxLabel, type WinFxPlan } from "../scene/winFxTier";
import { loadWinFx, loopGlow, resolveWinFx, visibleLayers } from "./winTierFx";

const LINE_MS = 150;
const HAN_MS = 400;
const POINTS_MS = 500;
const SHAKE_MS = 300;
/** A tap this soon after the sequence finished is the same gesture, not the "continue" tap. */
const DOUBLE_TAP_GUARD_MS = 350;
const STAMP_CROP = { x: 60, y: 0, w: 392, h: 200 };

export interface ResultSequenceOptions {
  layer: HTMLElement;
  plan: WinFxPlan | null;
  reducedMotion: boolean;
  next: () => void;
}
export interface ResultSequence {
  /** Hides the pieces and plays the order of docs/design/27 6b; call once the dialog is on screen. */
  start(): void;
  /** One tap finishes the sequence, the next tap continues. */
  tap(): void;
}

/** The stamp box: text label always (accessible and the fallback), a canvas on top when the sheet is loaded. */
export function resultStamp(plan: WinFxPlan): HTMLElement {
  const stamp = document.createElement("span");
  stamp.className = "result-stamp";
  stamp.setAttribute("role", "img");
  const label = winFxLabel(plan);
  stamp.setAttribute("aria-label", label);
  stamp.textContent = label;
  return stamp;
}

function playStamp(stamp: HTMLElement, plan: WinFxPlan, timers: Set<ReturnType<typeof setInterval>>, final: boolean): void {
  const tiers = resolveWinFx(plan.tier);
  const layer = tiers && visibleLayers(tiers.def, plan.variant, false).find(l => l.id.startsWith("stamp"));
  const image = layer && tiers.images.get(layer.sheet);
  if (!layer || !image) return;
  const canvas = document.createElement("canvas");
  canvas.width = STAMP_CROP.w;
  canvas.height = STAMP_CROP.h;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const draw = (frame: number) => {
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(
      image, (frame % layer.cols) * layer.w + STAMP_CROP.x, Math.floor(frame / layer.cols) * layer.h + STAMP_CROP.y,
      STAMP_CROP.w, STAMP_CROP.h, 0, 0, canvas.width, canvas.height,
    );
  };
  draw(layer.frames - 1);
  stamp.replaceChildren(canvas);
  if (final) return;
  let frame = 0;
  draw(0);
  const id = setInterval(() => {
    draw(++frame);
    if (frame >= layer.frames - 1) { clearInterval(id); timers.delete(id); }
  }, 1000 / layer.fps);
  timers.add(id);
}

export function resultSequence(o: ResultSequenceOptions): ResultSequence {
  const { layer, plan } = o;
  let phase: "idle" | "running" | "done" = "idle";
  let doneAt = 0;
  let advanced = false;
  const timeouts = new Set<ReturnType<typeof setTimeout>>();
  const intervals = new Set<ReturnType<typeof setInterval>>();
  const q = <T extends HTMLElement>(sel: string) => layer.querySelector<T>(sel);
  const lines = () => [...layer.querySelectorAll<HTMLElement>(".yaku-lines li")];
  const han = () => q(".result-han");
  const points = () => q(".result-points");
  const stamp = () => q(".result-stamp");
  const fmt = (el: HTMLElement | null, value: number) => {
    if (el) el.textContent = value.toLocaleString("ko-KR");
  };
  const final = (el: HTMLElement | null) => fmt(el, Number(el?.dataset.value ?? 0));
  const later = (ms: number, fn: () => void) => {
    const id = setTimeout(() => { timeouts.delete(id); fn(); }, ms);
    timeouts.add(id);
  };
  const countUp = (el: HTMLElement | null, ms: number) => {
    if (!el) return;
    const to = Number(el.dataset.value ?? 0);
    const t0 = Date.now();
    const id = setInterval(() => {
      const k = Math.min(1, (Date.now() - t0) / ms);
      fmt(el, Math.round(to * k));
      if (k >= 1) { clearInterval(id); intervals.delete(id); }
    }, 16);
    intervals.add(id);
  };
  const shake = () => {
    if (o.reducedMotion) return;
    const panel = q(".hand-result");
    panel?.classList.add("result-shake");
    later(SHAKE_MS, () => panel?.classList.remove("result-shake"));
  };
  const finish = () => {
    timeouts.forEach(clearTimeout);
    intervals.forEach(clearInterval);
    timeouts.clear();
    intervals.clear();
    lines().forEach(li => li.classList.remove("seq-hidden"));
    final(han());
    final(points());
    const s = stamp();
    if (s && plan && s.classList.contains("seq-hidden")) {
      s.classList.remove("seq-hidden");
      playStamp(s, plan, intervals, true);
    }
    q(".hand-result")?.classList.remove("result-shake");
    phase = "done";
    doneAt = Date.now();
  };
  return {
    start() {
      if (phase !== "idle") return;
      const win = q(".result-win .tile");
      const glow = q<HTMLCanvasElement>(".result-glow");
      if (win && glow && !o.reducedMotion) void loadWinFx("t1").then(t => { if (t) loopGlow(glow, win, t); });
      if (o.reducedMotion) { finish(); return; }
      phase = "running";
      const list = lines();
      list.forEach(li => li.classList.add("seq-hidden"));
      fmt(han(), 0);
      fmt(points(), 0);
      stamp()?.classList.add("seq-hidden");
      list.forEach((li, i) => later(i * LINE_MS, () => li.classList.remove("seq-hidden")));
      const t1 = list.length * LINE_MS + 100;
      later(t1, () => countUp(han(), HAN_MS));
      later(t1 + HAN_MS, () => countUp(points(), POINTS_MS));
      later(t1 + HAN_MS + POINTS_MS, () => {
        const s = stamp();
        if (s && plan) {
          s.classList.remove("seq-hidden");
          playStamp(s, plan, intervals, false);
          shake();
        }
        later(SHAKE_MS, finish);
      });
    },
    tap() {
      if (phase === "running") finish();
      else if (phase === "done" && !advanced && Date.now() - doneAt >= DOUBLE_TAP_GUARD_MS) {
        advanced = true;
        o.next();
      }
    },
  };
}
