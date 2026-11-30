import type { Event } from "../protocol/Event";
import type { Meld } from "../protocol/Meld";
import type { PlayerView } from "../protocol/PlayerView";
import type { RiverTile } from "../protocol/RiverTile";
import type { Seat } from "../protocol/Seat";
import type { TileId } from "../protocol/TileId";
import { tileKind } from "../tiles";
import { sidewaysFlags } from "./riverSideways";

export type Zone = "wall" | "hand" | "draw" | "river" | "meld" | "dora" | "dead" | "stick";

/**
 * One tile on the table. Table units: 1.0 = one tile width, y is up, my seat is at +z.
 * Zones `hand` and `draw` are standing tiles, every other zone is flat (the scene decides).
 * `rotY` is the seat rotation only; a `sideways` tile adds a quarter turn on top.
 */
export type Slot = {
  tile: TileId | null;
  zone: Zone;
  seat: Seat;
  pos: [number, number, number];
  rotY: number;
  faceUp: boolean;
  sideways: boolean;
  dim: boolean;
  /** A river tile that declared riichi: tinted blue (public-test hint request). */
  riichiMark?: boolean;
  /** Uniform mesh scale; my own hand is drawn larger than the rest. */
  scale: number;
};

export const LIVE_WALL = 122;
export const DEAD_WALL = 14;
const WALL_SIDE = 34;
const HAND_Z = 16.2;
const HAND_X0 = -8;
const MELD_X0 = 11.5;
/** Flat melds are drawn at river size so a call stays as readable as a discard. */
export const MELD_SCALE = 1.45;
/** Meld row: its far edge stays inside the hand row (HAND_Z) and its near edge outside the wall. */
const MELD_Z = 14.8;
const MELD_GAP = 0.3;
/** Pushed out from 12.6 so three full river rows fit between the panel and the wall. */
export const WALL_Z = 13;
/** Flat discards, large enough to read beside the 10.5-wide center panel. */
export const RIVER_SCALE = 1.45;
/** Left and right edges meet. A sideways tile is 1.4 wide and uses that length. */
const RIVER_GAP = 0;
const RIVER_ROW = 1.4 * RIVER_SCALE + 0.04;
/** Rows of 6; the lane between the panel edge (5.25) and the first row holds the riichi stick. */
export const RIVER_EDGE = 5.95;
const RIVER_Z = RIVER_EDGE + (1.4 * RIVER_SCALE) / 2;
const STICK_Z = 5.6;
const STICK_SCALE = 1.2;
/** Rows of the river; discards past 18 keep extending the last row so the wall is never reached. */
const RIVER_ROWS = 3;
const FLAT_Y = 0.35;
const STAND_Y = 0.7;
/** My concealed hand is drawn bigger, like the reference games, so it stays readable. */
export const MY_HAND_SCALE = 1.3;
const MY_HAND_Z = 17.2;

/** Camera of the table scene, shared with tests that check what stays in view. */
export const TABLE_CAMERA = {
  position: [0, 40, 29] as [number, number, number],
  lookAt: [0, 0, 2] as [number, number, number],
  fovWide: 33,
  fovNarrow: 50,
  /** Below this aspect ratio the narrow (taller) field of view is used. */
  narrowBelow: 1.5,
  /**
   * Phone landscape (canvas shorter than `maxHeight` px): a wider field of view and a nearer look-at point
   * lift the table so my third river row stays above the DOM hand row (plan 20, user decision 2026-11-29).
   * Tilt = atan(38 / (29 - 3.4)) = 56.0 deg. PC and tablets keep the values above.
   */
  phone: { maxHeight: 480, fov: 36, position: [0, 38, 29] as [number, number, number], lookAt: [0, 0, 3.4] as [number, number, number] },
};

/** Field of view and look-at point for a canvas of this size (phone landscape differs from the rest). */
export function cameraFor(width: number, height: number): { fov: number; position: [number, number, number]; lookAt: [number, number, number] } {
  const aspect = width / height;
  if (height < TABLE_CAMERA.phone.maxHeight && aspect >= TABLE_CAMERA.narrowBelow) {
    return { fov: TABLE_CAMERA.phone.fov, position: TABLE_CAMERA.phone.position, lookAt: TABLE_CAMERA.phone.lookAt };
  }
  return { fov: aspect < TABLE_CAMERA.narrowBelow ? TABLE_CAMERA.fovNarrow : TABLE_CAMERA.fovWide, position: TABLE_CAMERA.position, lookAt: TABLE_CAMERA.lookAt };
}

type Layout = Map<string, Slot>;
type Quad<T> = [T, T, T, T];

