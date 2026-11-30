import { describe, expect, it } from "vitest";
import { dealtView } from "./fixtures";
import { applyEvent, layout, lerp, MY_HAND_SCALE, slotPose, wallStartSlot, type Slot } from "./layout";

const count = (m: Map<string, unknown>, prefix: string) => [...m.keys()].filter(k => k.startsWith(prefix)).length;

describe("layout", () => {
  it("136 tiles accounted for after Dealt", () => {
    const l = layout(dealtView());
    expect(l.size).toBe(136);
    expect(count(l, "w")).toBe(69);
  });

  it("wall shrinks by one on Drew", () => {
    const before = layout(dealtView());
    const after = layout(applyEvent(dealtView(), { DrewHidden: { seat: 1 } }));
    expect(count(after, "w")).toBe(count(before, "w") - 1);
    expect(after.size).toBe(136);
    expect(after.has("h1-13")).toBe(true);
  });

  it("my_draw sits right of hand with gap", () => {
    const l = layout(dealtView());
    const last = l.get("t12")!;
    const draw = l.get("t13")!;
    expect(draw.zone).toBe("draw");
    expect(draw.pos[0] - last.pos[0]).toBeGreaterThan(1);
  });

  it("my hand is drawn larger than anyone else's tiles", () => {
    const l = layout(dealtView());
    expect(l.get("t3")!.scale).toBe(MY_HAND_SCALE);
    expect(l.get("t13")!.scale).toBe(MY_HAND_SCALE);
    expect(l.get("h1-0")!.scale).toBe(1);
    expect(l.get("w60")!.scale).toBe(1);
  });

  it("river tiles clear each other and the center panel", () => {
    const mine = Array.from({ length: 7 }, (_, i) => ({
      tile: 100 + i, tsumogiri: false, riichi_declare: i === 0, called_by: null,
    }));
    const view = dealtView({ rivers: [mine, [], [], []] });
    const l = layout(view);
    const a = l.get("t100")!;
    const b = l.get("t101")!;
    const aw = (a.sideways ? 1.4 : 1) * a.scale;
    const bw = (b.sideways ? 1.4 : 1) * b.scale;
    const gap = Math.abs(a.pos[0] - b.pos[0]) - aw / 2 - bw / 2;
    expect(gap).toBeCloseTo(0, 5);
    expect(a.pos[2] - 0.7 * a.scale).toBeGreaterThan(5.25);
  });

  it("riichi river tile is sideways", () => {
    const view = dealtView({
      rivers: [[
        { tile: 120, tsumogiri: false, riichi_declare: true, called_by: null },
        { tile: 121, tsumogiri: false, riichi_declare: false, called_by: null },
      ], [], [], []],
    });
    const l = layout(view);
    expect(l.get("t120")!.sideways).toBe(true);
    expect(l.get("t121")!.sideways).toBe(false);
  });

  it("tsumogiri tile dim", () => {
    const view = dealtView({
      rivers: [[
        { tile: 120, tsumogiri: true, riichi_declare: false, called_by: null },
        { tile: 121, tsumogiri: false, riichi_declare: false, called_by: null },
      ], [], [], []],
    });
    const l = layout(view);
    expect(l.get("t120")!.dim).toBe(true);
    expect(l.get("t121")!.dim).toBe(false);
  });

  it("next seat sits on my right and called tiles leave the river", () => {
    const view = dealtView({
      rivers: [[], [{ tile: 25, tsumogiri: false, riichi_declare: false, called_by: 2 }], [], []],
    });
    const l = layout(view);
    expect(l.get("h1-0")!.pos[0]).toBeGreaterThan(5);
    expect(l.has("t25")).toBe(false);
  });

  it("a discard then a call keeps 136 tiles", () => {
    let v = dealtView();
    v = applyEvent(v, { Discarded: { seat: 0, tile: 13, tsumogiri: true, riichi: false } });
    expect(layout(v).size).toBe(136);
    v = applyEvent(v, { Called: { seat: 1, meld: { Pon: { tiles: [13, 20, 21], called: 13, from: 0 } } } });
    const l = layout(v);
    expect(l.size).toBe(136);
    expect(l.get("t13")!.zone).toBe("meld");
  });

  it("called tile sits left, middle, or right by who discarded it", () => {
    const meld = (from: 0 | 1 | 2 | 3, called: number) => ({
      Pon: { tiles: [called, called + 1, called + 2] as [number, number, number], called, from },
    });
    const xs = (from: 0 | 1 | 2 | 3, called: number) => {
      const view = dealtView({
        melds: [[meld(from, called)], [], [], []],
        my_hand: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
      });
      const l = layout(view);
      return [called, called + 1, called + 2].map(id => l.get(`t${id}`)!.pos[0]);
    };
    const left = xs(3, 40);
    const across = xs(2, 50);
    const right = xs(1, 60);
    expect(left[0]).toBeLessThan(Math.min(left[1], left[2]));
    expect(across[0]).toBeGreaterThan(across[1]);
    expect(across[0]).toBeLessThan(across[2]);
    expect(right[0]).toBeGreaterThan(Math.max(right[1], right[2]));
    expect(layout(dealtView({ melds: [[meld(3, 40)], [], [], []] })).get("t40")!.sideways).toBe(true);
  });

  it("ankan shows the two end tiles face down", () => {
    const view = dealtView({
      melds: [[{ Ankan: { tiles: [70, 71, 72, 73] } }], [], [], []],
      my_hand: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
    });
    const l = layout(view);
    const faces = [70, 71, 72, 73]
      .map(id => l.get(`t${id}`))
      .sort((a, b) => a!.pos[0] - b!.pos[0])
      .map(slot => slot!.faceUp);
    expect(faces).toEqual([false, true, true, false]);
  });
});

