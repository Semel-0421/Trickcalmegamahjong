import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { BoxGeometry, Group, Vector3 } from "three";
import { dealtView } from "./fixtures";
import { layout } from "./layout";
import { createTableScene, type RendererLike } from "./table3d";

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

describe("table3d", () => {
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
    const p = scene.project(new Vector3(...layout(dealtView()).get("t3")!.pos));
    expect(scene.pick(p.x, p.y)).toBe(3);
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

  it("pick returns tile under ray", () => {
    const scene = createTableScene(document.createElement("canvas"), { renderer: fakeRenderer(), lowSpec: true })!;
    scene.resize(800, 450);
    const l = layout(dealtView());
    scene.snap(l);
    const slot = l.get("t3")!;
    const p = scene.project(new Vector3(...slot.pos));
    expect(scene.pick(p.x, p.y)).toBe(3);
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
      winds: ["동", "남", "서", "북"], riichi: [false, false, false, false], me: 0,
    })).not.toThrow();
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
});
