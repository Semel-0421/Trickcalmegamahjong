import type { PlayerView } from "../protocol/PlayerView";
import { afterEach, expect, test, vi } from "vitest";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { BoardRoom } from "../protocol/BoardRoom";
import type { RoomInfo } from "../protocol/RoomInfo";
import { initialState } from "../state";
import { render } from "./render";

const chloe: ApostleInfo = {
  name: "클로에", race: "요정", personality: "mad", eldain: true,
  ability_name: "쁘띠 세바스티안", trigger: "임의", limit: "1", effect: "효과", kind: "확률",
};
const ouros: ApostleInfo = {
  ...chloe, name: "우로스", race: "용족", personality: "resonance", ability_name: "압도",
};
const board: BoardRoom[] = [{ code: "ABC234", host: "방장", length: "Tonpuu", humans: 2 }];
const host = { nickname: "방장", kind: "human", apostle: "클로에", personality: "mad" } as const;
const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
const room: RoomInfo = {
  code: "ABC234", host: 0, length: "Tonpuu", started: false, locked: false, settings: null, public: true,
  seats: [host, { ...host, nickname: "손님", apostle: "우로스", personality: "cool" }, empty, empty],
};

afterEach(() => document.body.replaceChildren());

// jsdom does not implement opening or closing a native dialog.
HTMLDialogElement.prototype.showModal = function () { this.open = true; };
HTMLDialogElement.prototype.close = function () { this.open = false; };

function setup(overrides: Partial<typeof initialState> = {}) {
  const root = document.createElement("div");
  document.body.append(root);
  const send = vi.fn(() => true);
  const practice = vi.fn();
  const state = { ...initialState, nickname: "참가자", catalog: [chloe, ouros], board, ...overrides };
  render(state, root, send, "test", vi.fn(), practice);
  const button = (selector: string) => root.querySelector<HTMLButtonElement>(selector)!;
  return { root, send, practice, button };
}

test("board_renders_rows_and_empty_state", () => {
  expect(setup({ board: [] }).root.textContent).toContain("열린 방이 없습니다");
  const { root } = setup();
  for (const text of ["ABC234", "방장", "동풍전", "2/4"]) expect(root.textContent).toContain(text);
});

test("picker opens as dialog and Esc closes it returning focus", () => {
  const { root, button } = setup();
  const trigger = button("[data-practice]");
  trigger.click();
  const dialog = root.querySelector<HTMLDialogElement>('[role="dialog"][open]')!;
  expect(dialog?.getAttribute("aria-modal")).toBe("true");
  expect(document.activeElement).toBe(dialog.querySelector("input[type=search]"));
  dialog.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
  expect(dialog.open).toBe(false);
  expect(document.activeElement).toBe(trigger);
});

test("public room toggle updates its count and exposes expanded state", () => {
  const { root, button, send, practice } = setup();
  const toggle = button("[aria-controls=public-rooms]");
  expect(toggle?.textContent).toBe("공개 방 1개");
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
  toggle.click();
  render({ ...initialState, board: [...board, { ...board[0]!, code: "XYZ234" }] },
    root, send, "test", vi.fn(), practice);
  expect(toggle.textContent).toBe("공개 방 2개");
  expect(toggle.getAttribute("aria-expanded")).toBe("true");
  toggle.click();
  expect(toggle.getAttribute("aria-expanded")).toBe("false");
});

test("quick play displays and sends the length selected in the create card", () => {
  const { root, button, practice } = setup();
  const length = () => root.querySelector(".home-practice-length")?.textContent;
  expect(length()).toBe("반장전");
  root.querySelector<HTMLInputElement>("[value=Tonpuu]")!.click();
  expect(length()).toBe("동풍전");
  button("[data-practice]").click();
  button('[data-apostle="클로에"]').click();
  button("[data-select-apostle]").click();
  expect(practice).toHaveBeenCalledWith(expect.objectContaining({ length: "Tonpuu" }));
});

