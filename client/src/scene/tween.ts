export type Ease = (t: number) => number;

export const easeOutCubic: Ease = (t) => 1 - Math.pow(1 - t, 3);
export const easeInOutQuad: Ease = (t) => (t < 0.5 ? 2 * t * t : 1 - Math.pow(-2 * t + 2, 2) / 2);
export const easeOutBack: Ease = (t) => {
  const c1 = 1.70158;
  const c3 = c1 + 1;
  return 1 + c3 * Math.pow(t - 1, 3) + c1 * Math.pow(t - 1, 2);
};

interface Item {
  duration: number;
  elapsed: number;
  step: (k: number) => void;
  ease: Ease;
  resolve: () => void;
}

export class Tweens {
  speed = 1;
  private items: Item[] = [];
  private last: number | null = null;

  get active(): boolean { return this.items.length > 0; }

  add(durationMs: number, step: (k: number) => void, ease: Ease = (t) => t): Promise<void> {
    return new Promise((resolve) => {
      this.items.push({ duration: durationMs, elapsed: 0, step, ease, resolve });
    });
  }

  update(nowMs: number): void {
    const dt = this.last === null ? 0 : Math.max(0, nowMs - this.last) * this.speed;
    this.last = nowMs;
    if (!this.active) return;
    const items = this.items;
    this.items = [];
    for (const it of items) {
      it.elapsed += dt;
      const raw = it.duration <= 0 ? 1 : Math.min(1, it.elapsed / it.duration);
      it.step(raw >= 1 ? 1 : it.ease(raw));
      if (raw >= 1) it.resolve();
      else this.items.push(it);
    }
  }

  finishAll(): void {
    const items = this.items;
    this.items = [];
    for (const it of items) {
      it.step(1);
      it.resolve();
    }
  }
}
