import portraitManifest from "../apostle-portraits.json";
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
  for (const [label, value] of [
    ["발동 시점", apostle.trigger], ["제한", apostle.limit], ["효과", apostle.effect], ["유형", apostle.kind],
  ]) {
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
    <div class="apostle-grid"></div>
    <div class="apostle-selection"></div>`;
  const search = picker.querySelector<HTMLInputElement>("input")!;
  const filters = picker.querySelector(".race-filters")!;
  const grid = picker.querySelector(".apostle-grid")!;
  const selection = picker.querySelector(".apostle-selection")!;
  const playable = catalog.filter(apostle => portraitFiles.has(apostle.name))
    .sort((a, b) => a.name.localeCompare(b.name, "ko"));
  let race = "";
  let selected: ApostleInfo | undefined;

  function showGrid(): void {
    const query = search.value.trim();
    const cards = playable.filter(apostle =>
      (!race || apostle.race === race) && apostle.name.includes(query),
    ).map(apostle => {
      const button = document.createElement("button");
      button.type = "button";
      button.dataset.apostle = apostle.name;
      button.setAttribute("aria-pressed", String(apostle === selected));
      button.append(portrait(apostle), " ", apostle.name);
      button.addEventListener("click", () => {
        selected = apostle;
        grid.querySelector('[aria-pressed="true"]')?.setAttribute("aria-pressed", "false");
        button.setAttribute("aria-pressed", "true");
        showSelection(apostle);
      });
      return button;
    });
    grid.replaceChildren(...(cards.length ? cards : ["검색 결과가 없습니다."]));
  }

  function showSelection(apostle: ApostleInfo): void {
    const confirm = document.createElement("button");
    confirm.type = "button";
    confirm.dataset.selectApostle = "";
    confirm.textContent = `${apostle.name} 선택`;
    selection.replaceChildren(abilityCard(apostle));
    let personality: Personality | null = null;
    if (apostle.personality === "resonance") {
      const label = document.createElement("label");
      const select = document.createElement("select");
      select.name = "personality";
      select.add(new Option("성격을 골라 주세요", ""));
      for (const [value, name] of Object.entries(personalityNames)) {
        if (value !== "resonance") select.add(new Option(name, value));
      }
      confirm.disabled = true;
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
  search.addEventListener("input", showGrid);
  showGrid();
  return picker;
}