test("join_from_board_sends_join_room", () => {
  const { send, button } = setup();
  button("[data-board-code]").click();
  expect(send).toHaveBeenCalledWith({ type: "join_room", nickname: "참가자", code: "ABC234" });
});

test("public_checkbox_sent", () => {
  const { root, send, button } = setup();
  const checkbox = root.querySelector<HTMLInputElement>('input[role="switch"][name=public]')!;
  expect(checkbox?.labels?.[0]?.textContent?.trim()).toBe("공개 방");
  expect(checkbox.checked).toBe(true);
  checkbox.labels![0]!.click();
  button("[data-create]").click();
  expect(send).toHaveBeenCalledWith(expect.objectContaining({ type: "create_room", public: false }));
});

test("picker_filters_by_race_and_search", () => {
  const { root, button } = setup({ screen: "room", room, seat: 0 });
  button('[data-race="요정"]').click();
  expect(root.querySelector('[data-apostle="우로스"]')).toBeNull();
  const search = root.querySelector<HTMLInputElement>("input[type=search]")!;
  search.value = "없는사도";
  search.dispatchEvent(new Event("input"));
  expect(root.querySelectorAll("[data-apostle]")).toHaveLength(0);
});

test("picker hides unfinished apostles and sorts the playable roster by name", () => {
  const unfinished = { ...chloe, name: "가비아" };
  const { root } = setup({ screen: "room", room, seat: 0, catalog: [chloe, unfinished, ouros] });
  const list = () => Array.from(root.querySelectorAll<HTMLElement>("[data-apostle]"), card => card.dataset.apostle);
  expect(list()).toEqual(["우로스", "클로에"]);
  const search = root.querySelector<HTMLInputElement>("input[type=search]")!;
  search.value = unfinished.name;
  search.dispatchEvent(new Event("input"));
  expect(list()).toEqual([]);
});

test("picker_confirm_stays_visible", () => {
  const { root, button } = setup({ screen: "room", room, seat: 0 });
  const sheet = root.querySelector(".apostle-sheet")!;
  expect(sheet.querySelector<HTMLButtonElement>("[data-select-apostle]")!.disabled).toBe(true);
  expect(root.querySelector(".apostle-count")?.textContent).toBe("2명");
  expect(root.querySelector('[data-apostle="클로에"] .apostle-ability')?.textContent).toBe("쁘띠 세바스티안");
  button('[data-apostle="클로에"]').click();
  const confirm = root.querySelector<HTMLButtonElement>(".apostle-sheet [data-select-apostle]")!;
  expect(confirm.textContent).toBe("클로에 선택");
  expect(confirm.disabled).toBe(false);
  expect(root.textContent).toContain("게임당 제한");
  expect(root.textContent).toContain("1회");
});

test("choose_sends_choose_apostle", () => {
  const { send, button } = setup({ screen: "room", room, seat: 0 });
  button('[data-apostle="클로에"]').click();
  button("[data-select-apostle]").click();
  expect(send).toHaveBeenCalledWith({ type: "choose_apostle", apostle: "클로에", personality: null });
});

test("resonance_requires_personality_choice", () => {
  const { root, send, button } = setup({ screen: "room", room, seat: 0 });
  button('[data-apostle="우로스"]').click();
  expect(button("[data-select-apostle]").disabled).toBe(true);
  const personality = root.querySelector<HTMLSelectElement>("[name=personality]")!;
  personality.value = "cool";
  personality.dispatchEvent(new Event("change"));
  button("[data-select-apostle]").click();
  expect(send).toHaveBeenCalledWith({ type: "choose_apostle", apostle: "우로스", personality: "cool" });
});

test("locked_disables_picker", () => {
  const { root } = setup({ screen: "room", room: { ...room, locked: true }, seat: 0 });
  expect(root.textContent).toContain("탁이 찼습니다. 사도를 바꿀 수 없습니다.");
  expect(root.querySelector("[data-apostle]")).toBeNull();
});

