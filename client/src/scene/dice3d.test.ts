import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { Quaternion } from "three";
import { restingQuaternion, topFaceValue } from "./dice3d";
import { createTableScene, type RendererLike } from "./table3d";
import { Director, type OverlaySink, type SceneSink, type Step } from "./director";
import { dealtEvent, dealtView } from "./fixtures";
import type { Event } from "../protocol/Event";

const renderer = (): RendererLike => ({ setSize() {}, render() {}, dispose() {} });

beforeEach(() => {
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

/** Runs frames every 16 ms of fake time for `ms`. */
async function run(scene: { tick(n: number): void }, from: number, ms: number): Promise<number> {
  let t = from;
  for (; t < from + ms; t += 16) {
    scene.tick(t);
    await vi.advanceTimersByTimeAsync(16);
  }
  return t;
}

function make() {
  return createTableScene(document.createElement("canvas"), { renderer: renderer(), lowSpec: false, autoRun: false, sfx: { play: vi.fn() } })!;
}

describe("dice orientation", () => {
  it("puts every value on top for any yaw", () => {
    for (let v = 1; v <= 6; v++) for (const yaw of [0, 0.7, -2]) {
      expect(topFaceValue(restingQuaternion(v, yaw, new Quaternion()))).toBe(v);
    }
  });
});

describe("table3d dice", () => {
  it("rolls once, shows the label, ends with the values on top and removes the dice", async () => {
    const scene = make();
    scene.tick(0);
    let done = false;
    void scene.rollDice([[4, 6]]).then(() => { done = true; });
    const t = await run(scene, 0, 1000);
    expect(scene.diceState().visible).toBe(true);
    expect(scene.diceState().tops).toEqual([4, 6]);
    expect(scene.diceState().label).toBe("4 + 6 = 10");
    expect(done).toBe(false);
    await run(scene, t, 700);
    expect(done).toBe(true);
    expect(scene.diceState().visible).toBe(false);
    scene.dispose();
  });

  it("first hand: two rolls in sequence within about 2.1 s, each settles on its own values", async () => {
    const scene = make();
    scene.tick(0);
    let done = false;
    void scene.rollDice([[1, 2], [5, 5]]).then(() => { done = true; });
    let t = await run(scene, 0, 800);
    expect(scene.diceState().tops).toEqual([1, 2]);
    expect(scene.diceState().label).toBe("1 + 2 = 3");
    t = await run(scene, t, 1000);
    expect(scene.diceState().tops).toEqual([5, 5]);
    expect(scene.diceState().label).toBe("5 + 5 = 10");
    t = await run(scene, t, 600);
    expect(done).toBe(true);
    expect(t).toBeLessThanOrEqual(2450) // 2100 ms nominal plus frame steps;
    scene.dispose();
  });

  it("reduced motion: settled at once, label briefly, no tumble", async () => {
    vi.stubGlobal("matchMedia", (q: string) => ({ matches: q.includes("reduce") }));
    const scene = make();
    scene.tick(0);
    let done = false;
    void scene.rollDice([[3, 2]]).then(() => { done = true; });
    await vi.advanceTimersByTimeAsync(1);
    expect(scene.diceState()).toEqual({ visible: true, tops: [3, 2], label: "3 + 2 = 5" });
    await run(scene, 0, 700);
    expect(done).toBe(true);
    expect(scene.diceState().visible).toBe(false);
    scene.dispose();
  });

  it("flush mid-roll ends it and removes the dice", async () => {
    const scene = make();
    scene.tick(0);
    let done = false;
    void scene.rollDice([[2, 2]]).then(() => { done = true; });
    await run(scene, 0, 200);
    scene.flush();
    await vi.advanceTimersByTimeAsync(1);
    expect(done).toBe(true);
    expect(scene.diceState().visible).toBe(false);
    scene.dispose();
  });

  it("watchdog finishes the roll without frames", async () => {
    const scene = make();
    let done = false;
    void scene.rollDice([[6, 6]]).then(() => { done = true; });
    await vi.advanceTimersByTimeAsync(5000);
    expect(done).toBe(true);
    scene.dispose();
  });
});

describe("director with 3D dice", () => {
  it("rolls on the sink before the deal animates and skips the 2D overlay", async () => {
    const order: string[] = [];
    const sink: SceneSink = {
      snap() {}, setSpeed() {}, flush() {},
      async animate(step: Step) { order.push(step.kind); },
      async rollDice(rolls) { order.push(`dice:${JSON.stringify(rolls)}`); },
    };
    const overlay = { dice: vi.fn(), breakDice: vi.fn(), cutIn: async () => {}, callPopup: async () => {}, winScreen: async () => {} } as unknown as OverlaySink;
    const director = new Director(sink, overlay, () => 0);
    const diceEvent: Event = { DiceRolled: { rolls: [[1, 2], [4, 4]], roller: 2, dealer: 1, break_at: 0 } };
    director.push({ view: dealtView(), events: [diceEvent, dealtEvent] });
    await director.idle();
    expect(order).toEqual(["dice:[[1,2],[4,4]]", "deal"]);
    expect(overlay.dice).not.toHaveBeenCalled();
  });

  it("later hand: one roll before the deal", async () => {
    const order: string[] = [];
    const sink: SceneSink = {
      snap() {}, setSpeed() {}, flush() {},
      async animate(step: Step) { order.push(step.kind); },
      async rollDice(rolls) { order.push(`dice:${JSON.stringify(rolls)}`); },
    };
    const overlay = { cutIn: async () => {}, callPopup: async () => {}, winScreen: async () => {} } as unknown as OverlaySink;
    const director = new Director(sink, overlay, () => 0);
    const e: Event = { WallBreakRolled: { roll: [3, 4], dealer: 1, break_at: 0 } };
    director.push({ view: dealtView(), events: [e, dealtEvent] });
    await director.idle();
    expect(order).toEqual(["dice:[[3,4]]", "deal"]);
  });
});

describe("director dealing state", () => {
  function gated() {
    const gates: (() => void)[] = [];
    const wait = () => new Promise<void>(r => gates.push(r));
    const sink: SceneSink = { snap() {}, setSpeed() {}, flush() {}, animate: () => wait(), rollDice: () => wait() };
    const overlay = { cutIn: async () => {}, callPopup: async () => {}, winScreen: async () => {} } as unknown as OverlaySink;
    const director = new Director(sink, overlay, () => 0);
    const changes: boolean[] = [];
    director.onDealingChange(d => changes.push(d));
    const open = async () => { gates.shift()!(); await Promise.resolve(); await Promise.resolve(); await Promise.resolve(); };
    return { director, changes, open };
  }

  it("is dealing from the dice until the deal step has finished", async () => {
    const { director, changes, open } = gated();
    const diceEvent: Event = { DiceRolled: { rolls: [[1, 2], [4, 4]], roller: 2, dealer: 1, break_at: 0 } };
    expect(director.isDealing()).toBe(false);
    director.push({ view: dealtView(), events: [diceEvent, dealtEvent] });
    expect(director.isDealing()).toBe(true);
    await open(); // dice done, deal playing
    expect(director.isDealing()).toBe(true);
    await open(); // deal done
    expect(director.isDealing()).toBe(false);
    expect(changes).toEqual([true, false]);
  });

  it("a later hand (break roll + deal) is dealing too, a reconnect view is not", async () => {
    const { director, open } = gated();
    director.push({ view: dealtView(), events: [{ WallBreakRolled: { roll: [3, 4], dealer: 1, break_at: 0 } }, dealtEvent] });
    expect(director.isDealing()).toBe(true);
    await open(); await open();
    expect(director.isDealing()).toBe(false);
    const again = gated();
    again.director.push({ view: dealtView(), events: [] }, { reconnect: true });
    expect(again.director.isDealing()).toBe(false);
    expect(again.changes).toEqual([]);
  });
});
