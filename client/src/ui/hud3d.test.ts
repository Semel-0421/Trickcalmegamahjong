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
  const dora = hud3d(view, initialState, clock).find(n => n.classList.contains("dora-card"))!;
  expect(dora.querySelector(".tile-face")).not.toBeNull();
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
    code: "ABC234", host: 0, length: "Tonpuu", started: true, locked: true, public: false,
    seats: [{ nickname: "참가자", kind: "human", apostle: yomi.name, personality: "gloomy" }, empty, empty, empty],
  };
  const cards = hud3d(dealtView(), { ...initialState, room, catalog: [yomi] }, clock);
  const icon = cards[0].querySelector(".seat-card-head .apostle-portrait img");
  expect(icon?.getAttribute("src")).toBe("/apostles/portraits/yomi.webp");
  expect(cards[0].querySelector(".seat-ability")?.textContent).toBe("보름달");
  expect(cards[1].querySelector(".apostle-portrait")).toBeNull();
});
