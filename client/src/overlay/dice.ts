import type { Seat } from "../protocol/Seat";

export interface DiceInfo {
  rolls: [[number, number], [number, number]];
  roller: Seat;
  dealer: Seat;
  break_at: Seat;
}

/** Later hands: the dealer's wall-break roll. */
export interface BreakDiceInfo {
  roll: [number, number];
  dealer: Seat;
  break_at: Seat;
}

export const DICE_MS = 1500;
export const BREAK_DICE_MS = 1200;
const TUMBLE_MS = 700;
const FACES = ["⚀", "⚁", "⚂", "⚃", "⚄", "⚅"];
const SIDE = ["나", "오른쪽", "맞은편", "왼쪽"];

const face = (n: number) => FACES[Math.min(6, Math.max(1, n)) - 1];

export const reducedMotion = (): boolean =>
  typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches;

/** Seat as seen from `mySeat`: seats count counterclockwise, so +1 is on my right. */
export function sideName(seat: Seat, mySeat: Seat): string {
  return SIDE[(seat - mySeat + 4) % 4];
}

export function diceCaption(dice: DiceInfo, mySeat: Seat): string {
  return dice.dealer === mySeat
    ? "내가 친입니다"
    : `${sideName(dice.dealer, mySeat)} 플레이어가 친입니다`;
}

export function breakCaption(dice: BreakDiceInfo, mySeat: Seat): string {
  const where = dice.break_at === mySeat ? "내 앞" : `${sideName(dice.break_at, mySeat)} 앞`;
  return `${where} 패산에서 시작합니다`;
}

/**
 * Two dice rolls decide the first dealer. Shown as a 2D overlay over the table stage for
 * about 1.5 s; with reduced motion the dice do not tumble, they just appear.
 */
export function showDice(
  host: () => HTMLElement | null,
  dice: DiceInfo,
  mySeat: Seat,
  ms = DICE_MS,
): Promise<void> {
  return present(host, [...dice.rolls[0], ...dice.rolls[1]], diceCaption(dice, mySeat), ms);
}

/** The dealer's wall-break dice of a later hand: one pair, a short presentation. */
export function showBreakDice(
  host: () => HTMLElement | null,
  dice: BreakDiceInfo,
  mySeat: Seat,
  ms = BREAK_DICE_MS,
): Promise<void> {
  return present(host, dice.roll, breakCaption(dice, mySeat), ms);
}

function present(
  host: () => HTMLElement | null,
  values: number[],
  finalCaption: string,
  ms: number,
): Promise<void> {
  // The overlay is removed first, then the caller goes on: it never lingers over the deal.
  const done = new Promise<void>(resolve => setTimeout(() => { node.remove(); resolve(); }, ms));
  // The stage may not be mounted when the first update arrives; fall back to the viewport.
  const stage = host();
  const calm = reducedMotion();
  const rect = stage
    ? stage.getBoundingClientRect()
    : { left: 0, top: 0, width: window.innerWidth, height: window.innerHeight };
  const node = document.createElement("div");
  node.className = "dice-overlay";
  node.style.left = `${rect.left}px`;
  node.style.width = `${rect.width}px`;
  node.style.top = `${rect.top + rect.height * (rect.height > 480 ? 0.42 : 0.5)}px`; // open felt between the score plate and the near wall
  const title = document.createElement("div");
  title.className = "dice-title";
  title.textContent = "주사위";
  const row = document.createElement("div");
  row.className = "dice-row";
  const cells = values.map((v, i) => {
    const cell = document.createElement("span");
    cell.className = "dice-face";
    cell.textContent = face(calm ? v : 1 + ((i * 2 + 3) % 6));
    row.append(cell);
    if (i === 1 && values.length > 2) {
      const gap = document.createElement("span");
      gap.className = "dice-gap";
      row.append(gap);
    }
    return cell;
  });
  const caption = document.createElement("div");
  caption.className = "dice-caption";
  caption.textContent = calm ? finalCaption : "";
  node.append(title, row, caption);
  if (calm) node.classList.add("dice-calm");
  node.style.setProperty("--dice-ms", `${ms}ms`);
  document.body.append(node);

  if (!calm) {
    const timer = setInterval(() => {
      cells.forEach(cell => (cell.textContent = face(1 + Math.floor(Math.random() * 6))));
    }, 80);
    setTimeout(() => {
      clearInterval(timer);
      cells.forEach((cell, i) => (cell.textContent = face(values[i])));
      caption.textContent = finalCaption;
    }, TUMBLE_MS);
  }
  return done;
}
