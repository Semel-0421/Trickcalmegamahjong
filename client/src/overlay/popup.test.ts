import { afterEach, expect, test, vi } from "vitest";
import { makeCallPopup } from "./popup";

afterEach(() => {
  vi.useRealTimers();
  document.body.replaceChildren();
});

function show(seat: 0 | 1 | 2 | 3, mySeat: 0 | 1 | 2 | 3) {
  const stage = document.createElement("div");
  document.body.append(stage);
  stage.getBoundingClientRect = () => ({ left: 100, top: 50, width: 1000, height: 500 }) as DOMRect;
  void makeCallPopup(() => stage, () => mySeat)(seat, "퐁");
  const node = document.querySelector<HTMLElement>(".table-popup")!;
  document.body.replaceChildren();
  return node;
}

test("a call popup appears on the calling seat's side of the stage", () => {
  vi.useFakeTimers();
  const sides = ([[1, 1], [2, 1], [3, 1], [0, 1]] as const).map(([s, me]) => show(s, me).dataset.side);
  expect(sides).toEqual(["bottom", "right", "top", "left"]);
  const left = show(0, 1), right = show(2, 1), top = show(3, 1), me = show(1, 1);
  expect(parseFloat(left.style.left)).toBeLessThan(parseFloat(right.style.left));
  expect(parseFloat(top.style.top)).toBeLessThan(parseFloat(me.style.top));
  expect(parseFloat(me.style.left)).toBe(600);
});
