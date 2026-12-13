import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BoxGeometry, Group, InstancedMesh, LineSegments, type Material, Mesh, MeshStandardMaterial, Scene, Texture, Vector3 } from "three";
import { dealtView, winEvent } from "./fixtures";
import { layout } from "./layout";
import { CALL_HIGHLIGHT, createTableScene, type RendererLike } from "./table3d";

function fakeRenderer(): RendererLike & { renders: number; size: [number, number] } {
  return {
    renders: 0, size: [0, 0],
    setSize(w, h) { this.size = [w, h]; },
    render() { this.renders++; },
    dispose() {},
  };
}

beforeEach(() => {
  // jsdom has no 2D canvas; the atlas must still build (blank)
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
});
afterEach(() => vi.restoreAllMocks());

/** A stand-in for the merged Blender tile: three material groups, here all covering the same box. */
function modelTile(): BoxGeometry {
  const geometry = new BoxGeometry(1, 1.4, 0.7);
  const count = geometry.getIndex()!.count;
  geometry.clearGroups();
  geometry.addGroup(0, count, 0);
  return geometry;
}

const flush = () => new Promise(resolve => setTimeout(resolve, 0));

/** A tile that stays visible in 3D (my own hand is hidden): the first dora indicator. */
const pickKey = [...layout(dealtView())].find(([, v]) => v.zone === "dora")![0];
const pickTile = Number(pickKey.slice(1));

it("releases discarded face and outline resources across repeated table resets", () => {
  const render = vi.fn<(world: Scene) => void>();
  const canvas = document.createElement("canvas");
  document.body.append(canvas);
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  const scene = createTableScene(canvas, {
    renderer: { ...fakeRenderer(), render }, lowSpec: true, autoRun: false,
  })!;
  const slots = layout(dealtView());
  scene.highlightTiles([pickTile]);
  for (let i = 0; i < 5; i++) {
    scene.snap(slots);
    scene.tick(i * 16);
    const mesh = render.mock.calls[0][0].children.find(c => c.userData.tile === pickTile) as Mesh;
    const line = mesh.children.find(c => c.name === "callOutline") as LineSegments;
    const edges = vi.spyOn(line.geometry, "dispose");
    const stroke = vi.spyOn(line.material as Material, "dispose");
    const materials = mesh.material as Material[];
    const face = vi.spyOn(materials[4], "dispose");
    const back = vi.spyOn(materials[5], "dispose");
    scene.snap(new Map());
    expect(edges).toHaveBeenCalledOnce();
    expect(stroke).toHaveBeenCalledOnce();
    expect(face).toHaveBeenCalledOnce();
    expect(back).not.toHaveBeenCalled();
  }
  scene.dispose();
  canvas.remove();
});