test("start_disabled_with_reason", () => {
  const { root, button } = setup({ screen: "room", room: {
    ...room, seats: [host, { ...host, apostle: null, personality: null }, empty, empty],
  }, seat: 0 });
  expect(button("[data-start]").disabled).toBe(true);
  expect(root.textContent).toContain("모든 참가자가 사도를 골라야 합니다.");
});

test("ability_cards_for_all_seats", () => {
  const { root } = setup({ screen: "room", room, seat: 0 });
  expect(root.querySelectorAll(".room-seats .ability-card")).toHaveLength(2);
  expect(root.textContent).toContain("쁘띠 세바스티안");
  expect(root.textContent).toContain("압도");
});

test("practice starts after joining and both pickers update the next lobby avatar", async () => {
  class Socket {
    static OPEN = 1;
    static current: Socket;
    readyState = 1;
    onopen?: () => void;
    onmessage?: (event: { data: string }) => void;
    send = vi.fn();
    close() {}
    constructor() { Socket.current = this; }
  }
  const root = document.createElement("div");
  root.id = "app";
  document.body.append(root);
  vi.useFakeTimers();
  vi.stubGlobal("WebSocket", Socket);
  vi.stubGlobal("confirm", () => true);
  vi.doMock("../wasm/engine_wasm.js", () => ({ default: async () => {}, engine_version: () => "test" }));
  try {
    localStorage.setItem("trickcal.notice.v1", "1");
    await import("../main");
    const socket = Socket.current;
    socket.onopen?.();
    expect(socket.send).toHaveBeenCalledWith(JSON.stringify({ type: "subscribe" }));
    socket.onmessage?.({ data: JSON.stringify({ type: "catalog", apostles: [chloe] }) });
    await vi.advanceTimersByTimeAsync(0);
    const nickname = root.querySelector<HTMLInputElement>("[name=nickname]")!;
    nickname.value = "참가자";
    nickname.dispatchEvent(new Event("input"));
    const click = (selector: string) => root.querySelector<HTMLButtonElement>(selector)!.click();
    const avatar = () => root.querySelector(".home-avatar img")?.getAttribute("src");
    expect(avatar()).toBeUndefined();
    click("[data-practice]");
    expect(socket.send).toHaveBeenCalledTimes(1);
    click('[data-apostle="클로에"]');
    click("[data-select-apostle]");
    expect(socket.send).toHaveBeenLastCalledWith(JSON.stringify({
      type: "create_room", nickname: "참가자", length: "Hanchan", public: false,
      apostle: { apostle: "클로에", personality: null },
      settings: { base_s: 30, bonus_s: 10, local_yakuman: true },
    }));
    expect(socket.send).not.toHaveBeenCalledWith(JSON.stringify({ type: "start_game" }));
    socket.onmessage?.({ data: JSON.stringify({ type: "joined", seat: 0, token: "token", code: room.code, room }) });
    await vi.advanceTimersByTimeAsync(0);
    expect(socket.send).toHaveBeenLastCalledWith(JSON.stringify({ type: "start_game" }));
    click("[data-leave]");
    const practiceAvatar = avatar();

    const regular = Socket.current;
    regular.onopen?.();
    regular.onmessage?.({ data: JSON.stringify({ type: "catalog", apostles: [chloe, ouros] }) });
    await vi.advanceTimersByTimeAsync(0);
    click("[data-create]");
    regular.onmessage?.({ data: JSON.stringify({ type: "joined", seat: 0, token: "token", code: room.code, room }) });
    await vi.advanceTimersByTimeAsync(0);
    click('[data-apostle="우로스"]');
    const personality = root.querySelector<HTMLSelectElement>("[name=personality]")!;
    personality.value = "cool";
    personality.dispatchEvent(new Event("change"));
    click("[data-select-apostle]");
    expect(regular.send).toHaveBeenLastCalledWith(JSON.stringify({
      type: "choose_apostle", apostle: "우로스", personality: "cool",
    }));
    click("[data-leave]");
    expect([practiceAvatar, avatar()]).toEqual([
      "/apostles/portraits/chloe.webp", "/apostles/portraits/uros.webp",
    ]);
  } finally {
    sessionStorage.clear();
    localStorage.removeItem("trickcal.notice.v1");
    vi.clearAllTimers();
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.doUnmock("../wasm/engine_wasm.js");
  }
});

