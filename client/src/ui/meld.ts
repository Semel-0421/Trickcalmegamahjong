import type { Meld } from "../protocol/Meld";
import { tileFace } from "../tiles";

export const relative = (seat: number, base: number) => (seat - base + 4) % 4;
/** 1 하가(오른쪽), 2 대면, 3 상가(왼쪽). 치는 상가의 버림만. */
export const directions = ["", "하가", "대면", "상가"];

export function meldTiles(meld: Meld, seat: number): HTMLElement {
  const group = document.createElement("div");
  group.className = "meld";
  if ("Ankan" in meld) {
    group.append(...meld.Ankan.tiles.map((id, index) => tileFace(id, { back: index === 0 || index === 3 })));
    return group;
  }
  const { from, tiles, called } = "Chi" in meld ? meld.Chi
    : "Pon" in meld ? meld.Pon : "Kakan" in meld ? meld.Kakan : meld.Daiminkan;
  const source = relative(from, seat);
  const order = tiles.filter(id => id !== called);
  order.splice(source === 3 ? 0 : source === 2 ? 1 : order.length, 0, called);
  group.title = `${directions[source]}에서 가져온 패`;
  group.append(...order.map(id => tileFace(id, { sideways: id === called })));
  return group;
}