describe("table3d", () => {
  it("keeps small high-density phone tiles sharper within the low-spec pixel budget", () => {
    const ratio = vi.spyOn(window, "devicePixelRatio", "get").mockReturnValue(2);
    const renderer = { ...fakeRenderer(), setPixelRatio: vi.fn(), shadowMap: { enabled: true } };
    const scene = createTableScene(document.createElement("canvas"), { renderer, lowSpec: true, autoRun: false })!;
    try {
      scene.resize(565, 313);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1.5);
      expect(renderer.shadowMap.enabled).toBe(false);

      scene.resize(809, 368);
      const budgetRatio = renderer.setPixelRatio.mock.lastCall![0];
      expect(budgetRatio).toBeGreaterThan(1);
      expect(budgetRatio).toBeLessThan(1.5);
      expect(809 * 368 * budgetRatio ** 2).toBeCloseTo(560_000);

      scene.resize(1280, 720);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1);
      scene.resize(450, 350);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1);

      scene.resize(565, 313);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1.5);
      scene.setLowSpec(false);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(2);
      expect(renderer.shadowMap.enabled).toBe(true);

      ratio.mockReturnValue(1);
      scene.setLowSpec(true);
      expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1);
    } finally {
      scene.dispose();
    }
  });

  it("batches only hidden faces and leaves the plate texture unchanged between pulses", () => {
    const canvas = document.createElement("canvas");
    document.body.append(canvas);
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
    const render = vi.fn<(scene: Scene) => void>();
    const scene = createTableScene(canvas, { renderer: { ...fakeRenderer(), render }, lowSpec: true, autoRun: false })!;
    try {
      const slots = layout(dealtView({ riichi: [true, false, false, false] }));
      scene.snap(slots);
      scene.setPanel({ round: "동1국", wallRemaining: 69, honba: 0, sticks: 1, dealer: 0, me: 0,
        scores: [25000, 25000, 25000, 25000], winds: ["동", "남", "서", "북"], riichi: [true, false, false, false], acting: [1] });
      scene.tick(0);
      const children = render.mock.calls[0][0].children;
      const batch = children.find(c => c instanceof InstancedMesh)!;
      expect(batch.count).toBe([...slots.values()].filter(s => s.tile === null && s.zone !== "stick").length);
      const plate = children.find(c => c instanceof Mesh && c.material.map?.isCanvasTexture) as Mesh;
      const map = (plate.material as MeshStandardMaterial).map!;
      const version = map.version;
      scene.setPanel({ round: "동1국", wallRemaining: 69, honba: 0, sticks: 1, dealer: 0, me: 0,
        scores: [25000, 25000, 25000, 25000], winds: ["동", "남", "서", "북"], riichi: [true, false, false, false], acting: [1] });
      scene.tick(180);
      expect(map.version).toBe(version);
      for (const wallRemaining of [68, 67, 66]) {
        scene.setPanel({ round: "E1", wallRemaining, honba: 0, sticks: 1, dealer: 0, me: 0,
          scores: [25000, 25000, 25000, 25000], winds: ["E", "S", "W", "N"], riichi: [true, false, false, false], acting: [2] });
      }
      expect(map.version).toBe(version);
      scene.tick(190);
      expect(map.version).toBe(version + 1);
      scene.snap(new Map());
      scene.tick(200);
      expect(batch.count).toBe(0);
    } finally {
      scene.dispose();
      canvas.remove();
    }
  });

  it("ignores duplicate canvas sizes but reacts to display density changes", () => {
    const renderer = { ...fakeRenderer(), setSize: vi.fn() };
    const scene = createTableScene(document.createElement("canvas"), { renderer, lowSpec: true, autoRun: false })!;
    try {
      renderer.setSize.mockClear();
      scene.resize(568, 320);
      scene.resize(568, 320);
      expect(renderer.setSize).toHaveBeenCalledTimes(1);
      vi.stubGlobal("devicePixelRatio", 3);
      scene.resize(568, 320);
      expect(renderer.setSize).toHaveBeenCalledTimes(2);
    } finally {
      vi.unstubAllGlobals();
      scene.dispose();
    }
  });

  it("uses observed visibility without flushing layout during a frame", () => {
    const canvas = document.createElement("canvas");
    document.body.append(canvas);
    const renderer = fakeRenderer();
    const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false })!;
    const width = vi.spyOn(canvas, "clientWidth", "get");
    try {
      scene.observedVisible = false;
      scene.tick(0);
      scene.observedVisible = true;
      scene.tick(16);
      expect(renderer.renders).toBe(0);
      scene.tick(32);
      expect(renderer.renders).toBe(1);
      expect(width).not.toHaveBeenCalled();
    } finally {
      scene.dispose();
      canvas.remove();
    }
  });

  it("finishes hidden moves and dice without timers and repaints the cached board on return", async () => {
    vi.useFakeTimers();
    const hidden = vi.spyOn(document, "hidden", "get").mockReturnValue(false);
    const canvas = document.createElement("canvas");
    document.body.append(canvas);
    const renderer = fakeRenderer();
    const scene = createTableScene(canvas, { renderer, lowSpec: true, sfx: { play: vi.fn() },
      models: async () => ({}), faces: async () => null })!;
    try {
      scene.observedVisible = true;
      scene.resize(568, 320);
      const step = stepFor("deal", dealtEvent);
      if (!("from" in step)) throw new Error("Missing deal layout");
      scene.snap(step.from);
      vi.advanceTimersByTime(16);
      const deal = scene.animate(step);
      const dice = scene.rollDice([[1, 2], [3, 4]]);
      hidden.mockReturnValue(true);
      document.dispatchEvent(new Event("visibilitychange"));
      await Promise.all([deal, dice]);
      expect(scene.diceState().visible).toBe(false);
      await scene.animate(stepFor("draw", { DrewHidden: { seat: 1 } }));
      expect(vi.getTimerCount()).toBe(0);
      vi.advanceTimersByTime(4000);
      expect(renderer.renders).toBe(1);
      hidden.mockReturnValue(false);
      document.dispatchEvent(new Event("visibilitychange"));
      vi.advanceTimersByTime(32);
      expect(renderer.renders).toBe(2);
    } finally {
      scene.dispose();
      canvas.remove();
      hidden.mockRestore();
      vi.useRealTimers();
    }
  });

  it("lets the HUD paint before resuming a hidden table", () => {
    const canvas = document.createElement("canvas");
    const renderer = fakeRenderer();
    const width = vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(0);
    document.body.append(canvas);
    const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false })!;
    try {
      scene.tick(0);
      expect(renderer.renders).toBe(0);
      width.mockReturnValue(568);
      scene.tick(16);
      expect(renderer.renders).toBe(0);
      scene.tick(32);
      expect(renderer.renders).toBe(1);
    } finally {
      scene.dispose();
      canvas.remove();
    }
  });

  it.each([null, 1])("turns over actual winner meshes and restores the table (from %s)", async from => {
    vi.useFakeTimers();
    let rendered: Scene | undefined;
    const setPixelRatio = vi.fn();
    vi.stubGlobal("devicePixelRatio", 1);
    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(800);
    document.body.append(canvas);
    const scene = createTableScene(canvas, {
      renderer: { ...fakeRenderer(), setPixelRatio, render(world) { rendered = world; } },
      lowSpec: false, autoRun: false, models: () => new Promise(() => undefined),
      faces: () => new Promise(() => undefined),
    })!;
    try {
      scene.resize(800, 450);
      scene.snap(layout(dealtView({ my_draw: from === null ? 13 : null })));
      const event = winEvent(0);
      if (!("Win" in event)) throw new Error("expected Win");
      Object.assign(event.Win, { from, win_tile: 13, hand: Array.from({ length: 14 }, (_, i) => i) });
      const cleanup = scene.revealWin!(event.Win)!;
      scene.tick(0);
      scene.tick(16);
      const tiles = rendered!.children.filter(item => item.name === "win-reveal-tile");
      expect(tiles).toHaveLength(14);
      expect(tiles.filter(tile => tile.visible)).toHaveLength(from === null ? 14 : 13);
      expect(tiles[0].rotation.x).toBe(0);
      expect(setPixelRatio).toHaveBeenLastCalledWith(1.5);
      const width = tiles[0].scale.x;
      const spacing = tiles[1].position.distanceTo(tiles[0].position);
      await vi.advanceTimersByTimeAsync(450);
      scene.tick(450);
      scene.tick(800);
      expect(tiles.every(tile => tile.visible && tile.rotation.x === -Math.PI / 2)).toBe(true);
      expect(tiles[13].userData.tile).toBe(13);
      expect(tiles[0].scale.x).toBeCloseTo(width * 1.1);
      expect(tiles[1].position.distanceTo(tiles[0].position)).toBeCloseTo(spacing * 1.1);
      const face = vi.spyOn(((tiles[0] as Mesh).material as Material[])[4], "dispose");
      cleanup();
      expect(face).toHaveBeenCalledOnce();
      expect(setPixelRatio).toHaveBeenLastCalledWith(1);
      expect(rendered!.children.some(item => item.name === "win-reveal-tile")).toBe(false);
      expect(scene.meshVisible("t0")).toBe(false);
    } finally {
      scene.dispose();
      canvas.remove();
      vi.useRealTimers();
      vi.unstubAllGlobals();
    }
  });

  it.each(["ron", "draw"] as const)("keeps my tiles standing when only another seat reveals (%s)", async kind => {
    vi.useFakeTimers();
    let rendered: Scene | undefined;
    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(800);
    document.body.append(canvas);
    const scene = createTableScene(canvas, {
      renderer: { ...fakeRenderer(), render(world) { rendered = world; } },
      lowSpec: true, autoRun: false, models: () => new Promise(() => undefined),
      faces: () => new Promise(() => undefined),
    })!;
    try {
      scene.resize(800, 450);
      scene.snap(layout(dealtView({ my_draw: null })));
      const hand = Array.from({ length: 13 }, (_, i) => i + 20);
      const cleanup = kind === "draw"
        ? scene.revealDraw!({ tenpai: [false, false, true, false], hands: [[], [], hand, []],
          deltas: [0, 0, 0, 0], scores_after: [0, 0, 0, 0] })
        : (() => {
          const event = winEvent(2);
          if (!("Win" in event)) throw new Error("expected Win");
          return scene.revealWin!({ ...event.Win, from: 1, hand: [...hand, event.Win.win_tile] });
        })();
      expect(scene.meshVisible("t0")).toBe(true);
      scene.tick(0);
      scene.tick(16);
      expect(scene.meshVisible("h1-0")).toBe(true);
      await vi.advanceTimersByTimeAsync(450);
      scene.tick(450);
      scene.tick(800);
      const tiles = rendered!.children.filter(item => item.name === "win-reveal-tile");
      expect(tiles).toHaveLength(kind === "draw" ? 13 : 14);
      expect(tiles.every(tile => tile.visible && tile.rotation.x === -Math.PI / 2)).toBe(true);
      expect(scene.meshVisible("h2-0")).toBe(false);
      expect(scene.meshVisible("h1-0")).toBe(true);
      cleanup!();
      expect(scene.meshVisible("t0")).toBe(false);
      expect(scene.meshVisible("h2-0")).toBe(true);
    } finally {
      scene.dispose();
      canvas.remove();
      vi.useRealTimers();
    }
  });

  it("restores the camera after the tier-four watchdog finishes without frames", async () => {
    vi.useFakeTimers();
    const canvas = document.createElement("canvas");
    const sfx = { play: vi.fn() };
    const scene = createTableScene(canvas, { renderer: fakeRenderer(), lowSpec: false, autoRun: false, sfx })!;
    try {
      scene.resize(800, 450);
      const point = new Vector3(7, 0, 0);
      const before = scene.project(point);
      scene.tick(0);
      const done = scene.animate({ kind: "win", event: winEvent(0), tier: 4, index: 0 });
      await vi.advanceTimersByTimeAsync(250);
      scene.tick(250);
      expect(scene.project(point)).not.toEqual(before);
      expect(sfx.play).toHaveBeenCalledExactlyOnceWith("win", 4);
      await vi.advanceTimersByTimeAsync(5250);
      await done;
      expect(scene.project(point)).toEqual(before);
      expect(canvas.style.filter).toBe("");
    } finally {
      scene.dispose();
      vi.useRealTimers();
    }
  });

  it("falls back to procedural tile when glb fails", async () => {
    const failing = createTableScene(document.createElement("canvas"), {
      renderer: fakeRenderer(), lowSpec: true, models: () => Promise.reject(new Error("404")),
    })!;
    const partial = createTableScene(document.createElement("canvas"), {
      renderer: fakeRenderer(), lowSpec: true, models: async () => ({}),
    })!;
    for (const scene of [failing, partial]) {
      scene.snap(layout(dealtView()));
      await flush();
      expect(scene.usingModels()).toEqual({ tile: false, table: false });
      expect(scene.meshCount()).toBe(136);
      scene.dispose();
    }
  });

  it("replaces the procedural faces with the painted atlas", async () => {
    const painted = new Texture();
    const scene = createTableScene(document.createElement("canvas"), {
      renderer: fakeRenderer(), lowSpec: true, autoRun: false,
      models: () => new Promise(() => undefined),
      faces: async () => painted,
    })!;
    scene.snap(layout(dealtView()));
    await flush();
    expect(scene.faceAtlas()).toBe(painted);
    expect(scene.meshCount()).toBe(136);
    scene.dispose();
  });

  it("swaps in the Blender tile and table when they load", async () => {
    const scene = createTableScene(document.createElement("canvas"), {
      renderer: fakeRenderer(), lowSpec: true,
      models: async () => ({ tile: modelTile(), table: new Group() }),
    })!;
    scene.resize(800, 450);
    scene.snap(layout(dealtView()));
    await flush();
    expect(scene.usingModels()).toEqual({ tile: true, table: true });
    expect(scene.meshCount()).toBe(136);
    const p = scene.project(new Vector3(...layout(dealtView()).get(pickKey)!.pos));
    expect(scene.pick(p.x, p.y)).toBe(pickTile);
    scene.dispose();
  });

  it("brightens the felt while keeping other table materials unchanged", async () => {
    const table = new Group();
    const felt = new MeshStandardMaterial({ color: "#204a3d" });
    felt.name = "table_felt";
    const wood = new MeshStandardMaterial({ color: "#553311" });
    wood.name = "table_wood";
    table.add(new Mesh(new BoxGeometry(1, 1, 1), felt), new Mesh(new BoxGeometry(1, 1, 1), wood));
    const feltBefore = felt.color.clone();
    const woodBefore = wood.color.clone();
    const scene = createTableScene(document.createElement("canvas"), {
      renderer: fakeRenderer(), lowSpec: true, autoRun: false, models: async () => ({ table }),
    })!;
    await flush();
    expect(felt.color.g).toBeGreaterThan(feltBefore.g);
    expect(wood.color.equals(woodBefore)).toBe(true);
    scene.dispose();
  });

  it("snap places one mesh per slot", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true })!;
    const l = layout(dealtView());
    scene.snap(l);
    expect(scene.meshCount()).toBe(l.size);
    scene.snap(new Map([...l].slice(0, 10)));
    expect(scene.meshCount()).toBe(10);
    scene.dispose();
  });

  it("hides my own hand and draw in 3D but keeps opponents, rivers and walls", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true })!;
    const l = layout(dealtView());
    scene.snap(l);
    let own = 0;
    for (const [key, slot] of l) {
      const standing = slot.zone === "hand" || slot.zone === "draw";
      if (standing && slot.tile !== null) { own++; expect(scene.meshVisible(key)).toBe(false); }
      else expect(scene.meshVisible(key)).toBe(true);
    }
    expect(own).toBeGreaterThan(0);
    scene.dispose();
  });

  it("pick returns tile under ray", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true })!;
    scene.resize(800, 450);
    const l = layout(dealtView());
    scene.snap(l);
    const slot = l.get(pickKey)!;
    const p = scene.project(new Vector3(...slot.pos));
    expect(scene.pick(p.x, p.y)).toBe(pickTile);
    expect(scene.pick(0, 0)).toBeNull();
    scene.dispose();
  });

  it("falls back to DOM board without WebGL", () => {
    // jsdom has no WebGL, so the real renderer cannot be created
    expect(createTableScene(document.createElement("canvas"), { lowSpec: false })).toBeNull();
  });

  it("setPanel redraws without a 2D canvas", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true })!;
    expect(() => scene.setPanel({
      round: "동1국", wallRemaining: 69, honba: 0, sticks: 0, scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
      winds: ["동", "남", "서", "북"], riichi: [false, false, false, false], dealer: 0, me: 0,
    })).not.toThrow();
    scene.dispose();
  });

  it("labels the canvas for assistive tech", () => {
    const canvas = document.createElement("canvas");
    const scene = createTableScene(canvas, { renderer: fakeRenderer(), lowSpec: true })!;
    expect(canvas.getAttribute("aria-label")).toBe("마작 탁");
    scene.dispose();
  });

  it("low spec turns shadows off", () => {
    const renderer = { ...fakeRenderer(), shadowMap: { enabled: true } };
    const scene = createTableScene(document.createElement("canvas"), { renderer, lowSpec: true })!;
    expect(renderer.shadowMap.enabled).toBe(false);
    scene.setLowSpec(false);
    expect(renderer.shadowMap.enabled).toBe(true);
    scene.dispose();
  });

  it("low spec disables shadows and particles", async () => {
    vi.useFakeTimers();
    const lowRenderer = { ...fakeRenderer(), shadowMap: { enabled: true } };
    const highRenderer = { ...fakeRenderer(), shadowMap: { enabled: false } };
    const sfx = { play: () => {} };
    const low = createTableScene(document.createElement("canvas"), {
      renderer: lowRenderer, lowSpec: true, autoRun: false, sfx,
    })!;
    const high = createTableScene(document.createElement("canvas"), {
      renderer: highRenderer, lowSpec: false, autoRun: false, sfx,
    })!;
    try {
      expect(lowRenderer.shadowMap.enabled).toBe(false);
      const quiet = low.animate({ kind: "win", event: winEvent(0), tier: 3, index: 0 });
      const loud = high.animate({ kind: "win", event: winEvent(0), tier: 3, index: 0 });
      await Promise.resolve();
      expect(low.particleCount()).toBe(0);
      expect(highRenderer.shadowMap.enabled).toBe(true);
      expect(high.particleCount()).toBeGreaterThan(0);
      await vi.advanceTimersByTimeAsync(5000);
      await Promise.all([quiet, loud]);
      expect(high.particleCount()).toBe(0);
    } finally {
      low.dispose();
      high.dispose();
      vi.useRealTimers();
    }
  });

  it("enables low spec when the first 3s average more than 40ms", () => {
    const renderer = { ...fakeRenderer(), shadowMap: { enabled: true } };
    const canvas = document.createElement("canvas");
    const width = vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(0);
    document.body.append(canvas);
    let auto = 0;
    const scene = createTableScene(canvas, {
      renderer, lowSpec: false, autoRun: false, watchPerf: true, onAutoLowSpec: () => { auto += 1; },
    })!;
    scene.tick(0);
    scene.tick(3000);
    expect(auto).toBe(0);
    width.mockReturnValue(568);
    for (let t = 3050; t <= 6100; t += 50) scene.tick(t);
    expect(auto).toBe(1);
    expect(renderer.shadowMap.enabled).toBe(false);
    scene.tick(7000);
    expect(auto).toBe(1);
    scene.dispose();
    canvas.remove();
  });

  it("rechecks mobile load after a fast first window and respects a manual override", () => {
    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
    document.body.append(canvas);
    const onAutoLowSpec = vi.fn();
    const scene = createTableScene(canvas, {
      renderer: fakeRenderer(), lowSpec: false, autoRun: false, watchPerf: true, onAutoLowSpec,
    })!;
    try {
      scene.resize(568, 320);
      for (let t = 0; t <= 3000; t += 20) scene.tick(t);
      expect(onAutoLowSpec).not.toHaveBeenCalled();
      for (let t = 3050; t <= 6000; t += 50) scene.tick(t);
      expect(onAutoLowSpec).toHaveBeenCalledTimes(1);
      scene.setLowSpec(false);
      for (let t = 6050; t <= 9100; t += 50) scene.tick(t);
      expect(onAutoLowSpec).toHaveBeenCalledTimes(1);
    } finally {
      scene.dispose();
      canvas.remove();
    }
  });

  it.each([
    [1280, 720, 40, true],
    [568, 320, 33, true],
    [568, 320, 34, false],
  ] as const)("selects shadows for %dx%d at %d ms per frame", (width, height, ms, shadows) => {
    const renderer = { ...fakeRenderer(), shadowMap: { enabled: true } };
    const canvas = document.createElement("canvas");
    vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
    document.body.append(canvas);
    const scene = createTableScene(canvas, {
      renderer, lowSpec: false, autoRun: false, watchPerf: true,
    })!;
    scene.resize(width, height);
    for (let t = 0; t <= 3040; t += ms) scene.tick(t);
    expect(renderer.shadowMap.enabled).toBe(shadows);
    scene.dispose();
    canvas.remove();
  });
});

