export type PanelInfo = {
  /** e.g. "동1국" */
  round: string;
  wallRemaining: number;
  honba: number;
  /** Riichi sticks on the table. */
  sticks: number;
  /** Absolute seat order. Game scores as sent by the server (25,000,000 at the start by design). */
  scores: [number, number, number, number];
  /** Seat wind labels (동 남 서 북) per absolute seat. */
  winds: [string, string, string, string];
  riichi: [boolean, boolean, boolean, boolean];
  /** Absolute seat of the dealer (친). */
  dealer: number;
  /** My absolute seat; its score is drawn at the bottom edge. */
  me: number;
  /** Seats that must act now. Their wind badge glows. */
  acting?: number[];
  /** 0..1 pulse used while drawing the acting glow. */
  glow?: number;
  /** Canvas pixel size (square). Chosen by `panelTextureSize`; defaults to `BASE`. */
  size?: number;
};

/** Design grid: every coordinate below is in these units and scaled to the real canvas size. */
export const BASE = 512;
/** Smallest text drawn on the plate, in design units (see `panel.test.ts` for the CSS px equivalent). */
export const MIN_FONT = 55;
const MIN_SIZE = 512;
const MAX_SIZE = 2048;
const MAX_SIZE_LOW = 1024;

/**
 * Canvas side for a plate shown `displayPx` CSS px wide at `ratio` device pixels per CSS px:
 * the next power of two >= displayPx * ratio, clamped to 512..2048 (512..1024 on low-spec).
 * `clamped` is true when the clamp made the canvas smaller than the screen needs.
 */
export function panelTextureSize(displayPx: number, ratio: number, lowSpec: boolean): { size: number; clamped: boolean } {
  const need = Math.max(1, Math.ceil(displayPx * Math.max(1, ratio)));
  const max = lowSpec ? MAX_SIZE_LOW : MAX_SIZE;
  let size = MIN_SIZE;
  while (size < need && size < max) size *= 2;
  return { size, clamped: size < need };
}

const GOLD = "#f0c75e";
const IVORY = "#fff8e6";
const RED = "#ff7a70";
const FONT = "system-ui, sans-serif";
const SCORE_FONT = 56;

/** Approximate advance width of `text` at `px` (Hangul and CJK are square, digits ~0.62 em). Used for layout checks. */
export function textWidth(text: string, px: number): number {
  let em = 0;
  for (const ch of text) {
    if (/[ᄀ-ᇿ㄰-㆏가-힯一-鿿]/.test(ch)) em += 1;
    else if (ch === " ") em += 0.3;
    else if (ch === "," || ch === ".") em += 0.32;
    else em += 0.62;
  }
  return em * px;
}

export type PlateBox = { id: string; x: number; y: number; w: number; h: number };

const SCORE_Y = 224; // local frame: origin at plate center, +y toward the owner's edge
const MARK_Y = 163;
const MARK_H = 58;
const WIND_D = 68;
const DEALER_W = 66;
const RIICHI_W = 116;
const GAP = 6;
/** Center lines: round, remaining tiles, honba, deposits. */
const CENTER = [-93, -31, 31, 93];

type Mark = { kind: "wind" | "dealer" | "riichi"; w: number };

function marks(info: PanelInfo, seat: number): Mark[] {
  const out: Mark[] = [{ kind: "wind", w: WIND_D }];
  if (seat === info.dealer) out.push({ kind: "dealer", w: DEALER_W });
  if (info.riichi[seat]) out.push({ kind: "riichi", w: RIICHI_W });
  return out;
}

/** Rotates a local box (owner at bottom) to the canvas frame for relative seat `rel`. */
function toWorld(rel: number, id: string, x: number, y: number, w: number, h: number): PlateBox {
  const turns = ((rel % 4) + 4) % 4;
  let cx = x + w / 2, cy = y + h / 2, bw = w, bh = h;
  for (let i = 0; i < turns; i++) {
    // canvas.rotate(-90deg): (x, y) -> (y, -x)
    [cx, cy] = [cy, -cx];
    [bw, bh] = [bh, bw];
  }
  return { id, x: BASE / 2 + cx - bw / 2, y: BASE / 2 + cy - bh / 2, w: bw, h: bh };
}

/** Every text or badge box on the plate in canvas design units (checked for overlap in the unit test). */
export function plateBoxes(info: PanelInfo): PlateBox[] {
  const boxes: PlateBox[] = [];
  const lines = [info.round, `남은 ${info.wallRemaining}`, `본장 ${info.honba}`, `공탁 ${info.sticks}`];
  lines.forEach((text, i) => {
    const w = textWidth(text, MIN_FONT);
    boxes.push({ id: `center${i}`, x: BASE / 2 - w / 2, y: BASE / 2 + CENTER[i] - MIN_FONT * 0.45, w, h: MIN_FONT * 0.9 });
  });
  for (let seat = 0; seat < 4; seat++) {
    const rel = (seat - info.me + 4) % 4;
    const score = info.scores[seat].toLocaleString("ko-KR");
    const sw = textWidth(score, SCORE_FONT);
    boxes.push(toWorld(rel, `score${seat}`, -sw / 2, SCORE_Y - SCORE_FONT * 0.45, sw, SCORE_FONT * 0.9));
    const items = marks(info, seat);
    let x = -(items.reduce((sum, m) => sum + m.w, 0) + GAP * (items.length - 1)) / 2;
    for (const m of items) {
      boxes.push(toWorld(rel, `${m.kind}${seat}`, x, MARK_Y - MARK_H / 2, m.w, MARK_H));
      x += m.w + GAP;
    }
  }
  return boxes;
}

