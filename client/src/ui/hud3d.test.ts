import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { RoomInfo } from "../protocol/RoomInfo";
import { expect, test, vi } from "vitest";
import type { PlayerView } from "../protocol/PlayerView";
import { dealtView } from "../scene/fixtures";
import { initialState } from "../state";
import { closeSeatPopover, hintText, hud3d, POPOVER_MS } from "./hud3d";
import { ownActions } from "./actions";

const clock = () => document.createElement("div");

const seat = { nickname: "Pname", kind: "human", apostle: "레테", personality: "cool" } as const;
const roomState = {
  ...initialState,
  room: {
    code: "TEST", length: "Hanchan" as const, host: 0, started: true, public: false, locked: false, settings: null,
    seats: [seat, seat, seat, seat],
  },
  catalog: [{
    name: "레테", race: "유령", personality: "cool" as const, eldain: false,
    ability_name: "기습 플래시 팡", trigger: "임의", limit: "2", effect: "강의 패를 지움", kind: "후리텐",
  }],
} satisfies typeof initialState;

test("seat_cards_are_portraits_in_corners_without_text", () => {
  const view: PlayerView = dealtView({ scores: [24_000_000, 27_500_000, 25_000_000, 23_500_000], riichi: [false, true, false, false] });
  const cards = hud3d(view, roomState, clock).filter(n => n.classList.contains("seat-card"));
  expect(cards.map(c => c.dataset.slot)).toEqual(["bottom", "right", "top", "left"]);
  expect(cards[1].classList.contains("riichi")).toBe(true);
  expect(cards[0].classList.contains("me")).toBe(true);
  expect(cards[0].classList.contains("dealer")).toBe(true);
  for (const card of cards) {
    expect(card.querySelectorAll(".apostle-portrait")).toHaveLength(1);
    // no name, score, rank, wind, SP bar, ability name or uses-left text on the card
    const text = card.textContent ?? "";
    expect(text).not.toMatch(/Pname|레테|기습|위|24,|27,|25,|23,|SP|회|東|南|西|北|친|리치/);
    expect(card.querySelector("progress, .seat-score, .seat-name, .seat-rank, .seat-ability, .seat-uses, .seat-wind")).toBeNull();
  }
  expect(cards.map(c => [...c.classList].find(k => k.startsWith("seat-pos-")))).toEqual(
    ["seat-pos-bottom", "seat-pos-right", "seat-pos-top", "seat-pos-left"]);
});

test("acting_seat_card_gets_the_glow_class", () => {
  const state = { ...roomState, timer: { acting: [1], turn_ms_left: [0, 5000, 0, 0], reserve_ms_left: [0, 0, 0, 0] } };
  const cards = hud3d(dealtView(), state as unknown as typeof initialState, clock).filter(n => n.classList.contains("seat-card"));
  expect(cards.map(c => c.classList.contains("acting"))).toEqual([false, true, false, false]);
});

test("portrait_tap_shows_name_and_ability_then_closes", () => {
  vi.useFakeTimers();
  try {
    const cards = hud3d(dealtView(), roomState, clock).filter(n => n.classList.contains("seat-card"));
    document.body.append(...cards);
    cards[1].click();
    const pop = document.querySelector(".seat-popover")!;
    expect(pop.textContent).toContain("Pname");
    expect(pop.textContent).toContain("기습 플래시 팡");
    document.body.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    expect(document.querySelector(".seat-popover")).toBeNull();
    cards[2].click();
    expect(document.querySelector(".seat-popover")).not.toBeNull();
    vi.advanceTimersByTime(POPOVER_MS + 10);
    expect(document.querySelector(".seat-popover")).toBeNull();
    cards.forEach(c => c.remove());
  } finally {
    closeSeatPopover();
    vi.useRealTimers();
  }
});

