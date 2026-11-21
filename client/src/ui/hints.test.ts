import { expect, test, vi } from "vitest";
import { dealtView } from "../scene/fixtures";
import { currentWaits, tenpaiDiscards, visibleCount, waitHint } from "./hints";

test("current waits only for a 13-tile hand, with unseen counts", () => {
  const waits = vi.fn(() => [13]);
  const view = dealtView({ my_draw: null, my_hand: Array.from({ length: 13 }, (_, i) => i * 4) });
  const list = currentWaits(view, waits);
  expect(list).toEqual([{ kind: 13, left: 4 - visibleCount(view, 13) }]);
  expect(currentWaits({ ...view, my_draw: 100 }, waits)).toEqual([]);
});

test("tenpai discards mark every tile of a kind whose discard leaves tenpai", () => {
  const view = dealtView({ my_hand: Array.from({ length: 13 }, (_, i) => i * 4), my_draw: 1 });
  const marks = tenpaiDiscards(view, tiles => (tiles.filter(id => id < 4).length === 1 ? [5] : []));
  expect(marks.has(1)).toBe(true);
  expect(marks.has(0)).toBe(true);
  expect(marks.has(4)).toBe(false);
});

test("wait hint button toggles the wait panel", () => {
  const hint = waitHint([{ kind: 13, left: 2 }, { kind: 16, left: 0 }])!;
  const toggle = hint.querySelector<HTMLButtonElement>(".wait-hint-toggle")!;
  const panel = hint.querySelector<HTMLElement>(".wait-hint-panel")!;
  expect(panel.hidden).toBe(true);
  toggle.click();
  expect(panel.hidden).toBe(false);
  expect(panel.querySelectorAll(".wait-hint-tile")).toHaveLength(2);
  expect(panel.querySelector(".is-dead")).not.toBeNull();
  expect(waitHint([])).toBeNull();
});

import { furitenBadge, riichiCheck } from "./hints";

test("riichi check flags furiten when a wait is in my own river or is the discard", () => {
  const base = dealtView({ my_hand: Array.from({ length: 13 }, (_, i) => i * 4), my_draw: 100 });
  const waits = () => [5];
  expect(riichiCheck(base, 100, waits)).toEqual({ waits: [5], furiten: false });
  const discarded = { ...base, rivers: [[{ tile: 21, tsumogiri: false, riichi_declare: false, called_by: null }], [], [], []] } as typeof base;
  expect(riichiCheck(discarded, 100, waits).furiten).toBe(true);
  expect(riichiCheck(base, 20, waits).furiten).toBe(true);
});

test("furiten badge only when a current wait is in my river", () => {
  const view = dealtView({ rivers: [[{ tile: 21, tsumogiri: false, riichi_declare: false, called_by: null }], [], [], []] });
  expect(furitenBadge(view, [{ kind: 5 }])?.textContent).toBe("후리텐");
  expect(furitenBadge(view, [{ kind: 6 }])).toBeNull();
});
