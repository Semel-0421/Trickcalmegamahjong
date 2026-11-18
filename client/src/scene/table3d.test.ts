import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Vector3 } from "three";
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

describe("table3d", () => {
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

  it("low spec turns shadows off", () => {
    const renderer = { ...fakeRenderer(), shadowMap: { enabled: true } };
    const scene = createTableScene(document.createElement("canvas"), { renderer, lowSpec: true })!;
    expect(renderer.shadowMap.enabled).toBe(false);
    scene.setLowSpec(false);
    expect(renderer.shadowMap.enabled).toBe(true);
    scene.dispose();
  });
});