// ---- Task 5: event animations ----
import type { Event } from "../protocol/Event";
import { dealtEvent } from "./fixtures";
import { applyEvent } from "./layout";
import { STEP_MS } from "./table3d";
import type { Step } from "./director";

const base = () => dealtView({ my_draw: 13, legal_actions: [] });

it("restores phone sharpness while the dice rest and after an interrupted deal", async () => {
  vi.stubGlobal("devicePixelRatio", 2);
  const canvas = document.createElement("canvas");
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  document.body.append(canvas);
  const renderer = Object.assign(fakeRenderer(), { setPixelRatio: vi.fn() });
  const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false,
    models: async () => ({}), faces: async () => null, sfx: { play: vi.fn() } })!;
  try {
    scene.resize(568, 320);
    const wall = layout(base());
    scene.snap(wall);
    const render = vi.spyOn(renderer, "render");
    const roll = scene.rollDice([[2, 5]]);
    scene.tick(0);
    const batch = render.mock.calls[0][0].children.find(c => c instanceof InstancedMesh)!;
    const version = batch.instanceMatrix.version;
    scene.tick(200);
    expect(batch.instanceMatrix.version).toBe(version);
    expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1);
    scene.tick(STEP_MS.diceOnce);
    for (let i = 0; i < 6; i++) await Promise.resolve();
    scene.tick(850);
    expect(scene.diceState().tops).toEqual([2, 5]);
    expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1.5);
    const count = renderer.renders;
    scene.tick(960);
    expect(renderer.renders).toBe(count);
    scene.tick(1400);
    for (let i = 0; i < 6; i++) await Promise.resolve();
    scene.tick(1650);
    await roll;
    scene.tick(1700);
    expect(scene.diceState().visible).toBe(false);
    const deal = scene.animate(stepFor("deal", dealtEvent));
    scene.tick(1720);
    expect(batch.instanceMatrix.version).toBeGreaterThan(version);
    expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1);
    scene.snap(layout(base()));
    await deal;
    scene.tick(1740);
    expect(renderer.setPixelRatio).toHaveBeenLastCalledWith(1.5);
    expect(scene.meshCount()).toBe(136);
  } finally {
    scene.dispose();
    canvas.remove();
    vi.unstubAllGlobals();
  }
});

