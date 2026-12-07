import { expect, test, vi } from "vitest";
import type { Action } from "../protocol/Action";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import { initialState, reduce } from "../state";
import { dealtEvent } from "../scene/fixtures";
import { closeOptions } from "./options";
import { closeCodex } from "./codex/codexDialog";
import { ownActions } from "./actions";
import { feedStage, loadLowSpec, resetStage, saveLowSpec, tableScreen } from "./table";

function setup(actions: Action[] = [], pending = false) {
  const view: PlayerView = {
    seat: 2, dealer: 0, my_hand: [8, 4, 0], my_draw: 12, others_hand_sizes: [13, 13, 4, 13],
    melds: [[], [], [], []], riichi: [false, true, false, false],
    rivers: [[], [
      { tile: 44, tsumogiri: true, riichi_declare: false, called_by: null },
      { tile: 48, tsumogiri: false, riichi_declare: true, called_by: null },
      { tile: 52, tsumogiri: false, riichi_declare: false, called_by: 2 },
    ], [], []],
    scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    dora_indicators: [31], round: [27, 1], deposits: 0, honba: 0,
    wall_remaining: 52, wall_break: { seat: 0, stacks: 7 }, legal_actions: actions,
    sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
  };
  const send = vi.fn(() => true);
  const screen = tableScreen(view, { ...initialState, pending }, send);
  const action = (name: string) => screen.querySelector<HTMLButtonElement>(`[data-action="${name}"]`)!;
  const tile = (id: number) => screen.querySelector<HTMLButtonElement>(`button[data-tile="${id}"]`);
  return { screen, send, action, tile, view };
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
  expect(called?.getAttribute("title")).toContain("하가");
});

test("discard_click_sends_once", () => {
  const { send, tile } = setup([{ Discard: 12 }, { Discard: 0 }]);
  tile(12)!.click();
  expect(send).not.toHaveBeenCalled();
  expect(tile(12)!.classList.contains("is-chosen")).toBe(true);
  tile(12)!.click();
  tile(0)?.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Discard: 12 } });
});

test("selected discard shows resulting waits and furiten warning", () => {
  const { view } = setup([{ Discard: 12 }]);
  const actions = ownActions(view, false, () => true, [], undefined, undefined, undefined,
    undefined, undefined, () => ({ waits: [5, 12], furiten: true }));
  actions.querySelector<HTMLButtonElement>('[data-tile="12"]')!.click();
  expect(actions.querySelector(".discard-preview")?.textContent).toContain("6만");
  expect(actions.querySelector(".discard-preview")?.textContent).toContain("4통");
  expect(actions.querySelector(".discard-preview")?.textContent).toContain("후리텐");
});

test("switching the selected discard updates shanten without submitting", () => {
  const { view, send } = setup([{ Discard: 12 }, { Discard: 8 }]);
  const actions = ownActions(view, false, send, [], undefined, undefined, undefined,
    undefined, undefined, tile => ({ waits: [], furiten: false, shanten: tile === 12 ? 2 : 3 }));
  actions.querySelector<HTMLButtonElement>('[data-tile="12"]')!.click();
  expect(actions.querySelector(".discard-preview")?.textContent).toBe("버리면 2샹텐");
  actions.querySelector<HTMLButtonElement>('[data-tile="8"]')!.click();
  expect(actions.querySelector(".discard-preview")?.textContent).toBe("버리면 3샹텐");
  expect(send).not.toHaveBeenCalled();
});

test("upward swipe confirms only a selected tile", () => {
  const { send, tile } = setup([{ Discard: 12 }, { Discard: 0 }]);
  const swipe = (button: HTMLElement, start: number, end: number) => {
    const down = new Event("touchstart", { bubbles: true });
    Object.defineProperty(down, "touches", { value: [{ identifier: 1, clientY: start }] });
    const up = new Event("touchend", { bubbles: true, cancelable: true });
    Object.defineProperty(up, "changedTouches", { value: [{ identifier: 1, clientY: end }] });
    button.dispatchEvent(down);
    button.dispatchEvent(up);
  };
  swipe(tile(12)!, 100, 50);
  expect(send).not.toHaveBeenCalled();
  tile(12)!.click();
  swipe(tile(12)!, 100, 85);
  expect(send).not.toHaveBeenCalled();
  swipe(tile(12)!, 100, 50);
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Discard: 12 } });
});

