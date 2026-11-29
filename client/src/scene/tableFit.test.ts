import { describe, expect, it } from "vitest";
import { PerspectiveCamera, Vector3 } from "three";
import type { PlayerView } from "../protocol/PlayerView";
import { dealtView } from "./fixtures";
import { layout, TABLE_CAMERA, type Slot } from "./layout";

// Table fit: nothing overlaps and calls stay in view (feedback 2026-11-22, items 2, 4, 5).

type Box = { key: string; x0: number; x1: number; z0: number; z1: number };

/** Axis-aligned footprint on the table of one slot (tile 1 x 1.4 flat, 1 x 0.7 standing, stick 4 x 0.42). */
function footprint(key: string, s: Slot): Box {
  const standing = s.zone === "hand" || s.zone === "draw";
  const [w, l] = s.zone === "stick" ? [4, 0.42] : standing ? [1, 0.7] : [1, 1.4];
  let [hx, hz] = [(w * s.scale) / 2, (l * s.scale) / 2];
  const quarters = Math.round(s.rotY / (Math.PI / 2)) + (s.sideways ? 1 : 0);
  if (quarters % 2 !== 0) [hx, hz] = [hz, hx];
  return { key, x0: s.pos[0] - hx, x1: s.pos[0] + hx, z0: s.pos[2] - hz, z1: s.pos[2] + hz };
}

const overlap = (a: Box, b: Box) => a.x0 < b.x1 - 1e-6 && b.x0 < a.x1 - 1e-6 && a.z0 < b.z1 - 1e-6 && b.z0 < a.z1 - 1e-6;

function boxes(l: Map<string, Slot>, zones: string[]): Box[] {
  return [...l].filter(([, s]) => zones.includes(s.zone)).map(([k, s]) => footprint(k, s));
}

function fullRiver(n: number, base: number) {
  return Array.from({ length: n }, (_, i) => ({
    tile: base + i, tsumogiri: i % 3 === 0, riichi_declare: i === 4, called_by: null,
  }));
}

const PANEL: Box = { key: "panel", x0: -5.25, x1: 5.25, z0: -5.25, z1: 5.25 };

