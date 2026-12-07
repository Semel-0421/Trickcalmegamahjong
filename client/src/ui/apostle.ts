import portraitManifest from "../apostle-portraits.json";
import { getAccount } from "../account";
import { getProgress, isApostleUnlocked } from "../progression";
import type { ApostleChoice } from "../protocol/ApostleChoice";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import type { Personality } from "../protocol/Personality";

export const personalityNames: Record<Personality, string> = {
  pure: "순수", cool: "냉정", mad: "광기", cheerful: "활발", gloomy: "우울", resonance: "공명",
};
const raceColors: Record<string, string> = {
  요정: "#825388", 용족: "#9a3e34", 수인: "#80633a", 정령: "#386674",
  유령: "#56517a", 마녀: "#844668", 엘프: "#38624d", 미스틱: "#4d5e8b",
};

const portraitFiles = new Map(Object.entries(portraitManifest));

export function portraitFile(name: string): string | undefined {
  return portraitFiles.get(name);
}

/** Whether an apostle can be chosen yet: starter fan-art apostles or unlocked via quest/stickers (Plan 25). */
export function isSelectableApostle(apostle: ApostleInfo): boolean {
  return portraitFiles.has(apostle.name) || isApostleUnlocked(apostle.name);
}

/** Whether this player may pick the apostle: starters for everyone (guests included), plus the account's unlocks. */
export function isOwnedApostle(apostle: ApostleInfo): boolean {
  return apostle.starter || isApostleUnlocked(apostle.name);
}

/** Why a locked apostle is locked and how to unlock it. */
export function unlockHint(apostle: ApostleInfo): string {
  if (!getAccount()) return "로그인하면 해금할 수 있어요";
  const quest = getProgress()?.quests.find(entry => entry.apostle === apostle.name);
  if (!quest) return "대국·퀘스트로 해금";
  const price = quest.sticker_price > 0 ? ` 또는 스티커 ${quest.sticker_price}개` : "";
  return `${quest.description} (${quest.count}/${quest.target})${price}`;
}

const OWNED_ONLY_KEY = "trickcal.apostle.ownedOnly.v1";

function readOwnedOnly(): boolean {
  try { return localStorage.getItem(OWNED_ONLY_KEY) === "1"; } catch { return false; }
}

function writeOwnedOnly(on: boolean): void {
  try { localStorage.setItem(OWNED_ONLY_KEY, on ? "1" : "0"); } catch { /* storage unavailable */ }
}

function lockIcon(): SVGElement {
  const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  svg.setAttribute("viewBox", "0 0 16 16");
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("class", "apostle-lock-icon");
  svg.innerHTML = '<rect x="3" y="7" width="10" height="7" rx="1.5" fill="currentColor"/><path d="M5 7V5a3 3 0 0 1 6 0v2" fill="none" stroke="currentColor" stroke-width="1.6"/>';
  return svg;
}

export function portrait(apostle: ApostleInfo, labelled = false): HTMLElement {
  const mark = document.createElement("span");
  mark.className = "apostle-portrait";
  mark.style.backgroundColor = raceColors[apostle.race] ?? "#546153";
  if (labelled) {
    mark.setAttribute("role", "img");
    mark.setAttribute("aria-label", apostle.name);
    mark.title = apostle.name;
  } else {
    mark.setAttribute("aria-hidden", "true");
  }

  const file = portraitFile(apostle.name);
  const initial = () => { mark.textContent = Array.from(apostle.name)[0]; };
  if (file) {
    const image = document.createElement("img");
    image.alt = "";
    image.addEventListener("error", initial, { once: true });
    image.src = import.meta.env.BASE_URL + "apostles/portraits/" + file + ".webp";
    mark.append(image);
  } else {
    initial();
  }
  return mark;
}

/** CSV `제한` is a count ("1") or a named pool ("잎 수"). 02 calls that column 게임당 제한. */
export function limitLabel(limit: string): string {
  return /^\d+$/.test(limit) ? `${limit}회` : limit;
}

export function abilityCard(apostle: ApostleInfo): HTMLElement {
  const card = document.createElement("div");
  card.className = "ability-card";
  const heading = document.createElement("strong");
  heading.textContent = apostle.ability_name;
  card.append(heading);
  if (apostle.eldain) {
    const badge = document.createElement("span");
    badge.className = "eldain-badge";
    badge.textContent = "엘다인";
    card.append(" ", badge);
  }
  const details = document.createElement("dl");
  const pilot = apostle.kind === "패시브 / 액티브" && /^패시브: (.+) \/ 액티브: (.+)$/.exec(apostle.effect);
  const rows = pilot
    ? [["패시브", pilot[1]], ["액티브", pilot[2]], ["발동 시점", apostle.trigger], ["게임당 제한", limitLabel(apostle.limit)]]
    : [["발동 시점", apostle.trigger], ["게임당 제한", limitLabel(apostle.limit)], ["효과", apostle.effect], ["유형", apostle.kind]];
  for (const [label, value] of rows) {
    const term = document.createElement("dt");
    const description = document.createElement("dd");
    term.textContent = label;
    description.textContent = value;
    details.append(term, description);
  }
  card.append(details);
  return card;
}