test("off-turn inspection counts only matching tiles still face-up in the rivers", () => {
  const { view, send } = setup(["Ron", "Pass"]);
  const discard = { tsumogiri: false, riichi_declare: false, called_by: null };
  view.rivers = [
    [{ ...discard, tile: 1 }], [{ ...discard, tile: 2, face_down: true }],
    [{ ...discard, tile: 3, called_by: 1 }], [{ ...discard, tile: 9 }],
  ];
  const preview = vi.fn();
  const controls = ownActions(view, false, send, [], preview);
  controls.querySelector<HTMLButtonElement>('[data-inspect][data-tile="0"]')!.click();
  expect(controls.querySelector("output")?.textContent).toBe("1만 · 강 1장");
  expect(preview).toHaveBeenLastCalledWith(null, [1]);
  expect(controls.querySelector('[data-tile="0"]')?.getAttribute("aria-pressed")).toBe("true");
  controls.querySelector<HTMLButtonElement>('[data-inspect][data-tile="4"]')!.click();
  expect(controls.querySelector("output")?.textContent).toBe("2만 · 강 0장");
  expect(controls.querySelector('[data-tile="0"]')?.getAttribute("aria-pressed")).toBe("false");
  expect(send).not.toHaveBeenCalled();
  expect(controls.querySelector('[data-action="Ron"]')).not.toBeNull();
});

test("illegal_tile_not_clickable", () => {
  const { screen, tile } = setup([{ Discard: 4 }]);
  expect(tile(4)?.disabled).toBe(false);
  expect(tile(0)?.disabled ?? true).toBe(true);
  expect(screen.querySelector(".own-hand")?.getAttribute("role")).toBe("list");
  const quiet = screen.querySelector<HTMLElement>('.hand-tile[data-tile="0"]')!;
  expect(quiet.getAttribute("aria-disabled")).toBe("true");
  expect(quiet.getAttribute("aria-label")).toContain("1만");
  expect(tile(4)?.getAttribute("aria-label")).toContain("2만");
});

test("riichi_mode_only_legal_tiles", () => {
  const { action, send, tile } = setup([{ Riichi: 4 }, { Discard: 0 }]);
  action("Riichi").click();
  expect(tile(0)?.disabled ?? true).toBe(true);
  expect(tile(4)?.disabled).toBe(false);
  tile(4)?.click();
  expect(send).not.toHaveBeenCalled();
  tile(4)?.click();
  // The riichi confirm panel shows first (default on).
  expect(send).not.toHaveBeenCalled();
  expect(tile(4)!.closest(".table-screen")!.querySelector(".riichi-confirm")).not.toBeNull();
  action("RiichiConfirm").click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Riichi: 4 } });
});