test("my_sp_and_uses_sit_next_to_the_ability_button", () => {
  const view = dealtView({ sp: [40, 100, 0, 70], uses_left: [2, 1, null, 0] });
  const bar = ownActions(view, false, () => true, [], undefined, { name: "기습 플래시 팡", effect: "", trigger: "임의" }).querySelector(".action-bar")!;
  const meter = bar.querySelector(".ability-meter")!;
  expect(meter.textContent).toBe("SP 40 · 2회");
  expect(meter.querySelector<HTMLProgressElement>(".sp-bar")!.value).toBe(40);
  expect(meter.getAttribute("aria-label")).toContain("남은 능력 2회");
  const noUses = ownActions(dealtView({ sp: [10, 0, 0, 0], uses_left: [null, null, null, null] }), false, () => true, [], undefined,
    { name: "x", effect: "", trigger: "임의" }).querySelector(".ability-meter")!;
  expect(noUses.textContent).toBe("SP 10");
  expect(ownActions(view, false, () => true, []).querySelector(".ability-meter")).toBeNull();
});

test("info_panel_shows_dora_riichi_and_honba", () => {
  const view = dealtView({ dora_indicators: [100, 104], deposits: 2_000_000, honba: 3 });
  const nodes = hud3d(view, initialState, clock);
  const panel = nodes.find(n => n.classList.contains("hud-info"))!;
  expect(panel.querySelector(".hud-match-meta")!.textContent).toMatch(/4인/);
  const faces = [...panel.querySelectorAll(".hud-dora .tile-face")];
  expect(faces).toHaveLength(5);
  expect(faces.filter(n => n.classList.contains("tile-back"))).toHaveLength(3);
  expect(faces.filter(n => !n.classList.contains("tile-back"))).toHaveLength(2);
  expect(panel.querySelector(".hud-riichi-count")!.textContent).toBe("리치봉 × 2");
  expect(panel.querySelector(".hud-honba-count")!.textContent).toBe("연장봉 × 3");
  expect(nodes.some(n => n.classList.contains("dora-card"))).toBe(false);
});

test("match_meta_uses_room_length_label", () => {
  const tonpuu = {
    ...roomState,
    room: { ...roomState.room!, length: "Tonpuu" as const },
  };
  const panel = hud3d(dealtView(), tonpuu, clock).find(n => n.classList.contains("hud-info"))!;
  expect(panel.querySelector(".hud-match-meta")!.textContent).toBe("4인 · 동풍전");
  const hanchan = hud3d(dealtView(), roomState, clock).find(n => n.classList.contains("hud-info"))!;
  expect(hanchan.querySelector(".hud-match-meta")!.textContent).toBe("4인 · 반장전");
});

test("hint_follows_legal_actions", () => {
  expect(hintText(dealtView({ legal_actions: [{ Discard: 3 }] }))).toContain("버릴 패");
  expect(hintText(dealtView({ legal_actions: ["Tsumo", { Discard: 3 }] }))).toContain("쯔모");
  expect(hintText(dealtView({ legal_actions: ["Ron", "Pass"] }))).toContain("론");
  expect(hintText(dealtView({ legal_actions: ["Pass", { Pon: [1, 2] }] }))).toContain("울 수");
  expect(hintText(dealtView())).toContain("다른 사람");
});

test("selected apostle icon fills the seat profile", () => {
  const yomi: ApostleInfo = {
    name: "요미", race: "미스틱", personality: "gloomy", eldain: true,
    ability_name: "보름달", trigger: "", limit: "", effect: "", kind: "",
  };
  const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
  const room: RoomInfo = {
    code: "ABC234", host: 0, length: "Tonpuu", started: true, locked: true, settings: null, public: false,
    seats: [{ nickname: "참가자", kind: "human", apostle: yomi.name, personality: "gloomy" }, empty, empty, empty],
  };
  const cards = hud3d(dealtView(), { ...initialState, room, catalog: [yomi] }, clock);
  const icon = cards[0].querySelector(".apostle-portrait img");
  expect(icon?.getAttribute("src")).toBe("/apostles/portraits/yomi.webp");
  expect(cards[1].querySelector(".apostle-portrait")).toBeNull();
});

test("riichi_count_is_sticks_not_points", () => {
  const view = dealtView({ deposits: 2_000_000 });
  const panel = hud3d(view, initialState, clock).find(n => n.classList.contains("hud-info"))!;
  expect(panel.querySelector(".hud-riichi-count")!.textContent).toBe("리치봉 × 2");
});
