import type { PlayerView } from "../protocol/PlayerView";
import type { TileId } from "../protocol/TileId";
import { tileFace, tileKind, tileLabel } from "../tiles";
import type { Yaku } from "../protocol/Yaku";
import { yakuName } from "../overlay/winScreen";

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
export function waitHint(
  list: { kind: number; left: number }[],
  details?: () => { summary: string; hans: Map<number, number | null> },
): HTMLElement | null {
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
  // The WASM scoring previews and hidden tile nodes are only needed on first open.
  toggle.addEventListener("click", () => {
    const { summary, hans } = details?.() ?? {};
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
      if (hans?.has(kind)) {
        const han = hans.get(kind);
        const tag = document.createElement("span");
        tag.className = "wait-hint-han";
        tag.textContent = han === null || han === undefined ? "역없음" : `${han}판`;
        item.append(tag);
      }
      panel.append(item);
    }
    if (summary) {
      const line = document.createElement("p");
      line.className = "wait-hint-yaku";
      line.textContent = summary;
      panel.append(line);
    }
  }, { once: true });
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

/** Waits and furiten after a discard, plus shanten when a distance function is available. */
export function riichiCheck(view: PlayerView, tile: TileId, waits: WaitsFn,
  distance?: (tiles: TileId[], meldCount: number) => number | undefined,
): { waits: number[]; furiten: boolean; shanten?: number } {
  const all = [...view.my_hand, ...(view.my_draw === null ? [] : [view.my_draw])].filter(id => id !== tile);
  const meldCount = view.melds[view.seat].length;
  const list = waits(all, meldCount);
  const river = ownRiverKinds(view);
  river.add(tileKind(tile));
  const shanten = distance && (list.length ? 0 : distance(all, meldCount));
  return { waits: list, furiten: list.some(kind => river.has(kind)), ...(shanten === undefined ? {} : { shanten }) };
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

/** Engine `win_preview`: best yaku reading if the wait completes the hand (dora not counted). */
export type PreviewFn = (
  tiles: TileId[], meldsJson: string, winKind: number, seatWind: number, roundWind: number, riichi: boolean, tsumo: boolean,
) => { yaku: [string, number][]; han: number } | null;

export type WaitYaku = { kind: number; ron: { yaku: [string, number][]; han: number } | null; tsumo: { yaku: [string, number][]; han: number } | null };

/** Dora count in hand + melds + the winning tile, from the indicators (next tile of each). */
export function doraCount(view: PlayerView, winKind: number): number {
  const next = (kind: number) => kind < 27 ? Math.floor(kind / 9) * 9 + (kind % 9 + 1) % 9
    : kind < 31 ? 27 + (kind - 27 + 1) % 4 : 31 + (kind - 31 + 1) % 3;
  const doras = view.dora_indicators.map(id => next(tileKind(id)));
  const kinds = [...view.my_hand.map(tileKind), winKind];
  for (const meld of view.melds[view.seat]) {
    const body = Object.values(meld as Record<string, { tiles: number[] }>)[0];
    kinds.push(...body.tiles.map(tileKind));
  }
  return kinds.reduce((sum, kind) => sum + doras.filter(d => d === kind).length, 0);
}

/** Yaku preview for each wait, by ron and by tsumo. */
export function waitYaku(view: PlayerView, waitKinds: number[], preview: PreviewFn): WaitYaku[] {
  const dealer = view.dealer;
  const seatWind = 27 + (view.seat - dealer + 4) % 4;
  const melds = JSON.stringify(view.melds[view.seat]);
  const riichi = view.riichi[view.seat];
  return waitKinds.map(kind => ({
    kind,
    ron: preview(view.my_hand, melds, kind, seatWind, view.round[0], riichi, false),
    tsumo: preview(view.my_hand, melds, kind, seatWind, view.round[0], riichi, true),
  }));
}

/** "확정: … / 가능: … / 합계 a~b판 (+도라 d)" summary for the hint panel. */
export function yakuSummary(view: PlayerView, list: WaitYaku[]): string {
  const readings = list.map(w => w.ron ?? w.tsumo).filter((r): r is NonNullable<typeof r> => r !== null);
  if (!readings.length) return "역 없음 — 화료할 수 없는 대기입니다";
  const names = readings.map(r => new Set(r.yaku.map(([name]) => name)));
  const fixed = [...names[0]].filter(name => names.every(set => set.has(name)));
  const possible = [...new Set(names.flatMap(set => [...set]))].filter(name => !fixed.includes(name));
  const label = (name: string) => yakuName(name as Yaku) ?? name;
  const hans = readings.map(r => r.han);
  const low = Math.min(...hans), high = Math.max(...hans);
  const dora = Math.max(0, ...list.map(w => doraCount(view, w.kind)));
  const parts = [
    `확정: ${fixed.length ? fixed.map(label).join(", ") : "없음"}`,
    ...(possible.length ? [`가능: ${possible.map(label).join(", ")}`] : []),
    `합계 ${low === high ? low : `${low}~${high}`}판${dora ? ` (+도라 ${dora})` : ""}`,
  ];
  return parts.join(" / ");
}