test("response_buttons_from_legal_actions", () => {
  const { action } = setup(["Ron", { Pon: [0, 4] }, { Chi: [4, 8] }, "Daiminkan", "Pass"]);
  for (const [key, label] of [["Ron", "론"], ["Pon", "퐁"], ["Chi", "치"], ["Kan", "깡"], ["Pass", "취소"]]) {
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

test("hud_shows_sp_and_uses", () => {
  const send = vi.fn(() => true);
  const base: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [], sp: [80, 0, 0, 0], uses_left: [2, null, null, null], effects: [],
  };
  const screen = tableScreen(base, { ...initialState, pending: false }, send);
  const bar = screen.querySelector<HTMLProgressElement>(".sp-bar");
  expect(bar?.value).toBe(80);
  expect(bar?.title).toContain("2회");
});

test("ability_choice_is_named_and_survives_rerender", () => {
  const send = vi.fn(() => true);
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []],
    rivers: [[{ tile: 80, tsumogiri: false, riichi_declare: false, called_by: null }], [], [], []],
    riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [{ UseAbility: { target: null, choice: 0 } }],
    sp: [100, 0, 0, 0], uses_left: [2, null, null, null], effects: [],
  };
  const seat = { nickname: "P", kind: "human", apostle: "레테", personality: "cool" } as const;
  const state = {
    ...initialState,
    room: {
      code: "TEST", length: "Hanchan" as const, host: 0, started: true, public: false, locked: false, settings: null,
      seats: [seat, seat, seat, seat],
    },
    catalog: [{
      name: "레테", race: "유령", personality: "cool" as const, eldain: false, starter: true,
      ability_name: "기습 플래시 팡", trigger: "임의", limit: "2", effect: "내 강의 패 1장을 기록에서 지움", kind: "후리텐",
    }],
  } satisfies typeof initialState;
  const screen = tableScreen(view, state, send);
  const open = screen.querySelector<HTMLButtonElement>('[data-action="UseAbility"]')!;
  expect(open.textContent).toBe("기습 플래시 팡");
  open.click();
  expect(screen.querySelector("[data-choice]")!.textContent).toBe("3삭 지우기");
  const again = tableScreen(view, state, send);
  expect(again.querySelector("[data-choice]")!.textContent).toBe("3삭 지우기");
  again.querySelector<HTMLButtonElement>('[data-action="Cancel"]')!.click();
  expect(again.querySelector("[data-choice]")).toBeNull();
});

test("ability_button_explains_why_it_is_disabled", () => {
  const send = vi.fn(() => true);
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [], sp: [40, 0, 0, 0], uses_left: [2, null, null, null], effects: [],
  };
  const seat = { nickname: "P", kind: "human", apostle: "레테", personality: "cool" } as const;
  const state = {
    ...initialState,
    room: {
      code: "TEST", length: "Hanchan" as const, host: 0, started: true, public: false, locked: false, settings: null,
      seats: [seat, seat, seat, seat],
    },
    catalog: [{
      name: "레테", race: "유령", personality: "cool" as const, eldain: false, starter: true,
      ability_name: "기습 플래시 팡", trigger: "임의", limit: "2", effect: "지움", kind: "후리텐",
    }],
  } satisfies typeof initialState;
  const button = tableScreen(view, state, send).querySelector<HTMLButtonElement>('[data-action="UseAbility"]')!;
  expect(button.disabled).toBe(true);
  expect(button.title).toBe("SP가 부족합니다");
});

test("ability_button_lives_outside_the_action_bar", () => {
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [], sp: [40, 0, 0, 0], uses_left: [2, null, null, null], effects: [],
  };
  const seat = { nickname: "P", kind: "human", apostle: "레테", personality: "cool" } as const;
  const state = {
    ...initialState,
    room: {
      code: "TEST", length: "Hanchan" as const, host: 0, started: true, public: false, locked: false, settings: null,
      seats: [seat, seat, seat, seat],
    },
    catalog: [{
      name: "레테", race: "유령", personality: "cool" as const, eldain: false, starter: true,
      ability_name: "기습 플래시 팡", trigger: "임의", limit: "2", effect: "지움", kind: "후리텐",
    }],
  } satisfies typeof initialState;
  const screen = tableScreen(view, state, vi.fn(() => true));
  const button = screen.querySelector<HTMLButtonElement>('[data-action="UseAbility"]')!;
  expect(button.closest(".action-bar")).toBeNull();
  expect(button.closest(".ability-slot")).not.toBeNull();
  expect(screen.querySelector(".action-bar [data-action=\"UseAbility\"]")).toBeNull();
});

test("one_tap_discard_sends_on_the_first_click", () => {
  const { screen, send, tile } = setup([{ Discard: 12 }, { Discard: 0 }]);
  screen.querySelector<HTMLButtonElement>('[data-setting="oneTapDiscard"]')!.click();
  tile(12)!.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: { Discard: 12 } });
  localStorage.clear();
});