it("stops redrawing the held win pose and restores the normal frame on flush", async () => {
  const canvas = document.createElement("canvas");
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  document.body.append(canvas);
  const renderer = fakeRenderer();
  const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false, sfx: { play: vi.fn() } })!;
  try {
    scene.resize(568, 320);
    scene.snap(layout(base()));
    const win = scene.animate({ kind: "win", event: winEvent(0), tier: 4, index: 0 });
    scene.tick(0);
    scene.tick(500);
    for (let i = 0; i < 8; i++) await Promise.resolve();
    scene.tick(800);
    scene.tick(850);
    const count = renderer.renders;
    scene.tick(1000);
    expect(renderer.renders).toBe(count);
    scene.flush();
    await win;
    scene.tick(1100);
    expect(renderer.renders).toBeGreaterThan(count);
    expect(canvas.style.filter).toBe("");
  } finally {
    scene.dispose();
    canvas.remove();
  }
});

it.each([2, 5] as const)("composites tier %i phone wins without resizing and still paints the tile flip", async tier => {
  vi.useFakeTimers();
  vi.spyOn(window, "devicePixelRatio", "get").mockReturnValue(2);
  const canvas = document.createElement("canvas");
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  document.body.append(canvas);
  const renderer = Object.assign(fakeRenderer(), { setPixelRatio: vi.fn() });
  const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false,
    models: async () => ({}), faces: async () => null, sfx: { play: vi.fn() } })!;
  try {
    scene.resize(568, 320);
    scene.snap(layout(base()));
    const event = winEvent(0);
    if (!("Win" in event)) throw new Error("Expected win");
    Object.assign(event.Win, { from: null, hand: [...base().my_hand, 13], win_tile: 13 });
    const cleanup = scene.revealWin!(event.Win)!;
    const initialScale = canvas.style.scale;
    const initial = canvas.style.translate;
    renderer.setPixelRatio.mockClear();
    const win = scene.animate({ kind: "win", event, tier, index: 0 });
    scene.tick(0);
    const count = renderer.renders;
    scene.tick(100);
    expect(renderer.renders).toBe(count);
    expect(canvas.style.translate).not.toBe(initial);
    if (tier === 5) expect(Number(canvas.style.scale)).toBeGreaterThan(1);
    await vi.advanceTimersByTimeAsync(450);
    scene.tick(450);
    scene.tick(550);
    expect(renderer.renders).toBeGreaterThan(count);
    scene.flush();
    await win;
    cleanup();
    expect(canvas.style.translate).toBe(initial);
    expect(canvas.style.scale).toBe(initialScale);
    expect(renderer.setPixelRatio).not.toHaveBeenCalled();
  } finally {
    scene.dispose();
    canvas.remove();
    vi.useRealTimers();
  }
});

