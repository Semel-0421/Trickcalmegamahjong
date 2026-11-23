const namespace = "http://www.w3.org/2000/svg";
const suits = ["만", "통", "삭"];
const honors = ["동", "남", "서", "북", "백", "발", "중"];

/** 바롱's disguise ids: 136 + kind is how a disguised river tile is shown to other seats. */
const DISGUISE_BASE = 136;

export function tileKind(id: number): number {
  if (id >= DISGUISE_BASE && id < DISGUISE_BASE + 34) return id - DISGUISE_BASE;
  return Math.floor(id / 4);
}

export function isRed(id: number): boolean {
  return id === 16 || id === 52 || id === 88;
}

export function tileLabel(kind: number): string {
  return kind < 27 ? `${kind % 9 + 1}${suits[Math.floor(kind / 9)]}` : honors[kind - 27];
}

const RED_CELL: Record<number, number> = { 16: 34, 52: 35, 88: 36 };
const ATLAS_COLS = 8;
const ATLAS_ROWS = 5;

/** Atlas cell: kind 0..33, red fives 34..36, back 37. */
export function atlasCell(id: number, back = false): number {
  if (back) return 37;
  return RED_CELL[id] ?? tileKind(id);
}

/** Painted tile face from the public (or dev-only private) atlas. */
export function tileFace(
  id: number,
  { back = false, sideways = false, dim = false } = {},
): HTMLElement {
  const cell = atlasCell(id, back);
  const face = document.createElement("span");
  face.classList.add("tile", "tile-face");
  if (sideways) face.classList.add("tile-sideways");
  if (dim) face.classList.add("tile-dim");
  if (back) {
    face.classList.add("tile-back");
    face.setAttribute("aria-hidden", "true");
  } else {
    const label = tileLabel(tileKind(id));
    face.setAttribute("role", "img");
    face.setAttribute("aria-label", isRed(id) ? `${label} (적)` : label);
    if (isRed(id)) face.classList.add("tile-red");
  }
  const col = cell % ATLAS_COLS;
  const row = Math.floor(cell / ATLAS_COLS);
  face.style.backgroundPosition = `${(col / (ATLAS_COLS - 1)) * 100}% ${(row / (ATLAS_ROWS - 1)) * 100}%`;
  return face;
}

export function tileSvg(
  id: number,
  { back = false, sideways = false, dim = false } = {},
): SVGSVGElement {
  const svg = document.createElementNS(namespace, "svg");
  svg.setAttribute("viewBox", "0 0 32 44");
  svg.classList.add("tile");
  if (sideways) svg.classList.add("tile-sideways");
  if (dim) svg.classList.add("tile-dim");
  const rect = document.createElementNS(namespace, "rect");
  rect.setAttribute("x", "1");
  rect.setAttribute("y", "1");
  rect.setAttribute("width", "30");
  rect.setAttribute("height", "42");
  rect.setAttribute("rx", "4");
  svg.append(rect);
  if (back) {
    svg.classList.add("tile-back");
    svg.setAttribute("aria-hidden", "true");
    return svg;
  }

  const kind = tileKind(id);
  const label = tileLabel(kind);
  const red = isRed(id);
  svg.setAttribute("role", "img");
  svg.classList.add(`tile-suit-${Math.floor(kind / 9)}`);
  if (red) svg.classList.add("tile-red");
  const title = document.createElementNS(namespace, "title");
  title.textContent = red ? `${label} (적)` : label;
  const text = document.createElementNS(namespace, "text");
  text.setAttribute("x", "16");
  text.setAttribute("y", "27");
  text.setAttribute("text-anchor", "middle");
  text.textContent = label;
  svg.prepend(title);
  svg.append(text);
  return svg;
}
