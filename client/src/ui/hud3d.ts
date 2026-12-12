import type { PlayerView } from "../protocol/PlayerView";
import type { AppState } from "../state";
import { tileFace } from "../tiles";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import { getEquippedCosmetics } from "../progression";
import { profilePortrait, showProfileAbility } from "./profile";
import { seatName } from "./room";

/** Matches `AbilityConfig::default().sp_max` in `engine/src/rules.rs`. The view does not carry the rules. */
export const SP_MAX = 100;

const slots = ["bottom", "right", "top", "left"]; // relative seat 0..3, centered on each edge
const rel = (seat: number, base: number) => (seat - base + 4) % 4;

function el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text?: string): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  node.className = className;
  if (text !== undefined) node.textContent = text;
  return node;
}

/**
 * SP bar and remaining uses on a seat card. Reads only `sp` and `uses_left`, which `PlayerView` carries
 * for every seat (public), never the hand or any hidden ability state.
 */
export function seatGauge(view: PlayerView, seat: number): HTMLElement {
  const sp = view.sp[seat];
  const uses = view.uses_left[seat];
  const gauge = el("span", "seat-gauge");
  const fill = el("i", "seat-gauge-fill");
  fill.style.width = `${Math.max(0, Math.min(100, (sp / SP_MAX) * 100))}%`;
  gauge.dataset.sp = String(sp);
  gauge.append(fill);
  if (uses !== null) gauge.append(el("b", "seat-gauge-uses", `${uses}`));
  gauge.title = uses === null ? `SP ${sp}/${SP_MAX}` : `SP ${sp}/${SP_MAX} · 남은 능력 ${uses}회`;
  gauge.setAttribute("aria-hidden", "true");
  return gauge;
}

/** One line telling the player what is expected now. */
export function hintText(view: PlayerView): string {
  const legal = view.legal_actions;
  if (legal.some(a => typeof a === "object" && ("Discard" in a || "Riichi" in a))) {
    return legal.includes("Tsumo") ? "쯔모 가능 — 쯔모하거나 버릴 패를 누르세요" : "내 차례 — 버릴 패를 누르세요";
  }
  if (legal.includes("Ron")) return "론 가능 — 론하거나 취소하세요";
  if (legal.length > 0) return "울 수 있습니다 — 아래 버튼을 고르세요";
  return "다른 사람의 차례입니다";
}

/** How long the name/ability popover stays open without another touch. */
export const POPOVER_MS = 3000;
let popover: { node: HTMLElement; seat: string; timer: ReturnType<typeof setTimeout> } | null = null;
let outsideListener = false;

export function closeSeatPopover(): void {
  if (!popover) return;
  clearTimeout(popover.timer);
  popover.node.remove();
  popover = null;
}

function openSeatPopover(card: HTMLElement, name: string, apostle: ApostleInfo | undefined): void {
  const open = popover;
  if (open && open.seat === card.dataset.seat && open.node.isConnected) {
    clearTimeout(open.timer);
    open.timer = setTimeout(closeSeatPopover, POPOVER_MS);
    return;
  }
  closeSeatPopover();
  const node = el("div", "seat-popover");
  node.setAttribute("role", "status");
  node.append(el("strong", "seat-popover-name", name));
  if (apostle) {
    node.append(el("span", "seat-popover-apostle", apostle.name));
    node.append(el("span", "seat-popover-ability", apostle.ability_name));
    if (apostle.effect) node.append(el("span", "seat-popover-effect", apostle.effect));
  }
  document.body.append(node);
  const anchor = card.getBoundingClientRect();
  const box = node.getBoundingClientRect();
  const room = 6;
  const left = Math.min(Math.max(room, anchor.left + anchor.width / 2 - box.width / 2), window.innerWidth - box.width - room);
  const below = anchor.bottom + room + box.height <= window.innerHeight;
  node.style.left = `${left}px`;
  node.style.top = `${below ? anchor.bottom + room : Math.max(room, anchor.top - room - box.height)}px`;
  popover = { node, seat: card.dataset.seat ?? "", timer: setTimeout(closeSeatPopover, POPOVER_MS) };
  if (!outsideListener) {
    outsideListener = true;
    document.addEventListener("pointerdown", event => {
      const target = event.target as Node | null;
      if (!popover || (target && popover.node.contains(target))) return;
      const owner = target instanceof Element ? target.closest<HTMLElement>(".seat-card") : null;
      if (owner?.dataset.seat !== popover.seat) closeSeatPopover();
    }, true);
  }
}

/** Tap, hover or keyboard focus on a portrait briefly shows the player's name and apostle ability. */
function bindSeatInfo(card: HTMLElement, name: string, apostle: ApostleInfo | undefined): void {
  const open = () => openSeatPopover(card, name, apostle);
  card.addEventListener("click", open);
  card.addEventListener("focus", open);
  card.addEventListener("pointerenter", event => { if (event.pointerType === "mouse") open(); });
  card.addEventListener("pointerleave", event => { if (event.pointerType === "mouse") closeSeatPopover(); });
  card.addEventListener("keydown", event => { if (event.key === "Escape") closeSeatPopover(); });
}