it("reuses the idle phone frame without delaying input or a moving tile", async () => {
  const canvas = document.createElement("canvas");
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  document.body.append(canvas);
  const renderer = fakeRenderer();
  const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false, sfx: { play: vi.fn() } })!;
  try {
    scene.resize(568, 320);
    const step = stepFor("draw", { DrewHidden: { seat: 1 } });
    if (!("from" in step)) throw new Error("Expected a tile move");
    scene.snap(step.from);
    scene.tick(0);
    scene.tick(16);
    expect(renderer.renders).toBe(1);
    scene.highlightKind(3);
    scene.tick(32);
    expect(renderer.renders).toBe(2);
    const done = scene.animate(step);
    scene.tick(48);
    scene.tick(64);
    expect(renderer.renders).toBe(4);
    scene.tick(400);
    await done;
    scene.tick(416);
    expect(renderer.renders).toBe(6);
    scene.tick(1400);
    expect(renderer.renders).toBe(6);
    canvas.dispatchEvent(new Event("webglcontextrestored"));
    scene.tick(1416);
    expect(renderer.renders).toBe(7);
  } finally {
    scene.dispose();
    canvas.remove();
  }
});

it("moves a single projected discard over a cached board and drops stale flights on interruption", async () => {
  const canvas = document.createElement("canvas");
  const wrap = document.createElement("div");
  wrap.append(canvas);
  document.body.append(wrap);
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  const renderer = fakeRenderer();
  const scene = createTableScene(canvas, { renderer, lowSpec: true, autoRun: false,
    models: async () => ({}), faces: async () => null, sfx: { play: vi.fn() } })!;
  const fill = vi.fn();
  const ctx = { fill, setTransform() {}, clearRect() {}, beginPath() {}, moveTo() {}, lineTo() {},
    closePath() {}, save() {}, clip() {}, transform() {}, drawImage() {}, restore() {} };
  vi.mocked(HTMLCanvasElement.prototype.getContext).mockReturnValue(ctx as unknown as CanvasRenderingContext2D);
  try {
    scene.resize(568, 320);
    const step = stepFor("discard", { Discarded: { seat: 1, tile: 80, tsumogiri: false, riichi: false } });
    if (!("from" in step)) throw new Error("Expected a tile move");
    scene.snap(step.from);
    const first = scene.animate(step);
    scene.tick(0);
    const layer = wrap.querySelector<HTMLElement>(".flight-tile")!;
    const start = layer.style.transform;
    scene.tick(80);
    expect(layer.style.transform).not.toBe(start);
    expect(fill).toHaveBeenCalled();
    expect(renderer.renders).toBe(1);
    scene.flush();
    expect(wrap.querySelector(".flight-tile")).toBeNull();
    scene.snap(step.from);
    const second = scene.animate(step);
    scene.tick(110);
    await first;
    expect(wrap.querySelectorAll(".flight-tile")).toHaveLength(1);
    scene.tick(350);
    await flush();
    scene.tick(450);
    await second;
    expect(wrap.querySelector(".flight-tile")).not.toBeNull();
    scene.tick(466);
    expect(wrap.querySelector(".flight-tile")).toBeNull();
    expect(scene.meshVisible("t80")).toBe(true);
    const draw = stepFor("draw", { Drew: { seat: 0, tile: 50 } });
    if (!("from" in draw)) throw new Error("Expected a draw");
    scene.snap(draw.from);
    const local = scene.animate(draw);
    scene.tick(500);
    const count = renderer.renders;
    scene.tick(545);
    expect(renderer.renders).toBe(count);
    expect(wrap.querySelector(".flight-tile")).toBeNull();
    scene.flush();
    await local;
  } finally {
    scene.dispose();
    wrap.remove();
  }
});

