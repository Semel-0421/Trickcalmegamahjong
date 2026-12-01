import { describe, expect, it } from "vitest";
import { PerspectiveCamera, Vector3 } from "three";
import type { RiverTile } from "../protocol/RiverTile";
import { dealtView } from "./fixtures";
import { cameraFor, layout, riverPlacements, RIVER_SCALE } from "./layout";
import { drawSlotAnchor, lastDiscardAnchor, projectAnchor, riverSlotAnchor } from "./tableCoords";

const discard = (tile: number, extra: Partial<RiverTile> = {}): RiverTile =>
  ({ tile, tsumogiri: false, riichi_declare: false, called_by: null, ...extra }) as RiverTile;

const viewWith = (river: RiverTile[], seat = 1) => {
  const v = dealtView();
  const rivers = [[], [], [], []] as RiverTile[][];
  rivers[seat] = river;
  return { ...v, rivers: rivers as typeof v.rivers };
};

describe("tableCoords", () => {
  it("wraps rows of six and lets the last row keep extending", () => {
    const river = Array.from({ length: 20 }, (_, i) => discard(i));
    const p = riverPlacements(river);
    expect(p[0]).toMatchObject({ row: 0, col: 0 });
    expect(p[5]).toMatchObject({ row: 0, col: 5 });
    expect(p[6]).toMatchObject({ row: 1, col: 0 });
    expect(p[12]).toMatchObject({ row: 2, col: 0 });
    expect(p[19]).toMatchObject({ row: 2, col: 7 });
    expect(p[6]!.z).toBeGreaterThan(p[0]!.z);
    expect(p[6]!.x).toBeCloseTo(p[0]!.x);
  });

  it("packs a sideways riichi tile at its real length and skips called tiles", () => {
    const river = [discard(0), discard(1, { riichi_declare: true }), discard(2, { called_by: 2 }), discard(3)];
    const p = riverPlacements(river);
    expect(p[1]!.side).toBe(true);
    expect(p[2]).toBeNull();
    const edge1 = p[1]!.x + (1.4 * RIVER_SCALE) / 2;
    expect(p[3]!.x - RIVER_SCALE / 2).toBeCloseTo(edge1);
    expect(p[3]!.col).toBe(2);
  });

  it("takes the wrong-tile case: the last discard is found by position, not by tile id", () => {
    // seven copies of one id-ambiguous kind earlier in the river; the winning discard is the last entry
    const river = Array.from({ length: 8 }, (_, i) => discard(i));
    const v = viewWith(river);
    const a = lastDiscardAnchor(v, 1)!;
    const expected = riverSlotAnchor(v, 1, 7)!;
    expect(a.center.toArray()).toEqual(expected.center.toArray());
    expect(a.center.toArray()).not.toEqual(riverSlotAnchor(v, 1, 0)!.center.toArray());
  });

  it("matches the renderer's river slots exactly (layout uses the same placements)", () => {
    const river = [discard(50), discard(51, { riichi_declare: true }), discard(52, { called_by: 0 }), ...Array.from({ length: 12 }, (_, i) => discard(60 + i))];
    for (const seat of [0, 1, 2, 3]) {
      const v = viewWith(river, seat);
      const slots = layout(v);
      river.forEach((r, i) => {
        const a = riverSlotAnchor(v, seat as 0, i);
        const s = slots.get(`t${r.tile}`);
        if (r.called_by !== null) { expect(a).toBeNull(); return; }
        expect(s?.zone).toBe("river");
        expect(a!.center.x).toBeCloseTo(s!.pos[0]);
        expect(a!.center.z).toBeCloseTo(s!.pos[2]);
      });
    }
  });

  it("projects with the table camera and sizes the rect from the tile", () => {
    const [w, h] = [1280, 720];
    const view = cameraFor(w, h);
    const cam = new PerspectiveCamera(view.fov, w / h, 0.1, 500);
    cam.position.set(...view.position);
    cam.lookAt(...view.lookAt);
    cam.updateMatrixWorld();
    cam.updateProjectionMatrix();
    const project = (v: Vector3) => {
      const p = v.clone().project(cam);
      return { x: ((p.x + 1) / 2) * w, y: ((1 - p.y) / 2) * h };
    };
    const v = viewWith(Array.from({ length: 4 }, (_, i) => discard(i)), 2);
    const rect = projectAnchor(lastDiscardAnchor(v, 2)!, project);
    const centre = project(lastDiscardAnchor(v, 2)!.center);
    expect(rect.width).toBeGreaterThan(5);
    expect(centre.x).toBeGreaterThan(rect.x);
    expect(centre.x).toBeLessThan(rect.x + rect.width);
    expect(centre.y).toBeGreaterThan(rect.y);
    expect(centre.y).toBeLessThan(rect.y + rect.height);
  });

  it("puts another seat's tsumo draw right of its hand", () => {
    const v = { ...dealtView(), others_hand_sizes: [13, 14, 13, 13] as [number, number, number, number] };
    const draw = drawSlotAnchor(v, 1);
    const s = layout(v).get("h1-13")!;
    expect(draw.center.x).toBeCloseTo(s.pos[0]);
    expect(draw.center.z).toBeCloseTo(s.pos[2]);
  });
  it("anchors the winning tile where the renderer lays it, for every viewer seat and discarder seat", () => {
    const river = [discard(50), discard(51), discard(52, { riichi_declare: true })];
    for (const viewer of [0, 1, 2, 3] as const) {
      for (const from of [0, 1, 2, 3] as const) {
        const v = { ...viewWith(river, from), seat: viewer };
        const s = layout(v).get("t52")!;
        const a = lastDiscardAnchor(v, from)!;
        expect(a.center.x).toBeCloseTo(s.pos[0]);
        expect(a.center.z).toBeCloseTo(s.pos[2]);
        // screen side: the discarder sits on the viewer's right/top/left by (from - viewer) mod 4
        const rel = (from - viewer + 4) % 4;
        const [sx, sz] = [[0, 1], [1, 0], [0, -1], [-1, 0]][rel];
        expect(a.center.x * sx + a.center.z * sz).toBeGreaterThan(2);
      }
    }
  });

  it("anchors a tsumo draw slot where the renderer lays it, for every viewer and winner seat", () => {
    for (const viewer of [0, 1, 2, 3] as const) {
      for (const winner of [0, 1, 2, 3] as const) {
        const v = { ...dealtView(), seat: viewer, others_hand_sizes: [14, 14, 14, 14] as [number, number, number, number] };
        const d = drawSlotAnchor(v, winner);
        const mine = winner === viewer;
        const s = layout(v).get(mine ? "d" : `h${winner}-13`) ?? [...layout(v).values()].find(x => x.seat === winner && x.zone === "draw");
        expect(s).toBeDefined();
        expect(d.center.x).toBeCloseTo(s!.pos[0]);
        expect(d.center.z).toBeCloseTo(s!.pos[2]);
      }
    }
  });
});