it("river slots carry the tsumogiri and riichi hints", () => {
  const view = dealtView({
    rivers: [[
      { tile: 135, tsumogiri: true, riichi_declare: false, called_by: null },
      { tile: 134, tsumogiri: false, riichi_declare: true, called_by: null },
    ], [], [], []],
  });
  const slots = layout(view);
  expect(slots.get("t135")).toMatchObject({ zone: "river", dim: true });
  expect(slots.get("t135")!.riichiMark).toBeUndefined();
  expect(slots.get("t134")).toMatchObject({ zone: "river", sideways: true, riichiMark: true });
});

describe("wall break", () => {
  const view = (wall: number) => ({ ...dealtView(), wall_remaining: wall });
  const keys = (m: Map<string, unknown>, p: string) => [...m.keys()].filter(k => k.startsWith(p));

  it("layout uses the view's own wall break (a reconnect view, then a later hand with a new break)", () => {
    const first = layout({ ...view(122), wall_break: { seat: 0, stacks: 7 } });
    const second = layout({ ...view(122), wall_break: { seat: 2, stacks: 4 } });
    expect(first.get("w0")!.pos[0]).toBeCloseTo(8 - 7);
    expect(second.get("w0")!.pos).not.toEqual(first.get("w0")!.pos);
    expect(second.get("w0")!.pos).toEqual(layout(view(122), { seat: 2, stacks: 4 }).get("w0")!.pos);
  });

  it("start slot is the break wall plus two tiles per counted stack", () => {
    expect(wallStartSlot(0, { seat: 0, stacks: 7 })).toBe(14);
    expect(wallStartSlot(0, { seat: 2, stacks: 4 })).toBe(2 * 34 + 8);
    expect(wallStartSlot(0)).toBe(0);
  });

  it("first dealt tile sits one stack left of the counted stacks on the break wall", () => {
    const l = layout(view(122), { seat: 0, stacks: 7 });
    const w0 = l.get("w0")!;
    expect(w0.pos[0]).toBeCloseTo(8 - 7);
    expect(w0.pos[1]).toBeGreaterThan(0.35 + 0.1); // top tile of the stack first
    expect(l.get("w1")!.pos[0]).toBeCloseTo(8 - 7);
  });

  it("tiles vanish in dealing order: draws remove w0, w1, ... from the break onwards", () => {
    const brk = { seat: 0, stacks: 7 };
    const before = layout(view(122), brk);
    const after = layout(view(119), brk);
    expect(keys(before, "w")).toHaveLength(122);
    expect(keys(after, "w")).toHaveLength(119);
    for (const k of ["w0", "w1", "w2"]) expect(after.has(k)).toBe(false);
    expect(after.has("w3")).toBe(true);
    // the three removed tiles are the first three at the break, not at the old fixed start
    expect(before.get("w2")!.pos[0]).toBeCloseTo(8 - 8);
  });

  it("dead wall ends right where the live wall starts, on the right side of the break", () => {
    const l = layout(view(122), { seat: 0, stacks: 7 });
    const dead = keys(l, "d").map(k => l.get(k)!).concat(keys(l, "t").filter(k => l.get(k)!.zone === "dora").map(k => l.get(k)!));
    expect(dead).toHaveLength(14 - 9 + 0 + (dead.length - 5));
    const xs = [...new Set(dead.filter(s => s.pos[2] > 12).map(s => Math.round(s.pos[0])))];
    expect(Math.max(...xs)).toBeLessThanOrEqual(8);
    expect(Math.min(...xs)).toBeGreaterThanOrEqual(2); // stacks 0..6 right of the break (x 2..8)
  });

  it("break on the right-hand player's wall puts the first tile on the right side of the table", () => {
    const l = layout(view(122), { seat: 1, stacks: 4 });
    expect(l.get("w0")!.pos[0]).toBeGreaterThan(12);
  });

  it("every slot stays distinct for any break (136 tiles, no overlap)", () => {
    for (let seat = 0; seat < 4; seat++) {
      const l = layout(view(122), { seat: seat as 0, stacks: 11 });
      const spots = new Set([...l.values()].filter(s => ["wall", "dead", "dora"].includes(s.zone)).map(s => s.pos.map(v => v.toFixed(2)).join()));
      expect(spots.size).toBe(122 + 14);
    }
  });
});

