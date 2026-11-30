import { Vector3 } from "three";
import type { PlayerView } from "../protocol/PlayerView";
import type { Seat } from "../protocol/Seat";
import { drawPlacement, place, riverPlacements, RIVER_SCALE } from "./layout";

/** World-space anchor of one tile on the table top: centre plus the corners of its face footprint. */
export type TileAnchor = { center: Vector3; corners: Vector3[] };

const FLAT_Y = 0.35;
const TILE_W = 1;
const TILE_H = 1.4;

function anchor(me: Seat, seat: Seat, x: number, y: number, z: number, w: number, h: number, flat: boolean, quarterTurn: boolean): TileAnchor {
  const { pos, rotY } = place(me, seat, x, y, z);
  const ry = rotY + (quarterTurn ? Math.PI / 2 : 0);
  const cos = Math.cos(ry), sin = Math.sin(ry);
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([sx, sy]) => {
    const lx = (sx * w) / 2;
    const ly = (sy * h) / 2;
    // flat tile: height runs along local z; standing tile: along y. Rotation about y turns the local x/z axes.
    const [dx, dy, dz] = flat ? [lx, 0, ly] : [lx, ly, 0];
    return new Vector3(pos[0] + dx * cos + dz * sin, pos[1] + dy, pos[2] - dx * sin + dz * cos);
  });
  return { center: new Vector3(...pos), corners };
}

/** Where the river tile at `index` (position in `view.rivers[seat]`) lies; null for a called tile. */
export function riverSlotAnchor(view: PlayerView, seat: Seat, index: number): TileAnchor | null {
  const p = riverPlacements(view.rivers[seat])[index];
  if (!p) return null;
  const s = RIVER_SCALE;
  // sideways tile: the quarter turn is already part of the footprint orientation
  return anchor(view.seat, seat, p.x, FLAT_Y, p.z, TILE_W * s, TILE_H * s, true, p.side);
}

/** Where the winning discard of `seat` lies: its newest river tile that is still in the river. */
export function lastDiscardAnchor(view: PlayerView, seat: Seat): TileAnchor | null {
  const river = view.rivers[seat];
  for (let i = river.length - 1; i >= 0; i--) if (river[i].called_by === null) return riverSlotAnchor(view, seat, i);
  return null;
}

/** Where the standing draw tile of `seat` is (the tile a tsumo winner just drew). */
export function drawSlotAnchor(view: PlayerView, seat: Seat): TileAnchor {
  const mine = seat === view.seat;
  const d = drawPlacement(mine ? view.my_hand.length : view.others_hand_sizes[seat], mine);
  return anchor(view.seat, seat, d.x, d.y, d.z, TILE_W * d.scale, TILE_H * d.scale, false, false);
}

/** Bounding box (viewport px relative to the canvas) of an anchor, projected with any world-to-canvas function. */
export function projectAnchor(a: TileAnchor, project: (world: Vector3) => { x: number; y: number }): { x: number; y: number; width: number; height: number } {
  const pts = [...a.corners, a.center].map(project);
  const xs = pts.map(p => p.x), ys = pts.map(p => p.y);
  const x = Math.min(...xs), y = Math.min(...ys);
  return { x, y, width: Math.max(...xs) - x, height: Math.max(...ys) - y };
}
