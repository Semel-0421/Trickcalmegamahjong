import { afterEach, expect, test, vi } from "vitest";
import type { HandResult } from "../state";
import { initialState } from "../state";
import { winEvent } from "../scene/fixtures";
import { buildResultDialog } from "./winScreen";

afterEach(() => { document.body.replaceChildren(); });

function dialog(han: number, next = vi.fn()) {
  const event = winEvent(1);
  if ("Win" in event) {
    event.Win.hand = [0, 4, 8, 12, 16, 20, 36, 40, 44, 72, 76, 80, 108, 109];
    event.Win.win_tile = 109;
    event.Win.result.han = han;
    event.Win.result.yaku = [["Riichi", 1], ["Tanyao", 1], ["Pinfu", 1]];
    event.Win.deltas = [0, 8000, -8000, 0];
  }
  const layer = buildResultDialog({ event, before: [0, 0, 0, 0], after: [0, 0, 0, 0] } as HandResult, initialState, next);
  document.body.append(layer);
  return { layer, next };
}

test("winning tile is set apart with ロン and no longer in the hand row", () => {
  const { layer } = dialog(5);
  expect(layer.querySelector(".result-win span")?.textContent).toBe("ロン");
  expect(layer.querySelectorAll(".result-win .winning-tile")).toHaveLength(1);
  expect(layer.querySelectorAll(".result-tiles > .tile")).toHaveLength(13);
});

test("mangan shows a stamp, below mangan does not", () => {
  expect(dialog(5).layer.querySelector(".result-stamp")?.getAttribute("aria-label")).toBe("満貫");
  document.body.replaceChildren();
  expect(dialog(3).layer.querySelector(".result-stamp")).toBeNull();
});

test("total line with the stamp is the first thing in the content, everything is shown at once", () => {
  const { layer } = dialog(5);
  const content = layer.querySelector(".hand-result-content")!;
  const total = content.firstElementChild!;
  expect(total.classList.contains("result-total")).toBe(true);
  expect(total.textContent).toContain("5판");
  expect(total.textContent).toContain("8,000점");
  expect(total.querySelector(".result-stamp")).not.toBeNull();
  expect(total.compareDocumentPosition(layer.querySelector(".result-hand")!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(layer.querySelectorAll(".yaku-lines li")).toHaveLength(3);
});

test("a tap outside the button continues once", () => {
  const { layer, next } = dialog(5);
  layer.querySelector<HTMLElement>(".result-total")!.click();
  layer.querySelector<HTMLElement>(".result-total")!.click();
  expect(next).toHaveBeenCalledOnce();
});