describe("pose math", () => {
  it("lerp interpolates linearly", () => {
    expect(lerp(2, 10, 0)).toBe(2);
    expect(lerp(2, 10, 0.5)).toBe(6);
    expect(lerp(2, 10, 1)).toBe(10);
  });

  it("slotPose keeps hand tiles upright and lays river tiles flat", () => {
    const base = { pos: [1, 2, 3], rotY: 0.5, scale: 1.2, faceUp: true, sideways: false, seat: 0 } as unknown as Slot;
    expect(slotPose({ ...base, zone: "hand" })).toEqual({ x: 1, y: 2, z: 3, rx: 0, ry: 0.5, s: 1.2 });
    expect(slotPose({ ...base, zone: "river" }).rx).toBeCloseTo(-Math.PI / 2);
    expect(slotPose({ ...base, zone: "river", faceUp: false }).rx).toBeCloseTo(Math.PI / 2);
    expect(slotPose({ ...base, zone: "river", sideways: true }).ry).toBeCloseTo(0.5 + Math.PI / 2);
  });
});

describe("riichi sideways follows a called declaration tile", () => {
  const rt = (tile: number, riichi_declare: boolean, called_by: number | null) => ({ tile, tsumogiri: false, riichi_declare, called_by });
  it("moves the sideways slot to the next discard", () => {
    const l = layout(dealtView({ rivers: [[rt(120, true, 1), rt(121, false, null), rt(122, false, null)], [], [], []] }));
    expect(l.get("t121")).toMatchObject({ sideways: true, riichiMark: true });
    expect(l.get("t122")!.sideways).toBe(false);
  });
});