test("table_shows_apostle", () => {
  const view: PlayerView = {
    seat: 0, my_hand: [], my_draw: null, others_hand_sizes: [0, 0, 0, 0],
    melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
    scores: [25000000, 25000000, 25000000, 25000000], dora_indicators: [],
    round: [27, 1], deposits: 0, honba: 0, wall_remaining: 70, legal_actions: [],
    sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
  };
  const { root } = setup({ screen: "table", room, view, seat: 0 });
  expect(root.textContent).toContain("클로에");
  expect(root.textContent).toContain("우로스");
  const icons = root.querySelectorAll<HTMLImageElement>(".table-scores .apostle-portrait img");
  expect(Array.from(icons, icon => icon.getAttribute("src"))).toEqual([
    "/apostles/portraits/chloe.webp", "/apostles/portraits/uros.webp",
  ]);
  expect(icons[0].closest("li")?.textContent).toContain(host.nickname);
});

test("joining a room pre-applies the home apostle", async () => {
  class Socket {
    static OPEN = 1;
    static current: Socket;
    readyState = 1;
    onopen?: () => void;
    onmessage?: (event: { data: string }) => void;
    send = vi.fn();
    close() {}
    constructor() { Socket.current = this; }
  }
  vi.resetModules();
  const root = document.createElement("div");
  root.id = "app";
  document.body.replaceChildren(root);
  vi.useFakeTimers();
  vi.stubGlobal("WebSocket", Socket);
  vi.doMock("../wasm/engine_wasm.js", () => ({ default: async () => {}, engine_version: () => "test" }));
  try {
    localStorage.setItem("trickcal.notice.v1", "1");
    localStorage.setItem("trickcal.nickname", "참가자");
    localStorage.setItem("trickcal.apostle", JSON.stringify({ apostle: "클로에", personality: null }));
    await import("../main");
    const socket = Socket.current;
    socket.onopen?.();
    socket.onmessage?.({ data: JSON.stringify({ type: "catalog", apostles: [chloe] }) });
    await vi.advanceTimersByTimeAsync(0);
    const code = root.querySelector<HTMLInputElement>("[name=code]")!;
    code.value = "ABC234";
    code.dispatchEvent(new Event("input"));
    root.querySelector<HTMLButtonElement>("[data-join]")!.click();
    expect(socket.send).toHaveBeenLastCalledWith(JSON.stringify({ type: "join_room", nickname: "참가자", code: "ABC234" }));
    const empty = { nickname: null, kind: "empty", apostle: null, personality: null };
    const joinedRoom = {
      code: "ABC234", length: "Hanchan", host: 0, started: false, public: true, locked: false, settings: null,
      seats: [{ nickname: "방장", kind: "human", apostle: null, personality: null },
        { nickname: "참가자", kind: "human", apostle: null, personality: null }, empty, empty],
    };
    socket.onmessage?.({ data: JSON.stringify({ type: "joined", seat: 1, token: "t", code: "ABC234", room: joinedRoom }) });
    await vi.advanceTimersByTimeAsync(0);
    expect(socket.send).toHaveBeenLastCalledWith(JSON.stringify({ type: "choose_apostle", apostle: "클로에", personality: null }));
  } finally {
    sessionStorage.clear();
    localStorage.clear();
    vi.clearAllTimers();
    vi.useRealTimers();
    vi.unstubAllGlobals();
    vi.doUnmock("../wasm/engine_wasm.js");
  }
});
