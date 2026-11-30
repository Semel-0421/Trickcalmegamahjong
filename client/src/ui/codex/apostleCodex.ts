import type { ApostleInfo } from "../../protocol/ApostleInfo";
import { abilityCard, isSelectableApostle, portrait } from "../apostle";

function card(apostle: ApostleInfo, selectable: boolean): HTMLElement {
  const node = document.createElement("article");
  node.className = "codex-apostle" + (selectable ? "" : " is-unimplemented");
  node.dataset.apostle = apostle.name;
  const head = document.createElement("header");
  const name = document.createElement("strong");
  name.textContent = apostle.name;
  const race = document.createElement("small");
  race.textContent = apostle.race;
  head.append(portrait(apostle), name, race);
  if (!selectable) {
    const badge = document.createElement("span");
    badge.className = "codex-badge";
    badge.textContent = "미실장";
    head.append(badge);
  }
  node.append(head, abilityCard(apostle));
  return node;
}

function section(title: string, cards: HTMLElement[]): HTMLElement {
  const node = document.createElement("section");
  node.className = "codex-section";
  const heading = document.createElement("h3");
  heading.textContent = `${title} (${cards.length}명)`;
  node.append(heading, ...(cards.length ? cards : [Object.assign(document.createElement("p"), { textContent: "없습니다." })]));
  return node;
}

/** The 사도 도감 tab body. `getCatalog` is read on every redraw, so a late catalog can be filled in with `update()`. */
export function apostleCodex(getCatalog: () => ApostleInfo[]): HTMLElement & { update(): void } {
  const root = document.createElement("div");
  root.className = "codex-apostles";
  const search = document.createElement("input");
  search.type = "search";
  search.placeholder = "이름 검색";
  search.setAttribute("aria-label", "사도 이름 검색");
  const list = document.createElement("div");
  list.className = "codex-apostle-list";
  root.append(search, list);

  function update(): void {
    const catalog = getCatalog();
    if (!catalog.length) {
      list.replaceChildren(Object.assign(document.createElement("p"), { className: "codex-loading", textContent: "불러오는 중…" }));
      return;
    }
    const query = search.value.trim();
    const shown = catalog.filter(apostle => apostle.name.includes(query))
      .sort((a, b) => a.name.localeCompare(b.name, "ko"));
    const ready = shown.filter(isSelectableApostle);
    const later = shown.filter(apostle => !isSelectableApostle(apostle));
    list.replaceChildren(
      section("선택 가능", ready.map(apostle => card(apostle, true))),
      section("미실장", later.map(apostle => card(apostle, false))),
    );
  }
  search.addEventListener("input", update);
  update();
  return Object.assign(root, { update });
}
