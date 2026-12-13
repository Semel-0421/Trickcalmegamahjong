import { afterEach, expect, it, vi } from "vitest";
import type { Event } from "./protocol/Event";
import type { PlayerView } from "./protocol/PlayerView";
import { initialState } from "./state";
import { passiveUpdate, scheduleDraw } from "./scheduleDraw";

afterEach(() => vi.unstubAllGlobals());

it("renders the latest passive state once and cancels a queued frame on immediate draws", () => {
  const frames = new Map<number, FrameRequestCallback>();
  let id = 0;
  vi.stubGlobal("requestAnimationFrame", (cb: FrameRequestCallback) => {
    frames.set(id, cb);
    return id++;
  });
  vi.stubGlobal("cancelAnimationFrame", (key: number) => frames.delete(key));
  let state = 1;
  const seen: number[] = [];
  const draw = scheduleDraw(() => seen.push(state));
  draw(true);
  state++;
  draw(true);
  expect(seen).toEqual([]);
  expect(frames.size).toBe(1);
  frames.get(0)!(0);
  frames.delete(0);
  expect(seen).toEqual([2]);
  draw(true);
  expect(frames.size).toBe(1);
  state++;
  draw();
  expect(frames.size).toBe(0);
  expect(seen).toEqual([2, 3]);
});

it("keeps legal actions, pending acknowledgements, reconnects and round boundaries immediate", () => {
  const table = { ...initialState, screen: "table" as const, view: { legal_actions: [] } as unknown as PlayerView };
  const active = { ...table, view: { legal_actions: ["Pass"] } as PlayerView };
  const events = [{ DrewHidden: { seat: 1 } }] as Event[];
  expect(passiveUpdate(table, table, events)).toBe(true);
  expect(passiveUpdate(initialState, table, events)).toBe(false);
  expect(passiveUpdate(active, table, events)).toBe(false);
  expect(passiveUpdate(table, active, events)).toBe(false);
  expect(passiveUpdate({ ...table, pending: true }, table, events)).toBe(false);
  expect(passiveUpdate(table, table, [])).toBe(false);
  for (const event of [{ Dealt: {} }, { Win: {} }, { Draw: {} }]) {
    expect(passiveUpdate(table, table, [...events, event as Event])).toBe(false);
  }
});