describe("table fit", () => {
  it.each([18, 24, 30])("a %i-tile river on every side clears the wall, the panel and other rivers", n => {
    const view = dealtView({
      rivers: [fullRiver(n, 0), fullRiver(n, 34), fullRiver(n, 68), fullRiver(n, 102)],
      wall_remaining: 122,
    });
    const l = layout(view);
    const rivers = boxes(l, ["river"]);
    const walls = boxes(l, ["wall", "dead", "dora"]);
    for (const r of rivers) {
      for (const w of walls) expect(overlap(r, w), `${r.key} vs ${w.key}`).toBe(false);
      expect(overlap(r, PANEL), r.key).toBe(false);
    }
    for (let i = 0; i < rivers.length; i++) {
      for (let j = i + 1; j < rivers.length; j++) {
        expect(overlap(rivers[i], rivers[j]), `${rivers[i].key} vs ${rivers[j].key}`).toBe(false);
      }
    }
  });

  it("the riichi stick lies outside the panel and clear of rivers, walls and melds", () => {
    const view = dealtView({ riichi: [true, true, true, true], rivers: [fullRiver(24, 0), [], [], []] });
    const l = layout(view);
    const sticks = boxes(l, ["stick"]);
    expect(sticks).toHaveLength(4);
    for (const s of sticks) {
      for (const r of boxes(l, ["river", "wall", "dead", "dora", "meld"])) expect(overlap(s, r), `${s.key} vs ${r.key}`).toBe(false);
      expect(overlap(s, PANEL), s.key).toBe(false);
    }
  });

  it("starts each meld at its owner's right corner from every observer seat", () => {
    for (const me of [0, 1, 2, 3]) for (const owner of [0, 1, 2, 3]) {
      const view = dealtView({ seat: me });
      view.melds[owner] = [{ Pon: { tiles: [80, 81, 82], called: 81, from: (owner + 1) % 4 } }];
      const slots = layout(view);
      const signs = [[1, 1], [1, -1], [-1, -1], [-1, 1]][(owner - me + 4) % 4];
      for (const id of [80, 81, 82]) {
        const tile = slots.get(`t${id}`)!;
        expect([Math.sign(tile.pos[0]), Math.sign(tile.pos[2])]).toEqual(signs);
      }
    }
  });

  it("melds are at least river size", () => {
    const view = dealtView({
      melds: [[{ Pon: { tiles: [8, 9, 10], called: 9, from: 1 } }], [], [], []],
      rivers: [[{ tile: 1, tsumogiri: false, riichi_declare: false, called_by: null }], [], [], []],
    });
    const l = layout(view);
    expect(l.get("t9")!.scale).toBeGreaterThanOrEqual(l.get("t1")!.scale);
  });

  it.each([[568, 314], [667, 369], [812, 369]])("keeps the far called tile faces below the top edge at %ix%i", (w, h) => {
    const view = dealtView({ melds: [[], [], [{ Daiminkan: { tiles: [80, 81, 82, 83], called: 81, from: 1 } }], []] });
    const cam = new PerspectiveCamera(TABLE_CAMERA.fovWide, w / h, 1, 200);
    cam.position.set(...TABLE_CAMERA.position);
    cam.lookAt(...TABLE_CAMERA.lookAt);
    cam.updateMatrixWorld();
    for (const tile of boxes(layout(view), ["meld"])) {
      const farEdge = new Vector3(tile.x0, 0.86, tile.z0).project(cam);
      expect((1 - farEdge.y) * h / 2).toBeGreaterThanOrEqual(14);
    }
  });

  const worstMelds = (base: number): PlayerView["melds"][number] =>
    [0, 1, 2, 3].map(k => {
      const t = base + k * 4;
      return { Daiminkan: { tiles: [t, t + 1, t + 2, t + 3], called: t, from: 1 } };
    });

  it.each([[1280, 720], [812, 375]])("four kans per seat stay inside the %ix%i view and clear everything", (w, h) => {
    const view = dealtView({
      melds: [worstMelds(0), worstMelds(16), worstMelds(32), worstMelds(48)],
      my_hand: [64], my_draw: 65, others_hand_sizes: [2, 2, 2, 2], wall_remaining: 100,
    });
    const l = layout(view);
    const aspect = w / h;
    const fov = aspect < TABLE_CAMERA.narrowBelow ? TABLE_CAMERA.fovNarrow : TABLE_CAMERA.fovWide;
    const cam = new PerspectiveCamera(fov, aspect, 1, 200);
    cam.position.set(...TABLE_CAMERA.position);
    cam.lookAt(...TABLE_CAMERA.lookAt);
    cam.updateMatrixWorld();
    cam.updateProjectionMatrix();
    for (const b of boxes(l, ["meld"])) {
      for (const [x, z] of [[b.x0, b.z0], [b.x0, b.z1], [b.x1, b.z0], [b.x1, b.z1]]) {
        const p = new Vector3(x, 0.35, z).project(cam);
        expect(Math.abs(p.x), `${b.key} x`).toBeLessThanOrEqual(1);
        expect(Math.abs(p.y), `${b.key} y`).toBeLessThanOrEqual(1);
      }
    }
    const solid = boxes(l, ["meld", "wall", "dead", "dora", "hand", "draw"]);
    for (const m of boxes(l, ["meld"])) {
      for (const o of solid) if (o.key !== m.key) expect(overlap(m, o), `${m.key} vs ${o.key}`).toBe(false);
    }
  });

  // Plan 20 task 2: the DOM hand row grew to 11-12 % (PC) / 14.5 % (phone) of the viewport height and covers the
  // bottom of the stage. Hand row top as a fraction of the stage height: PC 836/977, phone 582/750 (measured).
  it.each([[1822, 977, 18, 0.85], [812, 375, 12, 0.77]])("my own river stays above the hand row at %ix%i (%i discards)", (w, h, n, handTop) => {
    const view = dealtView({ rivers: [fullRiver(n, 100), [], [], []], wall_remaining: 100 });
    const l = layout(view);
    const mine = new Set(view.rivers[view.seat].map(r => `t${r.tile}`));
    const aspect = w / h;
    const cam = new PerspectiveCamera(aspect < TABLE_CAMERA.narrowBelow ? TABLE_CAMERA.fovNarrow : TABLE_CAMERA.fovWide, aspect, 1, 200);
    cam.position.set(...TABLE_CAMERA.position);
    cam.lookAt(...TABLE_CAMERA.lookAt);
    cam.updateMatrixWorld();
    cam.updateProjectionMatrix();
    let bottom = 0;
    for (const [k, slot] of l) {
      if (slot.zone !== "river" || !mine.has(k)) continue;
      const b = footprint(k, slot);
      bottom = Math.max(bottom, (1 - new Vector3(b.x0, 0.3, b.z1).project(cam).y) / 2);
    }
    expect(bottom).toBeGreaterThan(0.5);
    expect(bottom).toBeLessThan(handTop);
  });

  it("one riichi gives exactly one stick key", () => {
    const l = layout(dealtView({ riichi: [false, true, false, false] }));
    expect([...l.keys()].filter(k => k.startsWith("s"))).toEqual(["s1"]);
  });
});
