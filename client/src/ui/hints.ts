import type { PlayerView } from "../protocol/PlayerView";
import type { TileId } from "../protocol/TileId";
import { tileFace, tileKind, tileLabel } from "../tiles";

/** Wait kinds of a concealed hand (engine `hand_waits`); empty when not tenpai. */
export type WaitsFn = (tiles: TileId[], meldCount: number) => number[];

/** Copies of a kind the player can see: own hand and draw, every river, every meld, dora indicators. */
export function visibleCount(view: PlayerView, kind: number): number {
  const ids: number[] = [...view.my_hand, ...(view.my_draw === null ? [] : [view.my_draw]), ...view.dora_indicators];
  for (const river of view.rivers) for (const entry of river) if (entry.called_by === null) ids.push(entry.tile);
  for (const melds of view.melds) {
    for (const meld of melds) {
      const tiles = Object.values(meld as Record<string, unknown>)[0] as { tiles?: number[] } | number[] | undefined;
      const list = Array.isArray(tiles) ? tiles : tiles?.tiles;
      if (Array.isArray(list)) ids.push(...list);
    }
  }
  return ids.filter(id => tileKind(id) === kind).length;
}

/** Waits of my current 13-tile hand (no draw in hand), with how many copies are still unseen. */
export function currentWaits(view: PlayerView, waits: WaitsFn): { kind: number; left: number }[] {
  if (view.my_draw !== null) return [];
  const melds = view.melds[view.seat].length;
  if (view.my_hand.length + 3 * melds !== 13) return [];
  return waits(view.my_hand, melds).map(kind => ({ kind, left: Math.max(0, 4 - visibleCount(view, kind)) }));
}

/** Tiles in a 14-tile hand whose discard leaves the hand tenpai (riichi support). */
export function tenpaiDiscards(view: PlayerView, waits: WaitsFn): Set<TileId> {
  const out = new Set<TileId>();
  if (view.my_draw === null) return out;
  const all = [...view.my_hand, view.my_draw];
  const melds = view.melds[view.seat].length;
  const tried = new Map<number, boolean>();
  for (const id of all) {
    const kind = tileKind(id);
    let ok = tried.get(kind);
    if (ok === undefined) {
      const rest = all.filter(other => other !== id);
      ok = waits(rest, melds).length > 0;
      tried.set(kind, ok);
    }
    if (ok) out.add(id);
  }
  return out;
}

/** "대기" button on the right of the hand; opens the wait tiles with unseen counts. */
export function waitHint(list: { kind: number; left: number }[]): HTMLElement | null {
  if (!list.length) return null;
  const box = document.createElement("div");
  box.className = "wait-hint";
  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "wait-hint-toggle";
  toggle.textContent = "대기";
  toggle.setAttribute("aria-expanded", "false");
  const panel = document.createElement("div");
  panel.className = "wait-hint-panel";
  panel.hidden = true;
  panel.setAttribute("role", "list");
  panel.setAttribute("aria-label", "화료 대기패");
  for (const { kind, left } of list) {
    const item = document.createElement("span");
    item.className = "wait-hint-tile";
    item.setAttribute("role", "listitem");
    item.setAttribute("aria-label", `${tileLabel(kind)} 남은 ${left}장`);
    if (left === 0) item.classList.add("is-dead");
    const count = document.createElement("span");
    count.className = "wait-hint-left";
    count.textContent = `${left}`;
    item.append(tileFace(kind * 4), count);
    panel.append(item);
  }
  toggle.addEventListener("click", () => {
    panel.hidden = !panel.hidden;
    toggle.setAttribute("aria-expanded", String(!panel.hidden));
  });
  box.append(panel, toggle);
  return box;
}

/** Kinds I discarded myself (sutehai furiten source). */
function ownRiverKinds(view: PlayerView): Set<number> {
  return new Set(view.rivers[view.seat].map(entry => tileKind(entry.tile)));
}

/** Waits after discarding `tile` for riichi, and whether that would be furiten. */
export function riichiCheck(view: PlayerView, tile: TileId, waits: WaitsFn): { waits: number[]; furiten: boolean } {
  const all = [...view.my_hand, ...(view.my_draw === null ? [] : [view.my_draw])].filter(id => id !== tile);
  const list = waits(all, view.melds[view.seat].length);
  const river = ownRiverKinds(view);
  river.add(tileKind(tile));
  return { waits: list, furiten: list.some(kind => river.has(kind)) };
}

/** "후리텐" badge by the hand when one of my current waits is already in my own river. */
export function furitenBadge(view: PlayerView, waits: { kind: number }[]): HTMLElement | null {
  const river = ownRiverKinds(view);
  const hit = waits.filter(wait => river.has(wait.kind));
  if (!hit.length) return null;
  const badge = document.createElement("p");
  badge.className = "furiten-badge";
  badge.setAttribute("role", "status");
  badge.textContent = "후리텐";
  badge.title = `이미 버린 대기패: ${hit.map(wait => tileLabel(wait.kind)).join(", ")} — 론을 할 수 없습니다`;
  return badge;
}