/** Face-up indicators plus face-down kan slots, matching common riichi HUD (max 5). */
export const DORA_SLOT_COUNT = 5;

/** Short match line for the top-left dora panel (Mahjong Soul-style). */
export function matchMetaText(state: AppState): string {
  const length = state.room?.length === "Tonpuu" ? "동풍전" : "반장전";
  return `4인 · ${length}`;
}

/**
 * Overlay for the 3D table: four square apostle portraits (edge midpoints / top offset),
 * a top-left panel (match meta, dora slots, riichi/honba) and a hint line.
 */
export function hud3d(
  view: PlayerView, state: AppState, clock: (turnMs: number, reserveMs: number) => HTMLElement,
  idleCards?: Map<number, { key: string; card: HTMLElement }>,
): HTMLElement[] {
  const out: HTMLElement[] = [];
  for (let seat = 0; seat < 4; seat++) {
    const notice = state.profiles.abilities.find(entry => entry.seat === seat);
    const nickname = seatName(state.room, seat);
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    // Timers, pose queues and ability notices need fresh lifetimes. Cache only idle opponents.
    const idle = idleCards && seat !== view.seat && !notice && !state.profiles.motions[seat]?.length
      && !state.timer?.acting.includes(seat);
    const key = idle && JSON.stringify([view.seat, view.dealer, view.riichi[seat], nickname,
      apostle?.name, view.sp[seat], view.uses_left[seat]]);
    const cached = idleCards?.get(seat);
    if (cached && key === cached.key) {
      out.push(cached.card);
      continue;
    }
    const card = el("section", `seat-card seat-pos-${slots[rel(seat, view.seat)]}`);
    card.dataset.slot = slots[rel(seat, view.seat)];
    card.dataset.seat = String(seat);
    if (seat === view.seat) card.classList.add("me");
    if (seat === view.dealer) card.classList.add("dealer");
    if (view.riichi[seat]) card.classList.add("riichi");
    card.append(apostle ? profilePortrait(apostle, state.profiles.motions[seat]) : el("span", "seat-empty"));
    if (apostle) card.append(seatGauge(view, seat));
    const label = el("span", "seat-nickname", nickname);
    label.setAttribute("aria-hidden", "true");
    label.title = nickname;
    card.append(label);
    if (seat === view.seat) {
      const equippedTitle = getEquippedCosmetics().title;
      if (equippedTitle) {
        const titleBadge = el("span", "seat-title", `«${equippedTitle}»`);
        titleBadge.setAttribute("aria-hidden", "true");
        titleBadge.title = equippedTitle;
        card.append(titleBadge);
      }
    }
    const name = nickname + (seat === view.seat ? " (나)" : "");
    card.tabIndex = 0;
    card.setAttribute("role", "button");
    const sp = view.sp[seat];
    const uses = view.uses_left[seat];
    const gaugeText = apostle ? ` SP ${sp}${uses === null ? "" : ` · 남은 능력 ${uses}회`}` : "";
    card.setAttribute("aria-label", `${name} 정보 보기${gaugeText}`);
    bindSeatInfo(card, name, apostle);
    if (state.timer?.acting.includes(seat)) {
      card.classList.add("acting");
      // My countdown sits above the hand, not on the corner card.
      if (seat !== view.seat) card.append(clock(state.timer.turn_ms_left[seat], state.timer.reserve_ms_left[seat]));
    }
    showProfileAbility(card, notice);
    if (key) idleCards?.set(seat, { key, card });
    else idleCards?.delete(seat);
    out.push(card);
  }
  if (!idleCards) out.push(matchPanel(view, state));
  out.push(el("p", "table-hint", hintText(view)));
  return out;
}

export function matchPanel(view: PlayerView, state: AppState): HTMLElement {
  const panel = el("section", "hud-info");
  panel.append(el("p", "hud-match-meta", matchMetaText(state)));
  const doraRow = el("div", "hud-dora");
  doraRow.setAttribute("aria-label", "도라 표시패");
  const shown = view.dora_indicators.map(id => tileFace(id));
  const backs = Array.from({ length: Math.max(0, DORA_SLOT_COUNT - shown.length) }, () => tileFace(0, { back: true }));
  doraRow.append(...shown, ...backs);
  const counts = el("div", "hud-counts");
  counts.append(
    el("span", "hud-riichi-count", `리치봉 × ${view.deposits / 1_000_000}`),
    el("span", "hud-honba-count", `연장봉 × ${view.honba}`),
  );
  panel.append(doraRow, counts);
  return panel;
}
