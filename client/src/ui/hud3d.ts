import type { PlayerView } from "../protocol/PlayerView";
import type { AppState } from "../state";
import { tileFace, tileLabel } from "../tiles";
import { profilePortrait, showProfileAbility } from "./profile";
import { seatName } from "./room";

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

/**
 * Overlay for the 3D table: four seat cards in the corners (wind, name, rank, points, ability),
 * the dora card and a hint line. Same layout idea as the reference games.
 */
export function hud3d(
  view: PlayerView, state: AppState, clock: (turnMs: number, reserveMs: number) => HTMLElement,
): HTMLElement[] {
  const order = [0, 1, 2, 3].sort((a, b) => view.scores[b] - view.scores[a] || a - b);
  const out: HTMLElement[] = [];
  for (let seat = 0; seat < 4; seat++) {
    const card = el("section", "seat-card");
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
      el("span", "seat-wind", tileLabel(27 + rel(seat, view.round[1] - 1))),
      el("span", "seat-name", seatName(state.room, seat) + (seat === view.seat ? " (나)" : "")),
      ...(dealer ? [el("span", "seat-oya", "친")] : []),
      el("span", "seat-rank", `${order.indexOf(seat) + 1}위`),
    );
    const score = el("div", "seat-score", points.format(view.scores[seat]));
    if (view.riichi[seat]) score.append(el("span", "seat-riichi", "리치"));
    card.append(head, score);
    if (apostle) {
      card.append(el("div", "seat-ability", apostle.ability_name));
      if (seat === view.seat) {
        const uses = view.uses_left[seat];
        card.append(el("div", "seat-resources", `SP ${view.sp[seat]}/100${uses === null ? "" : ` · 남은 능력 ${uses}회`}`));
      }
    }
    if (state.timer?.acting.includes(seat)) {
      card.classList.add("acting");
      // My countdown sits above the hand, not on the corner card.
      if (seat !== view.seat) card.append(clock(state.timer.turn_ms_left[seat], state.timer.reserve_ms_left[seat]));
    }
    showProfileAbility(card, state.profiles.abilities.find(notice => notice.seat === seat));
    out.push(card);
  }
  const dora = el("section", "dora-card");
  dora.append(el("span", "dora-label", "도라"), ...view.dora_indicators.map(id => tileFace(id)));
  out.push(dora, el("p", "table-hint", hintText(view)));
  return out;
}
