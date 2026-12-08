import { afterEach, expect, test, vi } from "vitest";
import type { ApostleInfo } from "../../protocol/ApostleInfo";
import type { Yaku } from "../../protocol/Yaku";
import { lobby } from "../lobby";
import { isSelectableApostle } from "../apostle";
import { closeCodex, openCodex, setCodexCatalog } from "./codexDialog";
import { yakuList, yakuName } from "./yakuList";

afterEach(() => {
  closeCodex();
  setCodexCatalog([]);
  document.body.replaceChildren();
});

const info = (name: string): ApostleInfo => ({
  name, race: "유령", personality: "cool", eldain: false, starter: true,
  ability_name: `${name} 능력`, trigger: "임의", limit: "2", effect: "효과", kind: "후리텐",
});
const keydown = (target: Element, key: string) =>
  target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
const selectedTab = () => document.querySelector(".codex-tab[aria-selected='true']")?.textContent;

test("yaku list covers every yaku with text", () => {
  const keys = Object.keys(yakuList) as Yaku[];
  for (const key of keys) {
    expect(yakuName(key)).not.toBe("");
    expect(yakuList[key].condition.length).toBeGreaterThan(0);
  }
});

test("yaku han match the engine", () => {
  expect(yakuList.Riichi).toMatchObject({ closed: 1, open: null });
  expect(yakuList.Honitsu).toMatchObject({ closed: 3, open: 2 });
  expect(yakuList.Chinitsu).toMatchObject({ closed: 6, open: 5 });
  expect(yakuList.Daichisei.closed).toBe(26);
  expect(yakuList.CultLeaderAdvent).toMatchObject({ closed: 6, open: 5 });
  expect(yakuList.WorldTreeEldr).toMatchObject({ closed: 26, open: 26 });
  expect(yakuList.Kokushi13.group).toBe("더블 역만");
});

test("dialog opens on the requested tab, switches tabs, and closes", () => {
  openCodex("apostles", []);
  expect(selectedTab()).toBe("사도 도감");
  expect(document.querySelectorAll(".codex-tab")).toHaveLength(4);
  expect([...document.querySelectorAll(".codex-tab")].map(tab => tab.textContent)).toEqual(["역 일람", "부수 계산", "사도 도감", "통계"]);
  document.querySelector<HTMLButtonElement>(".codex-tab[data-tab='fu']")!.click();
  expect(selectedTab()).toBe("부수 계산");
  expect(document.querySelector(".codex-body")?.textContent).toContain("계산 순서");
  document.querySelector<HTMLButtonElement>(".codex-tab[data-tab='yaku']")!.click();
  expect(document.querySelector(".codex-body")?.textContent).toContain("리치");
  document.querySelector<HTMLButtonElement>(".options-close")!.click();
  expect(document.querySelector(".codex-dialog")).toBeNull();
  openCodex("yaku");
  keydown(document.querySelector(".codex-dialog")!, "Escape");
  expect(document.querySelector(".codex-dialog")).toBeNull();
});

test("apostle tab splits selectable from not yet implemented", () => {
  const ready = info("란");
  const later = info("미등록 사도");
  expect(isSelectableApostle(ready)).toBe(true);
  expect(isSelectableApostle(later)).toBe(false);
  openCodex("apostles", [ready, later]);
  const sections = document.querySelectorAll(".codex-section");
  expect(sections[0].querySelector("h3")?.textContent).toContain("선택 가능");
  expect(sections[0].querySelector("[data-apostle='란']")).not.toBeNull();
  expect(sections[0].querySelector(".codex-badge")).toBeNull();
  expect(sections[1].querySelector("h3")?.textContent).toContain("미실장");
  const card = sections[1].querySelector("[data-apostle='미등록 사도']")!;
  expect(card.querySelector(".codex-badge")?.textContent).toBe("미실장");
});

test("apostle tab shows loading until the catalog arrives", () => {
  openCodex("apostles");
  expect(document.querySelector(".codex-body")?.textContent).toContain("불러오는 중…");
  setCodexCatalog([info("란")]);
  expect(document.querySelector(".codex-body")?.textContent).toContain("란 능력");
});

test("lobby has a 도감 button that opens the dialog", () => {
  const screen = lobby("", vi.fn());
  document.body.append(screen);
  const button = screen.querySelector<HTMLButtonElement>(".home-tools [data-open-codex]")!;
  expect(button.getAttribute("aria-label")).toBe("도감");
  button.click();
  expect(selectedTab()).toBe("역 일람");
});

test("stats tab links to the profile screen instead of local stats", async () => {
  vi.stubGlobal("fetch", vi.fn(async () => new Response(null, { status: 401 })));
  openCodex("stats");
  const button = document.querySelector<HTMLButtonElement>("[data-open-profile]")!;
  expect(button.textContent).toBe("프로필에서 전적 보기");
  button.click();
  expect(document.querySelector(".profile-screen")).not.toBeNull();
  expect(document.querySelector(".codex-tab")).toBeNull();
  vi.unstubAllGlobals();
});
