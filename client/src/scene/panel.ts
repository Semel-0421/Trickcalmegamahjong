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
};

const SIZE = 512;
const GOLD = "#e0b44a";
const IVORY = "#fff3d6";

/** Draws the center panel texture. Each score sits at its owner's edge, facing them. */
export function drawPanel(canvas: HTMLCanvasElement, info: PanelInfo): void {
  canvas.width = SIZE;
  canvas.height = SIZE;
  let ctx: CanvasRenderingContext2D | null = null;
  try {
    ctx = canvas.getContext("2d");
  } catch {
    ctx = null;
  }
  if (!ctx) return;
  ctx.clearRect(0, 0, SIZE, SIZE);
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";

  ctx.fillStyle = IVORY;
  ctx.font = "700 74px system-ui, sans-serif";
  ctx.fillText(info.round, SIZE / 2, SIZE / 2 - 30);
  ctx.font = "600 34px system-ui, sans-serif";
  ctx.fillStyle = GOLD;
  ctx.fillText(`남은 ${info.wallRemaining}`, SIZE / 2, SIZE / 2 + 28);
  ctx.fillStyle = IVORY;
  ctx.font = "600 28px system-ui, sans-serif";
  ctx.fillText(`본장 ${info.honba} · 공탁 ${info.sticks}`, SIZE / 2, SIZE / 2 + 68);

  for (let seat = 0; seat < 4; seat++) {
    const rel = (seat - info.me + 4) % 4; // 0 bottom, 1 right, 2 top, 3 left
    ctx.save();
    ctx.translate(SIZE / 2, SIZE / 2);
    ctx.rotate(-(rel * Math.PI) / 2);
    ctx.translate(0, SIZE / 2 - 48);
    ctx.fillStyle = info.riichi[seat] ? "#ff8a80" : IVORY;
    ctx.font = "700 40px system-ui, sans-serif";
    ctx.fillText(info.scores[seat].toLocaleString("ko-KR"), 0, 0);
    if (info.riichi[seat]) drawRiichiStick(ctx, -46);
    ctx.restore();

    const dealer = seat === info.dealer;
    const acting = (info.acting ?? []).includes(seat);
    const glow = acting ? (info.glow ?? 1) : 0;
    ctx.save();
    ctx.translate(SIZE / 2, SIZE / 2);
    ctx.rotate(-(rel * Math.PI) / 2);
    ctx.translate(SIZE / 2 - 78, SIZE / 2 - 78);
    ctx.beginPath();
    ctx.arc(0, 0, (dealer ? 36 : 30) + glow * 8, 0, Math.PI * 2);
    if (glow > 0) {
      ctx.shadowColor = "#fff1a8";
      ctx.shadowBlur = 16 + 28 * glow;
    }
    ctx.fillStyle = acting ? "#fff6c8" : dealer ? GOLD : "#2c2416";
    ctx.fill();
    ctx.lineWidth = acting ? 6 : 3;
    ctx.strokeStyle = acting ? "#fff8d8" : GOLD;
    ctx.stroke();
    ctx.shadowBlur = 0;
    ctx.fillStyle = acting || dealer ? "#231a05" : IVORY;
    ctx.font = "700 30px system-ui, sans-serif";
    ctx.fillText(info.winds[seat], 0, dealer ? -8 : 0);
    if (dealer) {
      ctx.font = "700 16px system-ui, sans-serif";
      ctx.fillText("친", 0, 16);
    }
    ctx.restore();
  }
}

/** Riichi stick slot on the declarer's edge, drawn in that seat's rotated frame. */
export const STICK = { width: 190, height: 18 };
function drawRiichiStick(ctx: CanvasRenderingContext2D, y: number): void {
  const { width, height } = STICK;
  ctx.save();
  ctx.fillStyle = "#fbf7ec";
  ctx.strokeStyle = "#00000055";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.roundRect?.(-width / 2, y - height / 2, width, height, height / 2);
  ctx.fill();
  ctx.stroke();
  ctx.fillStyle = "#c22d38";
  ctx.beginPath();
  ctx.arc(0, y, height * 0.32, 0, Math.PI * 2);
  ctx.fill();
  ctx.restore();
}