function rrect(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number, r: number): void {
  ctx.beginPath();
  ctx.moveTo(x + r, y);
  ctx.arcTo(x + w, y, x + w, y + h, r);
  ctx.arcTo(x + w, y + h, x, y + h, r);
  ctx.arcTo(x, y + h, x, y, r);
  ctx.arcTo(x, y, x + w, y, r);
  ctx.closePath();
}

function pill(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number): void {
  const r = h / 2;
  ctx.beginPath();
  ctx.arc(x - w / 2 + r, y, r, Math.PI / 2, Math.PI * 1.5);
  ctx.arc(x + w / 2 - r, y, r, Math.PI * 1.5, Math.PI / 2);
  ctx.closePath();
}

/** Text with a dark outline so it keeps contrast on the felt, the backing and the river lights. */
function label(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, px: number, fill: string): void {
  ctx.font = `800 ${px}px ${FONT}`;
  ctx.lineJoin = "round";
  ctx.lineWidth = 6;
  ctx.strokeStyle = "rgba(4, 12, 10, 0.85)";
  ctx.strokeText(text, x, y);
  ctx.fillStyle = fill;
  ctx.fillText(text, x, y);
}

/**
 * Draws the center panel texture. Each seat owns one edge strip facing it: score on the outer row,
 * then wind, dealer (친) and riichi markers. Round, wall count, honba and deposits sit in the middle,
 * one line each (positions come from the same constants as `plateBoxes`).
 */
export function drawPanel(canvas: HTMLCanvasElement, info: PanelInfo): void {
  const size = info.size ?? BASE;
  canvas.width = size;
  canvas.height = size;
  let ctx: CanvasRenderingContext2D | null = null;
  try {
    ctx = canvas.getContext("2d");
  } catch {
    ctx = null;
  }
  if (!ctx) return;
  ctx.setTransform(size / BASE, 0, 0, size / BASE, 0, 0);
  ctx.clearRect(0, 0, BASE, BASE);
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";

  // high-contrast backing
  rrect(ctx, 4, 4, BASE - 8, BASE - 8, 36);
  ctx.fillStyle = "rgba(6, 18, 15, 0.88)";
  ctx.fill();
  ctx.lineWidth = 5;
  ctx.strokeStyle = "rgba(240, 199, 94, 0.9)";
  ctx.stroke();

  const mid = BASE / 2;
  label(ctx, info.round, mid, mid + CENTER[0], MIN_FONT, IVORY);
  label(ctx, `남은 ${info.wallRemaining}`, mid, mid + CENTER[1], MIN_FONT, GOLD);
  label(ctx, `본장 ${info.honba}`, mid, mid + CENTER[2], MIN_FONT, IVORY);
  label(ctx, `공탁 ${info.sticks}`, mid, mid + CENTER[3], MIN_FONT, IVORY);

  for (let seat = 0; seat < 4; seat++) {
    const rel = (seat - info.me + 4) % 4; // 0 bottom, 1 right, 2 top, 3 left
    const dealer = seat === info.dealer;
    const acting = (info.acting ?? []).includes(seat);
    const glow = acting ? (info.glow ?? 1) : 0;
    ctx.save();
    ctx.translate(mid, mid);
    ctx.rotate(-(rel * Math.PI) / 2);
    label(ctx, info.scores[seat].toLocaleString("ko-KR"), 0, SCORE_Y, SCORE_FONT, info.riichi[seat] ? RED : IVORY);
    const items = marks(info, seat);
    let x = -(items.reduce((sum, m) => sum + m.w, 0) + GAP * (items.length - 1)) / 2;
    for (const m of items) {
      const cx = x + m.w / 2;
      const y = MARK_Y;
      if (m.kind === "wind") {
        ctx.beginPath();
        ctx.arc(cx, y, WIND_D / 2 - 2 + glow * 2, 0, Math.PI * 2);
        if (glow > 0) {
          ctx.shadowColor = "#fff1a8";
          ctx.shadowBlur = 10 + 20 * glow;
        }
        ctx.fillStyle = acting ? "#fff6c8" : dealer ? GOLD : "#2c2416";
        ctx.fill();
        ctx.shadowBlur = 0;
        ctx.lineWidth = acting ? 6 : 4;
        ctx.strokeStyle = acting ? "#fff8d8" : GOLD;
        ctx.stroke();
        ctx.font = `800 ${MIN_FONT}px ${FONT}`;
        ctx.fillStyle = acting || dealer ? "#231a05" : IVORY;
        ctx.fillText(info.winds[seat], cx, y + 2);
      } else {
        const dealerPill = m.kind === "dealer";
        pill(ctx, cx, y, m.w - 2, MARK_H - 2);
        ctx.fillStyle = dealerPill ? "#c22d38" : "#fff8e7";
        ctx.fill();
        ctx.lineWidth = 3;
        ctx.strokeStyle = dealerPill ? "#ffd7d0" : "#c22d38";
        ctx.stroke();
        ctx.font = `800 ${MIN_FONT}px ${FONT}`;
        ctx.fillStyle = dealerPill ? "#fff8e7" : "#c22d38";
        ctx.fillText(dealerPill ? "친" : "리치", cx, y + 2);
      }
      x += m.w + GAP;
    }
    ctx.restore();
  }
}