function stepFor(kind: Extract<Step, { from: unknown }>["kind"], event: Event): Step {
  let from = base();
  if (kind === "call") from = applyEvent(from, { Discarded: { seat: 0, tile: 13, tsumogiri: true, riichi: false } });
  let to = applyEvent(from, event);
  let fromLayout = layout(from);
  if (kind === "deal") {
    to = applyEvent(base(), event);
    fromLayout = layout({ ...to, my_hand: [], my_draw: null, others_hand_sizes: [0, 0, 0, 0], wall_remaining: 122, dora_indicators: [] });
  }
  return { kind, event, from: fromLayout, to: layout(to) } as Step;
}

it("restores phone resolution when a call lands or is interrupted", async () => {
  vi.spyOn(window, "devicePixelRatio", "get").mockReturnValue(2);
  const canvas = document.createElement("canvas");
  document.body.append(canvas);
  vi.spyOn(canvas, "clientWidth", "get").mockReturnValue(568);
  const setPixelRatio = vi.fn();
  const scene = createTableScene(canvas, { renderer: { ...fakeRenderer(), setPixelRatio },
    lowSpec: true, autoRun: false, sfx: { play: vi.fn() } })!;
  const step = stepFor("call", { Called: { seat: 1, meld: { Pon: { tiles: [13, 20, 21], called: 13, from: 0 } } } });
  if (!("from" in step)) throw new Error("Expected a call");
  try {
    scene.resize(568, 320);
    for (const start of [0, 1000]) {
      scene.snap(step.from);
      const done = scene.animate(step);
      scene.tick(start);
      expect(setPixelRatio).toHaveBeenLastCalledWith(1);
      if (start) scene.snap(step.to);
      else scene.tick(start + STEP_MS.call + 1);
      await done;
      scene.tick(start + 500);
      expect(setPixelRatio).toHaveBeenLastCalledWith(1.5);
    }
  } finally {
    scene.dispose();
    canvas.remove();
  }
});

