import { describe, expect, it } from "vitest";
import { Tweens, easeOutCubic, easeInOutQuad, easeOutBack } from "./tween";

describe("tween", () => {
  it("reaches 1 at duration", async () => {
    const t = new Tweens();
    const ks: number[] = [];
    const p = t.add(100, (k) => ks.push(k), (x) => x);
    t.update(0);
    t.update(50);
    expect(ks[ks.length - 1]).toBeCloseTo(0.5);
    t.update(100);
    await p;
    expect(ks[ks.length - 1]).toBe(1);
  });

  it("speed 2 halves duration", async () => {
    const t = new Tweens();
    t.speed = 2;
    let last = 0;
    const p = t.add(100, (k) => (last = k), (x) => x);
    t.update(0);
    t.update(50);
    await p;
    expect(last).toBe(1);
  });

  it("finishAll resolves pending with k=1", async () => {
    const t = new Tweens();
    let a = 0;
    let b = 0;
    const pa = t.add(1000, (k) => (a = k));
    const pb = t.add(500, (k) => (b = k));
    t.finishAll();
    await Promise.all([pa, pb]);
    expect(a).toBe(1);
    expect(b).toBe(1);
  });

  it("eases are 0 at 0 and 1 at 1", () => {
    for (const e of [easeOutCubic, easeInOutQuad, easeOutBack]) {
      expect(e(0)).toBeCloseTo(0);
      expect(e(1)).toBeCloseTo(1);
    }
  });
});
