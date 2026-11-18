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
  /** My absolute seat; its score is drawn at the bottom edge. */
  me: number;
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
    ctx.font = "700 34px system-ui, sans-serif";
    ctx.fillText(`${info.winds[seat]} ${info.scores[seat].toLocaleString("ko-KR")}`, 0, 0);
    ctx.restore();
  }
}
