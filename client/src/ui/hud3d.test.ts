import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { RoomInfo } from "../protocol/RoomInfo";
import { expect, test } from "vitest";
import type { PlayerView } from "../protocol/PlayerView";
import { dealtView } from "../scene/fixtures";
import { initialState } from "../state";
import { hintText, hud3d } from "./hud3d";

const clock = () => document.createElement("div");

test("seat_cards_ranked_and_in_corners", () => {
  const view: PlayerView = dealtView({ scores: [24_000_000, 27_500_000, 25_000_000, 23_500_000], riichi: [false, true, false, false] });
  const cards = hud3d(view, initialState, clock).filter(n => n.classList.contains("seat-card"));
  expect(cards.map(c => c.dataset.slot)).toEqual(["bottom", "right", "top", "left"]);
  expect(cards.map(c => c.querySelector(".seat-rank")!.textContent)).toEqual(["3위", "1위", "2위", "4위"]);
  expect(cards[1].querySelector(".seat-score")!.textContent).toContain("27,500,000");
  expect(cards[1].classList.contains("riichi")).toBe(true);
  expect(cards[0].classList.contains("me")).toBe(true);
  expect(cards[0].classList.contains("dealer")).toBe(true);
  expect(cards[0].querySelector(".seat-oya")!.textContent).toBe("친");
  expect(cards.map(c => [...c.classList].find(k => k.startsWith("seat-pos-")))).toEqual(
    ["seat-pos-bottom", "seat-pos-right", "seat-pos-top", "seat-pos-left"]);
});

test("info_panel_shows_dora_riichi_and_honba", () => {
  const view = dealtView({ dora_indicators: [100, 104], deposits: 2_000_000, honba: 3 });
  const nodes = hud3d(view, initialState, clock);
  const panel = nodes.find(n => n.classList.contains("hud-info"))!;
  expect(panel.querySelectorAll(".tile-face")).toHaveLength(2);
  expect(panel.querySelector(".hud-riichi-count")!.textContent).toBe("리치봉 × 2");
  expect(panel.querySelector(".hud-honba-count")!.textContent).toBe("연장봉 × 3");
  expect(nodes.some(n => n.classList.contains("dora-card"))).toBe(false);
});

test("seat_cards_show_sp_and_my_uses", () => {
  const view = dealtView({ sp: [40, 100, 0, 70], uses_left: [2, 1, null, 0] });
  const seat = { nickname: "P", kind: "human", apostle: "레테", personality: "cool" } as const;
  const state = {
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
  const cards = hud3d(view, state, clock).filter(n => n.classList.contains("seat-card"));
  const mine = cards[0];
  const bar = mine.querySelector<HTMLProgressElement>(".sp-bar")!;
  expect(bar.value).toBe(40);
  expect(bar.max).toBe(100);
  expect(mine.querySelector(".seat-uses")!.textContent).toBe("남은 2회");
  expect(mine.querySelector(".seat-ability")!.getAttribute("title")).toContain("지움");
  expect(cards[1].querySelector(".sp-thin")).not.toBeNull();
  expect(cards[1].querySelector(".seat-uses")).toBeNull();
  expect(cards[2].querySelector(".seat-uses")).toBeNull();
});

test("hint_follows_legal_actions", () => {
  expect(hintText(dealtView({ legal_actions: [{ Discard: 3 }] }))).toContain("버릴 패");
  expect(hintText(dealtView({ legal_actions: ["Tsumo", { Discard: 3 }] }))).toContain("쯔모");
  expect(hintText(dealtView({ legal_actions: ["Ron", "Pass"] }))).toContain("론");
  expect(hintText(dealtView({ legal_actions: ["Pass", { Pon: [1, 2] }] }))).toContain("울 수");
  expect(hintText(dealtView())).toContain("다른 사람");
});

test("selected apostle icon sits in the seat profile header", () => {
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
  const icon = cards[0].querySelector(".seat-card-head .apostle-portrait img");
  expect(icon?.getAttribute("src")).toBe("/apostles/portraits/yomi.webp");
  expect(cards[0].querySelector(".seat-ability")?.textContent).toBe("보름달");
  expect(cards[1].querySelector(".apostle-portrait")).toBeNull();
});

test("seat_cards_show_large_winds_and_riichi_badge", () => {
  const view: PlayerView = dealtView({ riichi: [false, true, false, false] });
  const cards = hud3d(view, initialState, clock).filter(n => n.classList.contains("seat-card"));
  const winds = cards.map(c => c.querySelector(".seat-wind")!);
  expect(winds.map(w => w.textContent).sort()).toEqual(["北", "南", "東", "西"].sort());
  const dealer = cards.find(c => c.classList.contains("dealer"))!;
  expect(dealer.querySelector(".seat-wind")!.classList.contains("is-dealer")).toBe(true);
  expect(dealer.querySelector(".seat-wind")!.textContent).toBe("東");
  expect(cards[1].querySelector(".seat-riichi")!.parentElement).toBe(cards[1]);
  expect(cards[0].querySelector(".seat-riichi")).toBeNull();
});

test("riichi_count_is_sticks_not_points", () => {
  const view = dealtView({ deposits: 2_000_000 });
  const panel = hud3d(view, initialState, clock).find(n => n.classList.contains("hud-info"))!;
  expect(panel.querySelector(".hud-riichi-count")!.textContent).toBe("리치봉 × 2");
});
