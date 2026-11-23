import type { PlayerView } from "../protocol/PlayerView";
import type { AppState } from "../state";
import { tileFace, tileLabel } from "../tiles";
import { profilePortrait, showProfileAbility } from "./profile";
import { seatName } from "./room";

/** Matches `AbilityConfig::default().sp_max` in `engine/src/rules.rs`. The view does not carry the rules. */
export const SP_MAX = 100;

const points = new Intl.NumberFormat("ko-KR");
const slots = ["bottom", "right", "top", "left"]; // relative seat 0..3, centered on each edge
const rel = (seat: number, base: number) => (seat - base + 4) % 4;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/** One line telling the player what is expected now. */
export function hintText(view: PlayerView): string {
  const legal = view.legal_actions;
  if (legal.some(a => typeof a === "object" && ("Discard" in a || "Riichi" in a))) {
    return legal.includes("Tsumo") ? "쯔모 가능 — 쯔모하거나 버릴 패를 누르세요" : "내 차례 — 버릴 패를 누르세요";
  }
  if (legal.includes("Ron")) return "론 가능 — 론하거나 통과하세요";
  if (legal.length > 0) return "울 수 있습니다 — 아래 버튼을 고르세요";
  return "다른 사람의 차례입니다";
}

/** 東南西北 for a seat's wind (0 = east). */
export const WIND_GLYPHS = ["東", "南", "西", "北"] as const;

/** Large seat-wind glyph; the dealer gets its own color. */
function seatWind(wind: number, dealer: boolean): HTMLElement {
  const node = el("span", dealer ? "seat-wind is-dealer" : "seat-wind", WIND_GLYPHS[wind]);
  node.setAttribute("aria-label", `${tileLabel(27 + wind)}${dealer ? " (친)" : ""}`);
  return node;
}

/**
 * Overlay for the 3D table: four compact seat cards (face first, one position class per seat),
 * a top-left panel (dora, riichi sticks, honba) and a hint line.
 */
export function hud3d(
  view: PlayerView, state: AppState, clock: (turnMs: number, reserveMs: number) => HTMLElement,
): HTMLElement[] {
  const order = [0, 1, 2, 3].sort((a, b) => view.scores[b] - view.scores[a] || a - b);
  const out: HTMLElement[] = [];
  for (let seat = 0; seat < 4; seat++) {
    const card = el("section", `seat-card seat-pos-${slots[rel(seat, view.seat)]}`);
    card.dataset.slot = slots[rel(seat, view.seat)];
    card.dataset.seat = String(seat);
    const dealer = seat === view.round[1] - 1;
    if (seat === view.seat) card.classList.add("me");
    if (dealer) card.classList.add("dealer");
    if (view.riichi[seat]) card.classList.add("riichi");
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    const head = el("div", "seat-card-head");
    if (apostle) head.append(profilePortrait(apostle, state.profiles.motions[seat], true));
    head.append(
      seatWind(rel(seat, view.round[1] - 1), dealer),
      el("span", "seat-name", seatName(state.room, seat) + (seat === view.seat ? " (나)" : "")),
      ...(dealer ? [el("span", "seat-oya", "친")] : []),
      el("span", "seat-rank", `${order.indexOf(seat) + 1}위`),
    );
    const score = el("div", "seat-score", points.format(view.scores[seat]));
    if (view.riichi[seat]) {
      const badge = el("span", "seat-riichi", "리치");
      badge.setAttribute("aria-label", "리치 선언");
      card.append(badge);
    }
    const sp = document.createElement("progress");
    sp.className = seat === view.seat ? "sp-bar" : "sp-bar sp-thin";
    sp.max = SP_MAX;
    sp.value = view.sp[seat];
    sp.setAttribute("aria-label", `SP ${view.sp[seat]}/${SP_MAX}`);
    card.append(head, score, sp);
    if (apostle) {
      const line = el("div", "seat-ability", apostle.ability_name);
      if (seat === view.seat) {
        line.tabIndex = 0;
        line.title = apostle.effect;
      }
      card.append(line);
    }
    if (seat === view.seat && view.uses_left[seat] !== null) {
      card.append(el("div", "seat-uses", `남은 ${view.uses_left[seat]}회`));
    }
    if (state.timer?.acting.includes(seat)) {
      card.classList.add("acting");
      // My countdown sits above the hand, not on the corner card.
      if (seat !== view.seat) card.append(clock(state.timer.turn_ms_left[seat], state.timer.reserve_ms_left[seat]));
    }
    showProfileAbility(card, state.profiles.abilities.find(notice => notice.seat === seat));
    out.push(card);
  }
  const panel = el("section", "hud-info");
  const doraRow = el("div", "hud-dora");
  doraRow.append(el("span", "hud-label", "도라"), ...view.dora_indicators.map(id => tileFace(id)));
  const counts = el("div", "hud-counts");
  counts.append(
    el("span", "hud-riichi-count", `리치봉 × ${view.deposits / 1_000_000}`),
    el("span", "hud-honba-count", `연장봉 × ${view.honba}`),
  );
  panel.append(doraRow, counts);
  out.push(panel, el("p", "table-hint", hintText(view)));
  return out;
}
