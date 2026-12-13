import { describe, expect, it, vi } from "vitest";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import { Director, type OverlaySink, type SceneSink, type Step } from "./director";
import { dealtEvent, dealtView, winEvent } from "./fixtures";
import { applyEvent, layout, type Slot } from "./layout";

class FakeSink implements SceneSink {
  snaps: Map<string, Slot>[] = [];
  steps: Step[] = [];
  speeds: number[] = [];
  flushed = 0;
  hold = false;
  pending: (() => void)[] = [];
  current: Map<string, Slot> | null = null;
  snap(l: Map<string, Slot>) {
    this.snaps.push(l);
    this.current = l;
  }
  animate(step: Step) {
    this.steps.push(step);
    if ("to" in step) this.current = step.to;
    if (!this.hold) return Promise.resolve();
    return new Promise<void>(r => this.pending.push(r));
  }
  setSpeed(s: number) {
    this.speeds.push(s);
  }
  flush() {
    this.flushed++;
    this.pending.splice(0).forEach(r => r());
  }
}

class FakeOverlay implements OverlaySink {
  wins: [number, number][] = [];
  dices: number[] = [];
  async dice(d: { dealer: number }) {
    this.dices.push(d.dealer);
  }
  breaks: number[] = [];
  async breakDice(d: { dealer: number }) {
    this.breaks.push(d.dealer);
  }
  async cutIn() {}
  async callPopup() {}
  fx: (string | undefined)[] = [];
  async winScreen(_e: Event, _tier: number, index: number, fx?: { tier: string }) {
    this.wins.push([_tier, index]);
    this.fx.push(fx?.tier);
  }
}

function setup() {
  const sink = new FakeSink();
  const overlay = new FakeOverlay();
  const director = new Director(sink, overlay, () => 0);
  return { sink, overlay, director };
}

const drewHidden: Event = { DrewHidden: { seat: 1 } };

/** A chain of views, one hidden draw each, none of them my turn. */
function chain(n: number) {
  let v = dealtView();
  const updates = [];
  for (let i = 0; i < n; i++) {
    v = applyEvent(v, drewHidden);
    updates.push({ view: v, events: [drewHidden] });
  }
  return updates;
}