test("quick_bar_has_no_sound_toggle_and_has_a_gear", () => {
  const { screen } = setup();
  expect(screen.querySelector('[data-setting="soundOff"]')).toBeNull();
  const gear = screen.querySelector<HTMLButtonElement>("[data-open-options]")!;
  expect(gear.getAttribute("aria-label")).toBe("설정");
});

test("ability_button_with_target_picker", () => {
  const send = vi.fn(() => true);
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    dora_indicators: [27], scores: [30_000_000, 25_000_000, 20_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [
      { UseAbility: { target: 1, choice: null } },
      { UseAbility: { target: 2, choice: null } },
    ],
    sp: [100, 0, 0, 0], uses_left: [1, null, null, null], effects: [],
  };
  const screen = tableScreen(view, { ...initialState, pending: false }, send);
  screen.querySelector<HTMLButtonElement>('[data-action="UseAbility"]')!.click();
  const choices = screen.querySelectorAll<HTMLButtonElement>("[data-choice]");
  expect(choices.length).toBe(2);
  choices[0].click();
  expect(send).toHaveBeenCalledExactlyOnceWith({
    type: "act",
    action: { UseAbility: { target: 1, choice: null } },
  });
});

test("ability event shows one cut-in and highlights only the actor for at most three seconds", async () => {
  const send = vi.fn(() => true);
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [], sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
  };
  vi.useFakeTimers();
  const mount = document.createElement("div");
  document.body.append(mount);
  try {
    const events = [{ AbilityUsed: { seat: 1 as const, apostle: "요미", ability: "보름달", target: null } }];
    const active = reduce(initialState, {
      type: "update", view,
      timer: { acting: [], turn_ms_left: [0, 0, 0, 0], reserve_ms_left: [0, 0, 0, 0] },
      events,
    });
    mount.replaceChildren(tableScreen(view, initialState, send));
    feedStage({ view, events: [] }, initialState);
    feedStage({ view, events }, active);
    const cutin = document.querySelector(".table-cutin");
    expect(cutin?.textContent).toContain("보름달");
    mount.replaceChildren(tableScreen(view, active, send));
    expect(document.querySelectorAll(".table-cutin, .ability-cutin")).toHaveLength(1);
    expect(cutin?.isConnected).toBe(true);
    expect(mount.querySelector('li[data-seat="1"].profile-ability-active .profile-ability-tag')?.textContent).toBe("능력 발동");
    expect(mount.querySelector('li[data-seat="0"].profile-ability-active')).toBeNull();
    await vi.advanceTimersByTimeAsync(1_400);
    expect(cutin?.isConnected).toBe(false);
    await vi.advanceTimersByTimeAsync(1_599);
    mount.replaceChildren(tableScreen(view, active, send));
    expect(mount.querySelector(".profile-ability-tag")).not.toBeNull();
    vi.advanceTimersByTime(1);
    expect(mount.querySelector(".profile-ability-tag, .profile-ability-active")).toBeNull();
    mount.replaceChildren(tableScreen(view, active, send));
    expect(document.querySelector(".table-cutin, .ability-cutin, .profile-ability-tag")).toBeNull();
  } finally {
    mount.remove();
    resetStage();
    vi.useRealTimers();
  }
});