export function place(me: Seat, seat: Seat, x: number, y: number, z: number, rel = (seat - me + 4) % 4) {
  const [px, pz] = rel === 0 ? [x, z] : rel === 1 ? [z, -x] : rel === 2 ? [-x, -z] : [-z, x];
  return { pos: [px, y, pz] as [number, number, number], rotY: (rel * Math.PI) / 2 };
}

function slot(
  me: Seat, seat: Seat, zone: Zone, tile: TileId | null, x: number, y: number, z: number,
  faceUp: boolean, extra: { sideways?: boolean; dim?: boolean; riichiMark?: boolean; rel?: number; scale?: number } = {},
): Slot {
  const { pos, rotY } = place(me, seat, x, y, z, extra.rel);
  return {
    tile, zone, seat, pos, rotY, faceUp, sideways: extra.sideways ?? false, dim: extra.dim ?? false,
    ...(extra.riichiMark ? { riichiMark: true } : {}),
    scale: extra.scale ?? 1,
  };
}

function meldTiles(m: Meld): TileId[] {
  return Object.values(m)[0].tiles;
}

function meldCalled(m: Meld): TileId | null {
  const body = Object.values(m)[0] as { called?: TileId };
  return body.called ?? null;
}

/**
 * Where the wall is broken: the wall in front of seat `seat`, `stacks` stacks (the dice sum)
 * counted from that wall's right end as its owner sees it. Dealing starts at the next stack.
 * The server puts it in every view (`view.wall_break`).
 */
export type WallBreak = { seat: Seat; stacks: number };

/** First physical ring slot (0..135) that is dealt; 0 when the break is unknown. */
export function wallStartSlot(me: Seat, brk?: WallBreak): number {
  if (!brk) return 0;
  const rel = (brk.seat - me + 4) % 4;
  const side = (4 - rel) % 4;
  return side * WALL_SIDE + 2 * Math.min(brk.stacks, WALL_SIDE / 2 - 1);
}

/** Physical position of ring slot `ring` (0 = first tile dealt), counted from the break. */
function wallSlot(me: Seat, ring: number, start: number, tile: TileId | null, zone: Zone, faceUp: boolean): Slot {
  const s = (start + ring) % (LIVE_WALL + DEAD_WALL);
  const side = Math.floor(s / WALL_SIDE);
  const within = s % WALL_SIDE;
  const col = within >> 1;
  const layer = 1 - (within & 1); // the top tile of a stack goes first
  return slot(me, me, zone, tile, 8 - col, FLAT_Y + layer * 0.7, WALL_Z, faceUp, { rel: (4 - side) % 4 });
}

export type RiverPlacement = { x: number; z: number; row: number; col: number; side: boolean };

/**
 * Seat-local placement of every river entry (index-aligned with `river`; null for a called tile, which moved to
 * a meld). Called tiles are skipped, so the column count only advances for tiles still lying in the river.
 * Rows of 6, packed from the left (a sideways riichi tile takes 1.4 width); the last row keeps extending.
 */
export function riverPlacements(river: readonly RiverTile[]): Array<RiverPlacement | null> {
  const flags = sidewaysFlags(river);
  const out: Array<RiverPlacement | null> = river.map(() => null);
  const kept = river.map((r, i) => ({ r, i })).filter(({ r }) => r.called_by === null);
  for (let row = 0; row < Math.min(RIVER_ROWS, Math.ceil(kept.length / 6)); row++) {
    const tiles = kept.slice(row * 6, row === RIVER_ROWS - 1 ? undefined : row * 6 + 6);
    let x = -(6 * RIVER_SCALE) / 2;
    tiles.forEach(({ i }, col) => {
      const side = flags[i];
      const w = (side ? 1.4 : 1) * RIVER_SCALE;
      out[i] = { x: x + w / 2, z: RIVER_Z + row * RIVER_ROW, row, col, side };
      x += w + RIVER_GAP;
    });
  }
  return out;
}

/** Seat-local position of the standing draw tile (right of the hand) for a hand of `handSize` tiles, mine or not. */
export function drawPlacement(handSize: number, mine: boolean): { x: number; y: number; z: number; scale: number } {
  if (mine) {
    const k = MY_HAND_SCALE;
    return { x: (HAND_X0 + handSize + 0.5) * k, y: STAND_Y * k, z: MY_HAND_Z, scale: k };
  }
  return { x: HAND_X0 + (handSize % 3 === 2 ? handSize - 1 : handSize) + 0.5, y: STAND_Y, z: HAND_Z, scale: 1 };
}