const cases: [Parameters<typeof stepFor>[0], Event, number][] = [
  ["deal", dealtEvent, STEP_MS.deal + STEP_MS.wallBreak],
  ["draw", { DrewHidden: { seat: 1 } }, STEP_MS.draw],
  ["draw", { Drew: { seat: 0, tile: 50 } }, STEP_MS.drawMine],
  ["discard", { Discarded: { seat: 0, tile: 3, tsumogiri: false, riichi: false } }, STEP_MS.discard],
  ["discard", { Discarded: { seat: 1, tile: 80, tsumogiri: false, riichi: false } }, STEP_MS.discard],
  ["tsumogiri", { Discarded: { seat: 0, tile: 13, tsumogiri: true, riichi: false } }, STEP_MS.tsumogiri],
  ["riichi", { Discarded: { seat: 0, tile: 3, tsumogiri: false, riichi: true } }, STEP_MS.riichi],
  ["riichiStick", { RiichiAccepted: { seat: 0 } }, STEP_MS.riichiStick],
  ["call", { Called: { seat: 1, meld: { Pon: { tiles: [13, 20, 21], called: 13, from: 0 } } } }, STEP_MS.call],
  ["dora", { DoraRevealed: 101 }, STEP_MS.dora],
];

/** Drive the scene with a fake clock until the promise settles; returns the elapsed ms. */
async function runToEnd(scene: ReturnType<typeof createTableScene> & object, p: Promise<void>): Promise<number> {
  let done = false;
  void p.then(() => { done = true; });
  let t = 0;
  scene.tick(t);
  while (!done && t < 5000) {
    t += 16;
    scene.tick(t);
    for (let i = 0; i < 6; i++) await Promise.resolve();
  }
  return t;
}

describe("animations", () => {
  it("lifts only the played tile, then sounds the hit before settling it", async () => {
    const sfx = { play: vi.fn() };
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true, autoRun: false, sfx })!;
    const step = stepFor("discard", { Discarded: { seat: 0, tile: 3, tsumogiri: false, riichi: false } });
    if (!("from" in step)) throw new Error("Expected a tile move");
    scene.snap(step.from);
    const done = scene.animate(step);
    scene.tick(0);
    scene.tick(110);
    expect(scene.meshPosition("t3")!.y).toBeGreaterThan(step.from.get("t3")!.pos[1]);
    expect(scene.meshPosition("t4")!.y).toBeCloseTo(step.from.get("t4")!.pos[1]);
    expect(sfx.play).not.toHaveBeenCalled();
    scene.tick(220);
    for (let i = 0; i < 8; i++) await Promise.resolve();
    expect(sfx.play).toHaveBeenCalledExactlyOnceWith("discard");
    const contact = scene.meshPosition("t3")!.y;
    scene.tick(250);
    expect(scene.meshPosition("t3")!.y).toBeGreaterThan(contact);
    scene.tick(280);
    await done;
    expect(scene.meshPosition("t3")!.y).toBeCloseTo(contact);
    scene.dispose();
  });

  it.each(cases)("each Step.kind resolves within its duration at speed 1: %s %#", async (kind, event, ms) => {
    const sfx = { play: vi.fn() };
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true, autoRun: false, sfx })!;
    const step = stepFor(kind, event);
    if ("from" in step && kind !== "deal") scene.snap(step.from);
    const elapsed = await runToEnd(scene, scene.animate(step));
    expect(elapsed).toBeLessThanOrEqual(ms + 32);
    expect(elapsed).toBeGreaterThan(0);
    if ("to" in step) expect(scene.meshCount()).toBe(step.to.size);
    expect(sfx.play).toHaveBeenCalledTimes(1);
    if (kind === "call") expect(sfx.play).toHaveBeenCalledWith("pon");
    scene.dispose();
  });

  it("a flushed animation cannot overwrite a newer layout", async () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true, autoRun: false, sfx: { play: () => {} } })!;
    const step = stepFor("discard", { Discarded: { seat: 0, tile: 3, tsumogiri: false, riichi: false } });
    if ("from" in step) scene.snap(step.from);
    const p = scene.animate(step);
    scene.tick(0);
    scene.tick(50);
    scene.flush();
    const newer = new Map([...layout(base())].slice(0, 7));
    scene.snap(newer);
    await runToEnd(scene, p);
    expect(scene.meshCount()).toBe(7);
    scene.dispose();
  });

  it("an animation still ends when no frames are drawn (background tab)", async () => {
    vi.useFakeTimers();
    try {
      const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true, autoRun: false, sfx: { play: () => {} } })!;
      const step = stepFor("discard", { Discarded: { seat: 0, tile: 3, tsumogiri: false, riichi: false } });
      if ("from" in step) scene.snap(step.from);
      let done = false;
      void scene.animate(step).then(() => { done = true; });
      await vi.advanceTimersByTimeAsync(3000);
      expect(done).toBe(true);
      expect(scene.meshCount()).toBe("to" in step ? step.to.size : -1);
      scene.dispose();
    } finally {
      vi.useRealTimers();
    }
  });

  it("riichi puts a stick on the tray", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true, autoRun: false })!;
    const before = layout(base());
    const after = layout(applyEvent(base(), { RiichiAccepted: { seat: 0 } }));
    expect(before.has("s0")).toBe(false);
    expect(after.get("s0")!.zone).toBe("stick");
    scene.snap(after);
    expect(scene.meshCount()).toBe(after.size);
    scene.dispose();
  });
});