test("hidden_river_tile_rendered_as_back", () => {
  const send = vi.fn(() => true);
  const view: PlayerView = {
    seat: 0, dealer: 0, my_hand: [0], my_draw: null, others_hand_sizes: [13, 13, 13, 13],
    melds: [[], [], [], []],
    rivers: [[{ tile: 255, tsumogiri: true, riichi_declare: false, called_by: null, face_down: true }], [], [], []],
    riichi: [false, false, false, false],
    dora_indicators: [27], scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
    deposits: 0, honba: 0, round: [27, 1], wall_remaining: 50, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [], sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
  };
  const screen = tableScreen(view, { ...initialState, pending: false }, send);
  expect(screen.querySelector(".river-face-down .tile-back")).not.toBeNull();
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

test("low_spec_toggle_in_the_options_window_is_saved", () => {
  localStorage.removeItem("trickcal.lowSpec");
  const gear = setup().screen.querySelector<HTMLButtonElement>("[data-open-options]")!;
  gear.click();
  const row = () => [...document.querySelectorAll<HTMLButtonElement>("dialog.options-dialog .opt-switch")]
    .find(button => button.textContent!.startsWith("저사양 모드"))!;
  expect(row().getAttribute("aria-checked")).toBe("false");
  row().click();
  expect(row().getAttribute("aria-checked")).toBe("true");
  expect(localStorage.getItem("trickcal.lowSpec")).toBe("1");
  closeOptions();
  expect(loadLowSpec()).toBe(true);
  localStorage.removeItem("trickcal.lowSpec");
});

test("low_spec_storage_failures_are_ignored", () => {
  expect(loadLowSpec({ getItem() { throw new Error("blocked"); } })).toBeNull();
  expect(() => saveLowSpec(true, { setItem() { throw new Error("blocked"); } })).not.toThrow();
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

test("gameplay toggles live in a collapsible sidebar", () => {
  sessionStorage.removeItem("trickcal.sidebar.open");
  const { screen } = setup();
  const toggle = screen.querySelector<HTMLButtonElement>('[data-sidebar-toggle]')!;
  const controls = screen.querySelector<HTMLElement>('[aria-label="대국 자동 설정"]')!;
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  expect(controls.hidden).toBe(true);
  expect([...controls.querySelectorAll("button")].map(button => button.textContent))
    .toEqual(["자동 패 정리", "자동 화료", "후로 없음", "쯔모 버림", "한 번 눌러 버리기"]);
  expect(controls.closest("details")).toBeNull();
  toggle.click();
  expect(toggle.getAttribute("aria-expanded")).toBe("true");
  expect(controls.hidden).toBe(false);
  const updated = setup().screen;
  expect(updated.querySelector('[data-sidebar-toggle]')?.getAttribute("aria-expanded")).toBe("true");
  expect(updated.querySelector<HTMLElement>('[aria-label="대국 자동 설정"]')?.hidden).toBe(false);
  toggle.click();
  expect(controls.hidden).toBe(true);
  sessionStorage.removeItem("trickcal.sidebar.open");
});

test("auto sort keeps the hand ordered by default and can retain tiles in place", () => {
  localStorage.clear();
  resetStage();
  try {
    const { screen, send, view } = setup();
    const ids = (table: HTMLElement) =>
      [...table.querySelectorAll<HTMLElement>(".own-hand .hand-tile")].map(tile => Number(tile.dataset.tile));
    expect(ids(screen)).toEqual([0, 4, 8, 12]);
    const setting = (table: HTMLElement) => table.querySelector<HTMLButtonElement>('[data-setting="autoSort"]')!;
    expect(setting(screen).getAttribute("aria-pressed")).toBe("true");
    setting(screen).click();

    const next = tableScreen({ ...view, my_hand: [2, 4, 8], my_draw: 16 }, initialState, send);
    expect(ids(next)).toEqual([4, 8, 2, 16]);
    expect(setting(next).getAttribute("aria-pressed")).toBe("false");
    setting(next).click();
    expect(ids(next)).toEqual([2, 4, 8, 16]);
    expect(send).not.toHaveBeenCalled();
  } finally {
    localStorage.clear();
    resetStage();
  }
});

test("turning off tsumogiri cancels the queued discard", async () => {
  vi.useFakeTimers();
  try {
    const { screen, send } = setup([{ Discard: 12 }]);
    document.body.append(screen);
    const toggle = screen.querySelector<HTMLButtonElement>('[data-setting="autoDiscard"]')!;
    toggle.click();
    await vi.advanceTimersByTimeAsync(100);
    toggle.click();
    await vi.advanceTimersByTimeAsync(400);
    expect(send).not.toHaveBeenCalled();
    screen.remove();
  } finally {
    vi.useRealTimers();
    localStorage.clear();
  }
});

test("hand, hint and buttons stay hidden while the dice and deal play, and come back after", async () => {
  const { view } = setup(["Tsumo"]);
  vi.useFakeTimers();
  document.querySelectorAll(".table-screen").forEach(node => node.remove()); // leftovers of other tests
  const mount = document.createElement("div");
  document.body.append(mount);
  try {
    resetStage();
    const events = [
      { DiceRolled: { rolls: [[1, 2], [4, 4]] as [[number, number], [number, number]], roller: 2 as const, dealer: 1 as const, break_at: 0 as const } },
      dealtEvent,
    ] as unknown as Event[];
    feedStage({ view, events }, initialState);
    const render = () => { mount.replaceChildren(tableScreen(view, initialState, vi.fn(() => true))); return mount.querySelector(".table-screen")!; };
    expect(render().classList.contains("dealing")).toBe(true);
    expect(render().classList.contains("dealing")).toBe(true); // a re-render during the roll keeps it hidden
    await vi.advanceTimersByTimeAsync(10_000);
    expect(mount.querySelector(".table-screen.dealing")).toBeNull(); // cleared on the mounted screen without a re-render
    expect(render().classList.contains("dealing")).toBe(false);
    resetStage();
    feedStage({ view, events: [] }, initialState, { reconnect: true });
    expect(render().classList.contains("dealing")).toBe(false);
  } finally {
    resetStage();
    mount.remove();
    vi.useRealTimers();
  }
});

test("table_shows_correct_dealer_and_winds_when_dealer_is_not_seat_zero", () => {
  const { view } = setup();
  const state = {
    ...initialState,
    room: {
      code: "TEST", length: "Tonpuu" as const, host: 0, started: true, public: false, locked: false, settings: null,
      seats: [
        { nickname: "P0", kind: "human", apostle: "죠안", personality: "pure" },
        { nickname: "P1", kind: "bot", apostle: "버터", personality: "pure" },
        { nickname: "P2", kind: "bot", apostle: "코미", personality: "pure" },
        { nickname: "P3", kind: "bot", apostle: "에르핀", personality: "pure" },
      ],
    },
  } satisfies typeof initialState;
  // Seat 2 is dealer (East).
  const customView: PlayerView = {
    ...view,
    dealer: 2,
    round: [27, 1], // East 1
  };
  const screen = tableScreen(customView, state, vi.fn(() => true));
  const scoreRows = screen.querySelectorAll<HTMLLIElement>(".table-scores li");
  expect(scoreRows[2].textContent).toContain("동");
  expect(scoreRows[3].textContent).toContain("남");
  expect(scoreRows[0].textContent).toContain("서");
  expect(scoreRows[1].textContent).toContain("북");
});

test("도감 button in the menu opens the apostle tab", () => {
  const { view } = setup();
  const seat = { nickname: "P", kind: "human", apostle: "레테", personality: "cool" } as const;
  const state = {
    ...initialState,
    room: {
      code: "TEST", length: "Hanchan" as const, host: 0, started: true, public: false, locked: false, settings: null,
      seats: [seat, seat, seat, seat],
    },
    catalog: [{
      name: "레테", race: "유령", personality: "cool" as const, eldain: false, starter: true,
      ability_name: "기습 플래시 팡", trigger: "임의", limit: "2", effect: "내 강의 패 1장을 기록에서 지움", kind: "후리텐",
    }],
  } satisfies typeof initialState;

  const screen = tableScreen(view, state, vi.fn(() => true));
  expect(screen.querySelector(".table-abilities")).toBeNull();
  expect(screen.textContent).not.toContain("참가 사도와 능력");
  const button = screen.querySelector<HTMLButtonElement>(".stage-menu [data-open-codex]");
  expect(button?.textContent).toBe("도감");
  button!.click();
  expect(document.querySelector(".codex-tab[aria-selected='true']")?.textContent).toBe("사도 도감");
  expect(document.querySelector(".codex-body")?.textContent).toContain("기습 플래시 팡");
  closeCodex();
});
