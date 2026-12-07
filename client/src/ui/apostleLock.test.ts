import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { setAccount } from "../account";
import { setProgress } from "../progression";
import type { ApostleInfo } from "../protocol/ApostleInfo";
import { apostlePicker, unlockHint } from "./apostle";

const info = (name: string, starter: boolean): ApostleInfo => ({
  name, race: "유령", personality: "cool", eldain: false, starter,
  ability_name: `${name} 능력`, trigger: "임의", limit: "2", effect: "효과", kind: "후리텐",
});
// Both names have portraits in the manifest, so the picker lists them.
const catalog = [info("가비아", false), info("클로에", true)];

beforeEach(() => localStorage.clear());
afterEach(() => {
  setAccount(null);
  setProgress(null);
  document.body.replaceChildren();
  localStorage.clear();
});

const names = (picker: HTMLElement) =>
  [...picker.querySelectorAll<HTMLElement>(".apostle-grid [data-apostle]")].map(el => el.dataset.apostle);

test("guests see locked apostles after starters, greyed and unselectable", () => {
  const choose = vi.fn();
  const picker = apostlePicker(catalog, choose);
  document.body.append(picker);
  expect(names(picker)).toEqual(["클로에", "가비아"]);
  expect(picker.querySelector(".apostle-count")!.textContent).toBe("보유 1 / 전체 2");
  const locked = picker.querySelector<HTMLButtonElement>('[data-apostle="가비아"]')!;
  expect(locked.classList.contains("locked")).toBe(true);
  locked.click();
  const select = picker.querySelector<HTMLButtonElement>("[data-select-apostle]")!;
  expect(select.textContent).toBe("잠김");
  expect(select.disabled).toBe(true);
  expect(picker.querySelector(".apostle-unlock-hint")!.textContent).toBe("로그인하면 해금할 수 있어요");
  select.click();
  expect(choose).not.toHaveBeenCalled();
});

test("the owned-only toggle hides locked apostles and is remembered", () => {
  let picker = apostlePicker(catalog, vi.fn());
  picker.querySelector<HTMLButtonElement>(".owned-toggle")!.click();
  expect(names(picker)).toEqual(["클로에"]);
  expect(localStorage.getItem("trickcal.apostle.ownedOnly.v1")).toBe("1");
  picker = apostlePicker(catalog, vi.fn());
  expect(names(picker)).toEqual(["클로에"]);
  expect(picker.querySelector(".owned-toggle")!.getAttribute("aria-pressed")).toBe("true");
});

test("an unlocked apostle is owned for a logged-in account", () => {
  setAccount({ nickname: "a" } as never);
  setProgress({ unlocked_apostles: ["가비아"], quests: [] } as never);
  const picker = apostlePicker(catalog, vi.fn());
  expect(picker.querySelector(".apostle-count")!.textContent).toBe("보유 2 / 전체 2");
  expect(picker.querySelector(".locked")).toBeNull();
});

test("logged-in unlock hint uses the quest condition when known", () => {
  setAccount({ nickname: "a" } as never);
  expect(unlockHint(catalog[0])).toBe("대국·퀘스트로 해금");
  setProgress({
    unlocked_apostles: [],
    quests: [{ apostle: "가비아", description: "쯔모 화료 1회", count: 0, target: 1, sticker_price: 30 }],
  } as never);
  expect(unlockHint(catalog[0])).toBe("쯔모 화료 1회 (0/1) 또는 스티커 30개");
});