export function layout(view: PlayerView, wallBreak: WallBreak | undefined = view.wall_break): Layout {
  const me = view.seat;
  const start = wallStartSlot(me, wallBreak);
  const out: Layout = new Map();

  // wall: live tiles keep their ring slot, so a draw removes exactly one key
  const live = view.wall_remaining;
  for (let j = 0; j < live; j++) {
    const s = LIVE_WALL - live + j;
    out.set(`w${s}`, wallSlot(me, s, start, null, "wall", false));
  }
  const indicators = view.dora_indicators.slice(0, 5);
  for (let d = 0; d < DEAD_WALL; d++) {
    const k = d >= 4 && d % 2 === 0 ? (d - 4) / 2 : -1;
    const s = LIVE_WALL + d;
    if (k >= 0 && k < indicators.length) {
      out.set(`t${indicators[k]}`, wallSlot(me, s, start, indicators[k], "dora", true));
    } else {
      out.set(`d${d}`, wallSlot(me, s, start, null, "dead", false));
    }
  }

  for (let seat = 0; seat < 4; seat++) {
    // melds from the right edge towards the left
    let cursor = MELD_X0;
    for (const meld of view.melds[seat]) {
      const called = meldCalled(meld);
      const body = Object.values(meld)[0] as { from?: Seat };
      // Owner's view, left to right: 상가, then 대면 in the middle, 하가 on the right.
      // The cursor walks right to left, so the rightmost tile is drawn first.
      const ltr = meldTiles(meld).filter(id => id !== called);
      if (called !== null && body.from !== undefined) {
        const source = (body.from - seat + 4) % 4;
        ltr.splice(source === 3 ? 0 : source === 2 ? 1 : ltr.length, 0, called);
      }
      const closed = "Ankan" in meld;
      ltr.reverse().forEach((id, index) => {
        const sideways = called === id;
        const scale = MELD_SCALE * (sideways ? 1.18 : 1);
        const w = (sideways ? 1.4 : 1) * scale;
        const faceUp = !(closed && (index === 0 || index === ltr.length - 1));
        out.set(`t${id}`, slot(me, seat, "meld", id, cursor - w / 2, FLAT_Y + (sideways ? 0.04 : 0), MELD_Z, faceUp, { sideways, scale }));
        cursor -= w;
      });
      cursor -= MELD_GAP;
    }

    // river: placements come from `riverPlacements`, shared with scene/tableCoords.ts.
    const river = view.rivers[seat];
    riverPlacements(river).forEach((p, i) => {
      if (!p) return;
      out.set(
        `t${river[i].tile}`,
        slot(me, seat, "river", river[i].tile, p.x, FLAT_Y, p.z, true,
          { sideways: p.side, dim: river[i].tsumogiri, riichiMark: p.side, scale: RIVER_SCALE }),
      );
    });

    // exactly one 3D riichi stick lies in front of the declarer's river, beside the center panel
    if (view.riichi[seat]) out.set(`s${seat}`, slot(me, seat, "stick", null, 0, 0.22, STICK_Z, true, { scale: STICK_SCALE }));

    // hand
    if (seat === me) {
      const hand = [...view.my_hand].sort((a, b) => a - b);
      const k = MY_HAND_SCALE;
      hand.forEach((id, i) => {
        out.set(`t${id}`, slot(me, seat, "hand", id, (HAND_X0 + i) * k, STAND_Y * k, MY_HAND_Z, true, { scale: k }));
      });
      if (view.my_draw !== null) {
        const d = drawPlacement(hand.length, true);
        out.set(`t${view.my_draw}`, slot(me, seat, "draw", view.my_draw, d.x, d.y, d.z, true, { scale: d.scale }));
      }
    } else {
      const n = view.others_hand_sizes[seat];
      for (let i = 0; i < n; i++) {
        const isDraw = n % 3 === 2 && i === n - 1;
        out.set(
          `h${seat}-${i}`,
          slot(me, seat, isDraw ? "draw" : "hand", null, HAND_X0 + i + (isDraw ? 0.5 : 0), STAND_Y, HAND_Z, false),
        );
      }
    }
  }
  return out;
}

// ---- applying one event to a view (used for the intermediate layouts of a burst) ----

function removeMine(v: PlayerView, ids: TileId[]): void {
  let hand = v.my_hand.slice();
  let draw = v.my_draw;
  let fromHand = 0;
  for (const id of ids) {
    if (draw === id) draw = null;
    else {
      const i = hand.indexOf(id);
      if (i >= 0) {
        hand.splice(i, 1);
        fromHand++;
      }
    }
  }
  if (draw !== null && fromHand > 0) {
    hand = hand.concat(draw).sort((a, b) => a - b);
    draw = null;
  }
  v.my_hand = hand;
  v.my_draw = draw;
}

function grow(v: PlayerView, seat: Seat, n: number): void {
  const sizes = v.others_hand_sizes.slice() as Quad<number>;
  sizes[seat] += n;
  v.others_hand_sizes = sizes;
}

function setQuad<T>(q: Quad<T>, seat: Seat, value: T): Quad<T> {
  const copy = q.slice() as Quad<T>;
  copy[seat] = value;
  return copy;
}

