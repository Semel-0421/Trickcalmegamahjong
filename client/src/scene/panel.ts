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
export const MIN_FONT = 58;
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

function pill(ctx: CanvasRenderingContext2D, x: number, y: number, w: number, h: number): void {
  const r = h / 2;
  ctx.beginPath();
  ctx.arc(x - w / 2 + r, y, r, Math.PI / 2, Math.PI * 1.5);
  ctx.arc(x + w / 2 - r, y, r, Math.PI * 1.5, Math.PI / 2);
  ctx.closePath();
}

/** Text with a dark outline so it keeps contrast on the felt, the backing and the river lights. */
function label(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, font: string, fill: string): void {
  ctx.font = font;
  ctx.lineJoin = "round";
  ctx.lineWidth = 7;
  ctx.strokeStyle = "rgba(4, 12, 10, 0.85)";
  ctx.strokeText(text, x, y);
  ctx.fillStyle = fill;
  ctx.fillText(text, x, y);
}

/**
 * Draws the center panel texture. Each seat owns one edge strip facing it: score on the outer row,
 * then wind, dealer (친) and riichi markers. Round, wall count, honba and deposits sit in the middle.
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
  pill(ctx, BASE / 2, BASE / 2, BASE - 8, BASE - 8);
  ctx.fillStyle = "rgba(6, 18, 15, 0.86)";
  ctx.fill();
  ctx.lineWidth = 5;
  ctx.strokeStyle = "rgba(240, 199, 94, 0.9)";
  ctx.stroke();

  const font = (px: number, weight = 800) => `${weight} ${Math.max(px, MIN_FONT)}px ${FONT}`;
  label(ctx, info.round, BASE / 2, BASE / 2 - 87, font(62), IVORY);
  label(ctx, `남은 ${info.wallRemaining}`, BASE / 2, BASE / 2 - 29, font(MIN_FONT), GOLD);
  label(ctx, `본장 ${info.honba}`, BASE / 2, BASE / 2 + 29, font(MIN_FONT), IVORY);
  label(ctx, `공탁 ${info.sticks}`, BASE / 2, BASE / 2 + 87, font(MIN_FONT), IVORY);

  for (let seat = 0; seat < 4; seat++) {
    const rel = (seat - info.me + 4) % 4; // 0 bottom, 1 right, 2 top, 3 left
    const dealer = seat === info.dealer;
    const acting = (info.acting ?? []).includes(seat);
    const glow = acting ? (info.glow ?? 1) : 0;
    ctx.save();
    ctx.translate(BASE / 2, BASE / 2);
    ctx.rotate(-(rel * Math.PI) / 2);
    // score, outer row
    label(ctx, info.scores[seat].toLocaleString("ko-KR"), 0, BASE / 2 - 38, font(58), info.riichi[seat] ? RED : IVORY);
    // marker row: wind, dealer, riichi, centered as a group
    const items: { w: number; draw: (x: number) => void }[] = [];
    const y = BASE / 2 - 104;
    items.push({
      w: 72 + glow * 8,
      draw: x => {
        ctx.beginPath();
        ctx.arc(x, y, 36 + glow * 4, 0, Math.PI * 2);
        if (glow > 0) {
          ctx.shadowColor = "#fff1a8";
          ctx.shadowBlur = 12 + 24 * glow;
        }
        ctx.fillStyle = acting ? "#fff6c8" : dealer ? GOLD : "#2c2416";
        ctx.fill();
        ctx.shadowBlur = 0;
        ctx.lineWidth = acting ? 6 : 4;
        ctx.strokeStyle = acting ? "#fff8d8" : GOLD;
        ctx.stroke();
        ctx.font = font(MIN_FONT);
        ctx.fillStyle = acting || dealer ? "#231a05" : IVORY;
        ctx.fillText(info.winds[seat], x, y + 2);
      },
    });
    if (dealer) {
      items.push({
        w: 80,
        draw: x => {
          pill(ctx, x, y, 80, 62);
          ctx.fillStyle = "#c22d38";
          ctx.fill();
          ctx.lineWidth = 3;
          ctx.strokeStyle = "#ffd7d0";
          ctx.stroke();
          ctx.font = font(MIN_FONT);
          ctx.fillStyle = "#fff8e7";
          ctx.fillText("친", x, y + 2);
        },
      });
    }
    if (info.riichi[seat]) {
      items.push({
        w: 124,
        draw: x => {
          pill(ctx, x, y, 124, 62);
          ctx.fillStyle = "#fff8e7";
          ctx.fill();
          ctx.lineWidth = 4;
          ctx.strokeStyle = "#c22d38";
          ctx.stroke();
          ctx.font = font(MIN_FONT);
          ctx.fillStyle = "#c22d38";
          ctx.fillText("리치", x, y + 2);
        },
      });
    }
    const gap = 10;
    let x = -(items.reduce((sum, item) => sum + item.w, 0) + gap * (items.length - 1)) / 2;
    for (const item of items) {
      item.draw(x + item.w / 2);
      x += item.w + gap;
    }
    ctx.restore();
  }
}
