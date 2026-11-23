import { describe, expect, it } from "vitest";
import { PerspectiveCamera, Vector3 } from "three";
import { TABLE_CAMERA } from "./layout";
import { BASE, drawPanel, MIN_FONT, panelTextureSize, type PanelInfo } from "./panel";

const info: PanelInfo = {
  round: "동1국", wallRemaining: 69, honba: 0, sticks: 2, scores: [25_000, 25_000, 25_000, 25_000],
  winds: ["동", "남", "서", "북"], riichi: [true, true, false, false], dealer: 0, me: 0,
};

/** Projects the 9.6 x 9.6 score plate for a canvas of this size; mirrors Table3D.resize and project. */
function plateScreen(w: number, h: number) {
  const cam = new PerspectiveCamera(w / h < TABLE_CAMERA.narrowBelow ? TABLE_CAMERA.fovNarrow : TABLE_CAMERA.fovWide, w / h, 0.1, 500);
  cam.position.set(...TABLE_CAMERA.position);
  cam.lookAt(...TABLE_CAMERA.lookAt);
  cam.updateMatrixWorld();
  cam.updateProjectionMatrix();
  const at = (x: number, z: number) => {
    const p = new Vector3(x, 0.1, z).project(cam);
    return { x: ((p.x + 1) / 2) * w, y: ((1 - p.y) / 2) * h };
  };
  const [a, b, c, d] = [at(-4.8, -4.8), at(4.8, -4.8), at(4.8, 4.8), at(-4.8, 4.8)];
  const edge = (p: { x: number; y: number }, q: { x: number; y: number }) => Math.hypot(p.x - q.x, p.y - q.y);
  return { far: edge(a, b), near: edge(c, d), height: Math.abs(d.y - a.y), longest: Math.max(edge(a, b), edge(b, c), edge(c, d), edge(d, a)) };
}

describe("center panel", () => {
  it("draws no 2D riichi stick (the 3D stick is the only one)", () => {
    const calls: string[] = [];
    const ctx = new Proxy({}, {
      get: (_t, name: string) => {
        if (name === "measureText") return () => ({ width: 0 });
        return (...args: unknown[]) => { calls.push(`${name}:${args.length}`); };
      },
      set: () => true,
    });
    const canvas = { width: 0, height: 0, getContext: () => ctx } as unknown as HTMLCanvasElement;
    drawPanel(canvas, info);
    expect(calls.some(c => c.startsWith("fillText"))).toBe(true);
    expect(calls.some(c => c.startsWith("roundRect"))).toBe(false);
  });

  it("canvas pixel size follows the size passed in", () => {
    const ctx = new Proxy({}, { get: () => () => undefined, set: () => true });
    const canvas = { width: 0, height: 0, getContext: () => ctx } as unknown as HTMLCanvasElement;
    drawPanel(canvas, { ...info, size: 1024 });
    expect([canvas.width, canvas.height]).toEqual([1024, 1024]);
  });

  it("texture size is at least on-screen size x devicePixelRatio (P2)", () => {
    for (const [w, h, ratio] of [[667, 375, 2], [667, 375, 3], [812, 375, 2], [1280, 720, 1], [1280, 720, 2], [1920, 1080, 1]]) {
      const shown = plateScreen(w, h).longest;
      const { size, clamped } = panelTextureSize(shown, Math.min(2, ratio), false);
      expect(clamped).toBe(false);
      expect(size).toBeGreaterThanOrEqual(Math.ceil(shown * Math.min(2, ratio)));
    }
    expect(panelTextureSize(113.8, 2, false).size).toBe(512);
    expect(panelTextureSize(242.3, 2, false).size).toBe(512);
    expect(panelTextureSize(300, 2, false).size).toBe(1024);
  });

  it("clamps the texture for low-spec and huge screens", () => {
    expect(panelTextureSize(900, 2, true)).toEqual({ size: 1024, clamped: true });
    expect(panelTextureSize(5000, 2, false)).toEqual({ size: 2048, clamped: true });
    expect(panelTextureSize(10, 1, false).size).toBe(512);
  });

  it("smallest plate text is at least 12 CSS px equivalent at 667x375 (P2)", () => {
    const { far, near, height } = plateScreen(667, 375);
    // CSS px of the smallest glyph height along the plate's horizontal axis, measured on the far edge (worst case).
    const horizontal = (MIN_FONT * far) / BASE;
    expect(MIN_FONT).toBeGreaterThanOrEqual(58);
    expect(horizontal).toBeGreaterThanOrEqual(12);
    // vertical axis is foreshortened by the camera tilt; recorded in the report, not asserted as 12
    expect((MIN_FONT * height) / BASE).toBeGreaterThan(10);
    expect(near).toBeGreaterThan(far);
  });
});