export function applyEvent(view: PlayerView, event: Event): PlayerView {
  const v: PlayerView = { ...view, legal_actions: [] };
  if ("WallBreakRolled" in event) {
    const { roll, break_at } = event.WallBreakRolled;
    v.wall_break = { seat: break_at, stacks: roll[0] + roll[1] };
  } else if ("DiceRolled" in event) {
    const { rolls, break_at } = event.DiceRolled;
    v.wall_break = { seat: break_at, stacks: rolls[1][0] + rolls[1][1] };
  } else if ("Dealt" in event) {
    const { dealer, hands, dora_indicator } = event.Dealt;
    v.dealer = dealer;
    const mine = hands[view.seat];
    const hasDraw = view.seat === dealer;
    v.my_hand = hasDraw ? mine.slice(0, -1) : mine.slice();
    v.my_draw = hasDraw && mine.length > 0 ? mine[mine.length - 1] : null;
    v.others_hand_sizes = [0, 1, 2, 3].map(s => (s === dealer ? 14 : 13)) as Quad<number>;
    v.melds = [[], [], [], []];
    v.rivers = [[], [], [], []];
    v.riichi = [false, false, false, false];
    v.dora_indicators = [dora_indicator];
    v.wall_remaining = LIVE_WALL - (14 + 13 * 3);
  } else if ("Drew" in event) {
    const { seat, tile } = event.Drew;
    grow(v, seat, 1);
    if (seat === view.seat) v.my_draw = tile;
    v.wall_remaining = Math.max(0, view.wall_remaining - 1);
  } else if ("DrewHidden" in event) {
    grow(v, event.DrewHidden.seat, 1);
    v.wall_remaining = Math.max(0, view.wall_remaining - 1);
  } else if ("Discarded" in event) {
    const { seat, tile, tsumogiri, riichi } = event.Discarded;
    grow(v, seat, -1);
    if (seat === view.seat) removeMine(v, [tile]);
    v.rivers = setQuad(view.rivers, seat, view.rivers[seat].concat({
      tile, tsumogiri, riichi_declare: riichi, called_by: null,
    }));
  } else if ("Called" in event) {
    const { seat, meld } = event.Called;
    const tiles = meldTiles(meld);
    const melds = view.melds[seat].slice();
    if ("Chi" in meld || "Pon" in meld || "Daiminkan" in meld) {
      const m = Object.values(meld)[0] as { called: TileId; from: Seat };
      grow(v, seat, "Daiminkan" in meld ? -3 : -2);
      if (seat === view.seat) removeMine(v, tiles.filter(t => t !== m.called));
      const river = view.rivers[m.from].slice();
      for (let i = river.length - 1; i >= 0; i--) {
        if (river[i].tile === m.called && river[i].called_by === null) {
          river[i] = { ...river[i], called_by: seat };
          break;
        }
      }
      v.rivers = setQuad(view.rivers, m.from, river);
      melds.push(meld);
    } else if ("Kakan" in meld) {
      grow(v, seat, -1);
      const k = tileKind(tiles[0]);
      const at = melds.findIndex(x => "Pon" in x && tileKind(x.Pon.tiles[0]) === k);
      const old = at >= 0 ? meldTiles(melds[at]) : [];
      const added = tiles.find(t => !old.includes(t));
      if (seat === view.seat && added !== undefined) removeMine(v, [added]);
      if (at >= 0) melds[at] = meld;
      else melds.push(meld);
    } else {
      grow(v, seat, -4);
      if (seat === view.seat) removeMine(v, tiles);
      melds.push(meld);
    }
    v.melds = setQuad(view.melds, seat, melds);
  } else if ("DoraRevealed" in event) {
    v.dora_indicators = view.dora_indicators.concat(event.DoraRevealed);
  } else if ("RiichiAccepted" in event) {
    const { seat } = event.RiichiAccepted;
    v.riichi = setQuad(view.riichi, seat, true);
    v.deposits = view.deposits + 1;
    v.scores = setQuad(view.scores, seat, view.scores[seat] - 1000);
  }
  return v;
}

/** Mesh pose derived from a slot: standing tiles stay upright, table tiles lie face up/down. */
export type Pose = { x: number; y: number; z: number; rx: number; ry: number; s: number };

export const lerp = (a: number, b: number, k: number) => a + (b - a) * k;

export function slotPose(slot: Slot): Pose {
  const standing = slot.zone === "hand" || slot.zone === "draw";
  const rx = standing || slot.zone === "stick" ? 0 : slot.faceUp ? -Math.PI / 2 : Math.PI / 2;
  return {
    x: slot.pos[0], y: slot.pos[1], z: slot.pos[2], rx,
    ry: slot.rotY + (slot.sideways ? Math.PI / 2 : 0), s: slot.scale,
  };
}