describe("director", () => {
  it("shares the boundary layout and recomputes it on a new snapshot", async () => {
    const { director, sink } = setup();
    const [first, second] = chain(2);
    director.push(first, { reconnect: true });
    const before = sink.current;
    director.push(second);
    await director.idle();
    const step = sink.steps[0];
    if (!("from" in step)) throw Error("expected draw");
    expect(step.from).toBe(before);
    expect(step.to).not.toBe(before);
    expect(step.to).toEqual(layout(second.view));
  });

  it("caps the non-win overlay wait without cutting the scene animation short", async () => {
    vi.useFakeTimers();
    try {
      const { director, sink, overlay } = setup();
      vi.spyOn(overlay, "cutIn").mockImplementation(() => new Promise(() => {}));
      const view = dealtView();
      director.push({ view, events: [] });
      sink.hold = true;
      const event: Event = { Discarded: { seat: 1, tile: 12, riichi: true, tsumogiri: false } };
      director.push({ view, events: [event, drewHidden] });
      await vi.advanceTimersByTimeAsync(699);
      expect(sink.steps.map(step => step.kind)).toEqual(["riichi"]);
      await vi.advanceTimersByTimeAsync(1);
      expect(sink.steps.map(step => step.kind)).toEqual(["riichi"]);
      sink.hold = false;
      sink.flush();
      await director.idle();
      expect(sink.steps.map(step => step.kind)).toEqual(["riichi", "draw"]);
    } finally {
      vi.useRealTimers();
    }
  });

  it("plays the call clip alongside its popup", async () => {
    const { director, overlay } = setup();
    const cutIn = vi.spyOn(overlay, "cutIn");
    const popup = vi.spyOn(overlay, "callPopup");
    const view = dealtView();
    director.push({ view, events: [] });
    director.push({ view, events: [{ Called: { seat: 1, meld: {
      Pon: { tiles: [0, 1, 2], called: 0, from: 0 },
    } } }] });
    await director.idle();
    expect(cutIn).toHaveBeenCalledExactlyOnceWith(1, "riichi", undefined, "pon");
    expect(popup).toHaveBeenCalledExactlyOnceWith(1, "퐁");
  });

  it("dice event shows the dice overlay before the deal and the deal still plays", async () => {
    const { sink, overlay, director } = setup();
    const diceEvent: Event = { DiceRolled: { rolls: [[1, 2], [4, 4]], roller: 2, dealer: 1, break_at: 0 } };
    director.push({ view: dealtView(), events: [diceEvent, dealtEvent] });
    await director.idle();
    expect(overlay.dices).toEqual([1]);
    expect(sink.steps.map(s => s.kind)).toEqual(["deal"]);
  });

  it("the undealt full wall is on the table under the dice, before the deal animates", async () => {
    const { sink, overlay, director } = setup();
    const order: string[] = [];
    overlay.dice = async () => { order.push(`dice(wall=${sink.current?.has("w0")},hand=${sink.current?.has("t0")})`); };
    const origAnimate = sink.animate.bind(sink);
    sink.animate = step => { order.push(step.kind); return origAnimate(step); };
    const diceEvent: Event = { DiceRolled: { rolls: [[1, 2], [4, 4]], roller: 2, dealer: 1, break_at: 0 } };
    director.push({ view: dealtView(), events: [diceEvent, dealtEvent] });
    await director.idle();
    expect(order).toEqual(["dice(wall=true,hand=false)", "deal"]);
  });

  it("later hand: wall-break dice plays before the deal, layout uses the new view's break", async () => {
    const { sink, overlay, director } = setup();
    const ev: Event = { WallBreakRolled: { roll: [3, 4], dealer: 2, break_at: 1 } };
    const view = { ...dealtView(), wall_break: { seat: 1, stacks: 7 } };
    director.push({ view, events: [ev, dealtEvent] });
    await director.idle();
    expect(overlay.breaks).toEqual([2]);
    expect(overlay.dices).toEqual([]);
    expect(sink.steps.map(s => s.kind)).toEqual(["deal"]);
    expect(sink.snaps.at(-1)).toEqual(layout(view));
  });

  it("second hand: the deal step lays the wall out from the new break, not the first hand's", async () => {
    const { sink, director } = setup();
    const first = { ...dealtView(), wall_break: { seat: 0, stacks: 7 } };
    director.push({ view: first, events: [] });
    const ev: Event = { WallBreakRolled: { roll: [5, 6], dealer: 1, break_at: 2 } };
    const next = { ...dealtView(), wall_break: { seat: 2, stacks: 11 } };
    director.push({ view: next, events: [ev, dealtEvent, { Drew: { seat: 1, tile: 14 } }] });
    await director.idle();
    const deal = sink.steps.find(step => step.kind === "deal")!;
    expect("from" in deal && deal.from.get("w0")!.pos).toEqual(layout({ ...next, wall_remaining: 122 }).get("w0")!.pos);
    expect("to" in deal && deal.to.get("w60")!.pos).toEqual(layout(next).get("w60")!.pos);
    expect("to" in deal && deal.to.get("w60")!.pos).not.toEqual(layout(first).get("w60")!.pos);
  });

  it("reconnect snaps without animation", async () => {
    const { sink, director } = setup();
    const view = dealtView();
    director.push({ view, events: [dealtEvent, { Drew: { seat: 0, tile: 13 } }] }, { reconnect: true });
    await director.idle();
    expect(sink.steps).toHaveLength(0);
    expect(sink.snaps.at(-1)).toEqual(layout(view));
  });

  it("reconnect lays the wall out from the view's break, no dice event needed", async () => {
    const { sink, director } = setup();
    const view = { ...dealtView(), wall_break: { seat: 3, stacks: 9 } };
    director.push({ view, events: [] }, { reconnect: true });
    await director.idle();
    expect(sink.snaps.at(-1)).toEqual(layout(view, { seat: 3, stacks: 9 }));
    expect(sink.snaps.at(-1)).not.toEqual(layout({ ...view, wall_break: { seat: 0, stacks: 7 } }));
  });

  it("burst ends on latest layout", async () => {
    const { sink, director } = setup();
    sink.hold = true;
    const updates = chain(10);
    director.push({ view: dealtView(), events: [dealtEvent] });
    for (const u of updates) director.push(u);
    sink.hold = false;
    sink.flush();
    await director.idle();
    expect(sink.flushed).toBeGreaterThan(0);
    expect(sink.current).toEqual(layout(updates[9].view));
  });

  it("my turn flushes queue", async () => {
    const { sink, director } = setup();
    sink.hold = true;
    const [a, b, c] = chain(3);
    director.push(a);
    director.push(b);
    const mine = { view: { ...c.view, legal_actions: [{ Discard: 13 }] }, events: c.events };
    director.push(mine);
    await director.idle();
    expect(sink.steps).toHaveLength(1);
    expect(sink.flushed).toBeGreaterThan(0);
    expect(sink.current).toEqual(layout(mine.view));
  });

  it("my turn still plays the deal and snaps to the latest layout afterwards", async () => {
    const { sink, director } = setup();
    const view = { ...dealtView(), legal_actions: [{ Discard: 13 }] as PlayerView["legal_actions"] };
    director.push({ view, events: [dealtEvent, { Drew: { seat: 0, tile: 13 } }] });
    await director.idle();
    expect(sink.steps.map(s => s.kind)).toEqual(["deal"]);
    expect(sink.current).toEqual(layout(view));
  });

  it("win never fast-forwarded", async () => {
    const { sink, overlay, director } = setup();
    sink.hold = true;
    const view = dealtView();
    director.push({ view, events: [] });
    director.push({ view, events: [winEvent(0)] });
    for (const u of chain(10)) director.push(u);
    director.push({ view: { ...view, legal_actions: [{ Discard: 13 }] }, events: [] });
    expect(sink.flushed).toBe(0);
    sink.hold = false;
    sink.pending.splice(0).forEach(r => r());
    await director.idle();
    expect(sink.flushed).toBe(0);
    expect(overlay.wins).toHaveLength(1);
  });

  it("presentation done fires once per update", async () => {
    const { overlay, director } = setup();
    let done = 0;
    director.onPresentationDone(() => done++);
    const view = dealtView();
    director.push({ view, events: [] });
    director.push({ view, events: [winEvent(0), winEvent(2)] });
    await director.idle();
    expect(done).toBe(1);
    expect(overlay.wins.map(w => w[1])).toEqual([0, 1]);
    director.push({ view, events: [winEvent(1)] });
    await director.idle();
    expect(done).toBe(2);
  });

  it("double ron plays the tile effect only for the higher win", async () => {
    const { overlay, director } = setup();
    const view = dealtView();
    director.push({ view, events: [] });
    const high = winEvent(2);
    if ("Win" in high) high.Win.result.han = 12;
    const low = winEvent(0);
    if ("Win" in low) low.Win.result.han = 5;
    director.push({ view, events: [low, high] });
    await director.idle();
    expect(overlay.fx).toEqual([undefined, "t3"]);
  });

  it("deal animates from an empty table to the dealt layout", async () => {
    const { sink, director } = setup();
    const view = dealtView();
    director.push({ view, events: [dealtEvent] });
    await director.idle();
    const step = sink.steps[0];
    expect(step.kind).toBe("deal");
    if ("to" in step) {
      expect(step.to).toEqual(layout(view));
      expect(step.from.size).toBe(136);
    }
  });
});