describe("call-target highlight setting", () => {
  it("is a pale, soft yellow that keeps the face readable", () => {
    const r = (CALL_HIGHLIGHT.outline >> 16) & 255, g = (CALL_HIGHLIGHT.outline >> 8) & 255, b = CALL_HIGHLIGHT.outline & 255;
    expect(r).toBeGreaterThan(230);
    expect(g).toBeGreaterThan(220);
    expect(b).toBeLessThan(r);
    expect(CALL_HIGHLIGHT.intensity + CALL_HIGHLIGHT.pulse).toBeLessThanOrEqual(0.35);
  });
});

describe("riichi light burst", () => {
  it.each([[false, 32], [true, 8]])("plays for 1 s after the stick lands (lowSpec=%s)", async (lowSpec, count) => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec, autoRun: false, sfx: { play: () => {} } })!;
    const step = stepFor("riichiStick", { RiichiAccepted: { seat: 0 } });
    if ("from" in step) scene.snap(step.from);
    await runToEnd(scene, scene.animate(step));
    expect(scene.burstCount()).toBe(count);
    let t = 400;
    while (scene.burstCount() && t < 3000) {
      t += 16;
      scene.tick(t);
      for (let i = 0; i < 6; i++) await Promise.resolve();
    }
    expect(scene.burstCount()).toBe(0);
    expect(t).toBeGreaterThan(900);
    scene.dispose();
  });
});

describe("wall break animation at the deal", () => {
  const dealStep = () => stepFor("deal", dealtEvent);
  const mk = (lowSpec: boolean) =>
    createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec, autoRun: false, sfx: { play: vi.fn() } })!;
  const dist = (a: { x: number; z: number }, b: { x: number; z: number }) => Math.hypot(a.x - b.x, a.z - b.z);

  afterEach(() => vi.unstubAllGlobals());

  it("slides the two stacks at the break apart for about 400 ms, then they settle back", async () => {
    const scene = mk(false);
    const step = dealStep();
    const p = scene.animate(step);
    const gap0 = dist(scene.meshPosition("d13")!, scene.meshPosition("w0")!);
    scene.tick(0);
    scene.tick(200); // half way: widest
    const gapMid = dist(scene.meshPosition("d13")!, scene.meshPosition("w0")!);
    expect(gapMid).toBeGreaterThan(gap0 + 0.5);
    // the stack partners move with their stack
    expect(dist(scene.meshPosition("d12")!, scene.meshPosition("d13")!)).toBeCloseTo(
      dist({ x: layoutPos(step, "d12")[0], z: layoutPos(step, "d12")[2] }, { x: layoutPos(step, "d13")[0], z: layoutPos(step, "d13")[2] }), 5);
    let done = false;
    void p.then(() => { done = true; });
    scene.tick(400);
    for (let i = 0; i < 6; i++) await Promise.resolve();
    const gapEnd = dist(scene.meshPosition("d13")!, scene.meshPosition("w0")!);
    expect(gapEnd).toBeCloseTo(gap0, 5); // back on the layout, the deal starts from it
    expect(done).toBe(false); // the deal itself still has to play
    await runToEnd(scene, p);
    expect(done).toBe(true);
    scene.dispose();
  });

  it("is skipped for reduced motion but still runs in low-spec (four meshes, cheap)", async () => {
    vi.stubGlobal("matchMedia", () => ({ matches: true }));
    const calm = mk(false);
    const p1 = calm.animate(dealStep());
    const g0 = dist(calm.meshPosition("d13")!, calm.meshPosition("w0")!);
    calm.tick(0);
    calm.tick(200);
    expect(dist(calm.meshPosition("d13")!, calm.meshPosition("w0")!)).toBeCloseTo(g0, 5);
    await runToEnd(calm, p1);
    calm.dispose();
    vi.unstubAllGlobals();
    const low = mk(true);
    const p2 = low.animate(dealStep());
    const l0 = dist(low.meshPosition("d13")!, low.meshPosition("w0")!);
    low.tick(0);
    low.tick(200);
    expect(dist(low.meshPosition("d13")!, low.meshPosition("w0")!)).toBeGreaterThan(l0 + 0.5);
    await runToEnd(low, p2);
    low.dispose();
  });

  it("a snap during the break abandons it and the watchdog ends it without frames", async () => {
    vi.useFakeTimers();
    try {
      const scene = mk(false);
      let done = false;
      void scene.animate(dealStep()).then(() => { done = true; });
      await vi.advanceTimersByTimeAsync(5000); // no frames drawn at all (background tab)
      expect(done).toBe(true);
      scene.dispose();
    } finally {
      vi.useRealTimers();
    }
    const scene = mk(false);
    const newer = new Map([...layout(base())].slice(0, 7));
    const p = scene.animate(dealStep());
    scene.tick(0);
    scene.tick(100);
    scene.snap(newer);
    await runToEnd(scene, p);
    expect(scene.meshCount()).toBe(7);
    scene.dispose();
  });
});

function layoutPos(step: Step, key: string): [number, number, number] {
  return ("from" in step ? step.from.get(key)!.pos : [0, 0, 0]) as [number, number, number];
}