export function apostlePicker(catalog: ApostleInfo[], choose: (choice: ApostleChoice) => void): HTMLElement {
  const picker = document.createElement("section");
  picker.className = "apostle-picker";
  picker.innerHTML = `
    <h2>사도 선택</h2>
    <label>이름 검색 <input type="search"></label>
    <div class="race-filters" role="group" aria-label="종족 필터"></div>
    <div class="apostle-meta">
      <p class="apostle-count" role="status"></p>
      <button type="button" class="owned-toggle" aria-pressed="false">보유만 보기</button>
    </div>
    <div class="apostle-body">
      <div class="apostle-grid"></div>
      <div class="apostle-selection apostle-sheet"></div>
    </div>`;
  const search = picker.querySelector<HTMLInputElement>("input")!;
  const filters = picker.querySelector(".race-filters")!;
  const grid = picker.querySelector(".apostle-grid")!;
  const selection = picker.querySelector(".apostle-selection")!;
  const ownedToggle = picker.querySelector<HTMLButtonElement>(".owned-toggle")!;
  const byName = (a: ApostleInfo, b: ApostleInfo) => a.name.localeCompare(b.name, "ko");
  const shown = catalog.filter(isSelectableApostle);
  // Obtained apostles first, locked ones after them.
  const playable = [...shown.filter(isOwnedApostle).sort(byName), ...shown.filter(a => !isOwnedApostle(a)).sort(byName)];
  const total = playable.length;
  const ownedCount = playable.filter(isOwnedApostle).length;
  let ownedOnly = readOwnedOnly();
  ownedToggle.setAttribute("aria-pressed", String(ownedOnly));
  const count = picker.querySelector(".apostle-count")!;
  let race = "";
  let selected: ApostleInfo | undefined;

  function showGrid(): void {
    const query = search.value.trim();
    const cards = playable.filter(apostle =>
      (!race || apostle.race === race) && apostle.name.includes(query)
      && (!ownedOnly || isOwnedApostle(apostle)),
    ).map(apostle => {
      const owned = isOwnedApostle(apostle);
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.apostle = apostle.name;
      if (!owned) {
        button.classList.add("locked");
        button.dataset.locked = "";
        button.setAttribute("aria-label", `${apostle.name} (잠김)`);
      }
      button.setAttribute("aria-pressed", String(apostle === selected));
      const name = document.createElement("span");
      name.className = "apostle-name";
      name.textContent = apostle.name;
      const ability = document.createElement("span");
      ability.className = "apostle-ability";
      ability.textContent = apostle.ability_name;
      const mark = portrait(apostle);
      button.append(mark, name, ability);
      if (!owned) {
        const badge = document.createElement("span");
        badge.className = "apostle-lock";
        badge.append(lockIcon());
        button.append(badge);
      }
      button.style.borderLeftColor = mark.style.backgroundColor;
      button.addEventListener("click", () => {
        selected = apostle;
        grid.querySelector('[aria-pressed="true"]')?.setAttribute("aria-pressed", "false");
        button.setAttribute("aria-pressed", "true");
        showSelection(apostle);
      });
      return button;
    });
    count.textContent = `보유 ${ownedCount} / 전체 ${total}`;
    grid.replaceChildren(...(cards.length ? cards : ["검색 결과가 없습니다."]));
  }

  function confirmButton(label: string, enabled: boolean): HTMLButtonElement {
    const confirm = document.createElement("button");
    confirm.type = "button";
    confirm.dataset.selectApostle = "";
    confirm.textContent = label;
    confirm.disabled = !enabled;
    return confirm;
  }

  function showSelection(apostle: ApostleInfo): void {
    const title = document.createElement("p");
    title.className = "apostle-picked";
    title.append(portrait(apostle), ` ${apostle.name}`);
    if (!isOwnedApostle(apostle)) {
      const locked = confirmButton("잠김", false);
      locked.classList.add("apostle-locked-button");
      const hint = document.createElement("p");
      hint.className = "apostle-unlock-hint";
      hint.textContent = unlockHint(apostle);
      selection.replaceChildren(title, abilityCard(apostle), hint, locked);
      return;
    }
    const confirm = confirmButton(`${apostle.name} 선택`, apostle.personality !== "resonance");
    selection.replaceChildren(title, abilityCard(apostle));
    let personality: Personality | null = null;
    if (apostle.personality === "resonance") {
      const label = document.createElement("label");
      const select = document.createElement("select");
      select.name = "personality";
      select.add(new Option("성격을 골라 주세요", ""));
      for (const [value, name] of Object.entries(personalityNames)) {
        if (value !== "resonance") select.add(new Option(name, value));
      }
      select.addEventListener("change", () => {
        personality = (select.value || null) as Personality | null;
        confirm.disabled = personality === null;
      });
      label.append("공명 성격 ", select);
      selection.append(label);
    }
    confirm.addEventListener("click", () => choose({ apostle: apostle.name, personality }));
    selection.append(confirm);
  }

  for (const name of ["", ...new Set(playable.map(apostle => apostle.race))]) {
    const button = document.createElement("button");
    button.type = "button";
    button.dataset.race = name;
    button.textContent = name || "전체";
    button.setAttribute("aria-pressed", String(!name));
    button.addEventListener("click", () => {
      filters.querySelector('[aria-pressed="true"]')?.setAttribute("aria-pressed", "false");
      race = name;
      button.setAttribute("aria-pressed", "true");
      showGrid();
    });
    filters.append(button);
  }
  ownedToggle.addEventListener("click", () => {
    ownedOnly = !ownedOnly;
    writeOwnedOnly(ownedOnly);
    ownedToggle.setAttribute("aria-pressed", String(ownedOnly));
    showGrid();
  });
  search.addEventListener("input", showGrid);
  selection.append(
    Object.assign(document.createElement("p"), { textContent: "사도를 고르면 능력과 확정 버튼이 여기에 남습니다." }),
    confirmButton("사도 선택", false),
  );
  showGrid();
  return picker;
}
