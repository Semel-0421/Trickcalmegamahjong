import { expect, test, vi } from "vitest";
import type { Action } from "../protocol/Action";
import type { PlayerView } from "../protocol/PlayerView";
import { initialState } from "../state";
import { tableScreen } from "./table";

function setup(actions: Action[] = [], pending = false) {
  const view: PlayerView = {
    seat: 2, my_hand: [8, 4, 0], my_draw: 12, others_hand_sizes: [13, 13, 4, 13],
    melds: [[], [], [], []], riichi: [false, true, false, false],
    rivers: [[], [
      { tile: 44, tsumogiri: true, riichi_declare: false, called_by: null },
      { tile: 48, tsumogiri: false, riichi_declare: true, called_by: null },
      { tile: 52, tsumogiri: false, riichi_declare: false, called_by: 2 },
    ], [], []],
    scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    dora_indicators: [31], round: [27, 1], deposits: 0, honba: 0,
    wall_remaining: 52, legal_actions: actions,
  };
  const send = vi.fn(() => true);
  const screen = tableScreen(view, { ...initialState, pending }, send);
  const action = (name: string) => screen.querySelector<HTMLButtonElement>(`[data-action="${name}"]`)!;
  const tile = (id: number) => screen.querySelector<HTMLButtonElement>(`button[data-tile="${id}"]`);
  return { screen, send, action, tile };
}

test("seats_placed_relative_to_me", () => {
  const { screen } = setup();
  expect([...screen.querySelectorAll<HTMLElement>("[data-position]")].map(
    node => [node.dataset.seat, node.dataset.position],
  )).toEqual([["0", "top"], ["1", "left"], ["2", "bottom"], ["3", "right"]]);
  expect(screen.querySelectorAll("[data-seat='1'] .tile-back")).toHaveLength(13);
});

test("tsumogiri_dimmed", () => {
  expect(setup().screen.querySelector(".river [data-tile='44'] .tile-dim")).not.toBeNull();
});

test("riichi_tile_sideways", () => {
  expect(setup().screen.querySelector(".river [data-tile='48'] .tile-sideways")).not.toBeNull();
});

test("called_tile_marked", () => {
  const called = setup().screen.querySelector(".river [data-tile='52']");
  expect(called?.classList.contains("called-away")).toBe(true);
  expect(called?.getAttribute("title")).toContain("오른쪽");
});

test("discard_click_sends_once", () => {
  const { send, tile } = setup([{ Discard: 12 }, { Discard: 0 }]);
  const button = tile(12)!;
  button.click();
  button.click();
  tile(0)?.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Discard: 12 } });
});

test("illegal_tile_not_clickable", () => {
  const { tile } = setup([{ Discard: 4 }]);
  expect(tile(4)?.disabled).toBe(false);
  expect(tile(0)?.disabled ?? true).toBe(true);
});

test("riichi_mode_only_legal_tiles", () => {
  const { action, send, tile } = setup([{ Riichi: 4 }, { Discard: 0 }]);
  action("Riichi").click();
  expect(tile(0)?.disabled ?? true).toBe(true);
  expect(tile(4)?.disabled).toBe(false);
  tile(4)?.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Riichi: 4 } });
});

test("response_buttons_from_legal_actions", () => {
  const { action } = setup(["Ron", { Pon: [0, 4] }, { Chi: [4, 8] }, "Daiminkan", "Pass"]);
  for (const [key, label] of [["Ron", "론"], ["Pon", "퐁"], ["Chi", "치"], ["Kan", "깡"], ["Pass", "통과"]]) {
    expect(action(key).textContent).toContain(label);
  }
  expect(action("Tsumo")).toBeNull();
});

test("chi_choice_when_multiple", () => {
  const second: Action = { Chi: [4, 8] };
  const { action, send, screen } = setup([{ Chi: [0, 4] }, second, "Pass"]);
  action("Chi").click();
  expect(send).not.toHaveBeenCalled();
  screen.querySelectorAll<HTMLButtonElement>("[data-choice]")[1].click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: second });
});

test("inputs_disabled_while_pending", () => {
  const { action, send, tile } = setup([{ Discard: 4 }, "Tsumo"], true);
  expect(tile(4)?.disabled).toBe(true);
  expect(action("Tsumo").disabled).toBe(true);
  action("Tsumo").click();
  expect(send).not.toHaveBeenCalled();
});

test("falls_back_to_dom_board_without_webgl", () => {
  const { screen } = setup();
  expect(screen.querySelector(".board")).not.toBeNull();
  expect(screen.querySelector("canvas")).toBeNull();
});

test("quick_toggle_auto_discards_the_drawn_tile_once", async () => {
  vi.useFakeTimers();
  try {
    const { screen, send } = setup([{ Discard: 12 }, { Discard: 0 }]);
    screen.querySelector<HTMLButtonElement>('[data-setting="autoDiscard"]')!.click();
    expect(screen.querySelector('[data-setting="autoDiscard"]')!.getAttribute("aria-pressed")).toBe("true");
    document.body.append(screen);
    await vi.advanceTimersByTimeAsync(400);
    expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Discard: 12 } });
  } finally {
    vi.useRealTimers();
    localStorage.clear();
  }
});
