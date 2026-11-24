import { beforeEach, expect, test, vi } from "vitest";
import type { Action } from "../protocol/Action";
import type { AbilityPrompt } from "../protocol/AbilityPrompt";
import type { PlayerView } from "../protocol/PlayerView";
import type { PromptKind } from "../protocol/PromptKind";
import type { TileId } from "../protocol/TileId";
import { abilityPrompt } from "./abilityPrompt";

const fixture: Omit<PlayerView, "legal_actions" | "prompt"> = {
  seat: 2, dealer: 0, my_hand: [8, 4, 0], my_draw: 12, others_hand_sizes: [13, 13, 4, 13],
  melds: [[], [], [], []], riichi: [false, true, false, false],
  rivers: [[], [
    { tile: 44, tsumogiri: true, riichi_declare: false, called_by: null },
    { tile: 48, tsumogiri: false, riichi_declare: true, called_by: null },
    { tile: 52, tsumogiri: false, riichi_declare: false, called_by: 2 },
  ], [], []],
  scores: [25_000_000, 25_000_000, 25_000_000, 25_000_000],
  dora_indicators: [31], round: [27, 1], deposits: 0, honba: 0,
  wall_remaining: 52, wall_break: { seat: 0, stacks: 7 }, sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
};

function prompt(kind: PromptKind, tiles: TileId[] = []): AbilityPrompt {
  return { kind, tiles };
}

function mount(legal: Action[], promptValue?: AbilityPrompt, pending = false) {
  const view: PlayerView = {
    ...fixture,
    legal_actions: legal,
    ...(promptValue ? { prompt: promptValue } : {}),
  };
  const send = vi.fn(() => true);
  const panel = abilityPrompt(view, pending, send);
  if (panel) document.body.append(panel);
  return { panel: panel!, send };
}

function byText(root: ParentNode, text: string): HTMLButtonElement {
  return [...root.querySelectorAll<HTMLButtonElement>("button")].find(b => b.textContent === text)!;
}

const useAbility = (choice: number): Action => ({ UseAbility: { target: null, choice } });

beforeEach(() => {
  document.body.replaceChildren();
});

test("returns_null_without_prompt", () => {
  const view: PlayerView = { ...fixture, legal_actions: [useAbility(0)] };
  expect(abilityPrompt(view, false, vi.fn(() => true))).toBeNull();
});

test("wall_choice_one_button_per_tile_sends_once", () => {
  const { panel, send } = mount(
    [useAbility(0), useAbility(1), useAbility(2)],
    prompt("wall_choice", [4, 40, 80]),
  );
  expect(panel.querySelector("h3")?.textContent).toBe("다음 쯔모로 가져올 패를 고르세요");
  expect(panel.querySelectorAll("button[data-tile]")).toHaveLength(3);
  const second = panel.querySelector<HTMLButtonElement>('button[data-tile="40"]')!;
  second.click();
  second.click();
  panel.querySelector<HTMLButtonElement>('button[data-tile="4"]')!.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: useAbility(1) });
  expect([...panel.querySelectorAll("button")].every(b => b.disabled)).toBe(true);
});

test.each([
  ["rinyua_designate", "일발 쯔모로 지정할 패를 고르세요"],
  ["shady_dora", "나만의 도라로 삼을 패를 고르세요"],
] as const)("%s_tile_pick_sends_choice", (kind, title) => {
  const { panel, send } = mount([useAbility(0), useAbility(1)], prompt(kind, [4, 40]));
  expect(panel.querySelector("h3")?.textContent).toBe(title);
  panel.querySelector<HTMLButtonElement>('button[data-tile="40"]')!.click();
  panel.querySelector<HTMLButtonElement>('button[data-tile="40"]')!.click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: useAbility(1) });
});

test("vivi_swap_exchange_sends_choice_one", () => {
  const { panel, send } = mount([useAbility(1)], prompt("vivi_swap", [31, 100]));
  expect(panel.textContent).toContain("현재 도라 표시패");
  expect(panel.textContent).toContain("왕패의 한 장");
  byText(panel, "교체").click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: useAbility(1) });
});

test("vivi_swap_keep_removes_panel_without_send", () => {
  const { panel, send } = mount([useAbility(1)], prompt("vivi_swap", [31, 100]));
  byText(panel, "이번 국은 그만").click();
  expect(send).not.toHaveBeenCalled();
  expect(document.querySelector(".ability-prompt")).toBeNull();
});

test("cycle_moves_front_tile_or_keeps", () => {
  const { panel, send } = mount([useAbility(0)], prompt("cycle"));
  expect(panel.querySelector("h3")?.textContent).toBe("패산을 돌릴 수 있습니다");
  byText(panel, "패산 맨 앞 패를 맨 뒤로").click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: useAbility(0) });

  const kept = mount([useAbility(0)], prompt("cycle"));
  byText(kept.panel, "이번 국은 그만").click();
  expect(kept.send).not.toHaveBeenCalled();
  expect(document.querySelectorAll(".ability-prompt")).toHaveLength(1);
});

test("baron_disguise_shows_only_legal_kinds", () => {
  const { panel, send } = mount([useAbility(3), useAbility(20)], prompt("baron_disguise", [44]));
  expect(panel.querySelector(".prompt-slots .tile-face")).not.toBeNull();
  const kinds = [...panel.querySelectorAll<HTMLButtonElement>("button[data-kind]")];
  expect(kinds.map(b => b.dataset.kind)).toEqual(["3", "20"]);
  expect(kinds[0].textContent).toBe("4만");
  kinds[1].click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: useAbility(20) });
});

test.each([
  ["shady_hide", "버림패를 숨길 상대를 고르세요"],
  ["shady_seal", "봉인할 상대를 고르세요"],
] as const)("%s_targets_per_legal_action", (kind, title) => {
  const hide: Action[] = [{ UseAbility: { target: 0, choice: null } }, { UseAbility: { target: 3, choice: null } }];
  const { panel, send } = mount(hide, prompt(kind));
  expect(panel.querySelector("h3")?.textContent).toBe(title);
  expect(panel.querySelectorAll("button")).toHaveLength(2);
  byText(panel, "4번 자리").click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: hide[1] });
});

const exchanges: Action[] = [
  { RiverExchange: { from: 1, take: 8, give: 0 } },
  { RiverExchange: { from: 1, take: 8, give: 4 } },
  { RiverExchange: { from: 1, take: 12, give: 0 } },
  { RiverExchange: { from: 3, take: 44, give: 8 } },
];

test("river_exchange_two_steps_send_once", () => {
  const { panel, send } = mount(exchanges, prompt("river_exchange"));
  expect(panel.querySelector("h3")?.textContent).toBe("상대 버림패와 내 손패를 바꿉니다");
  expect(panel.textContent).toContain("2번 자리의 버림패");
  expect(panel.textContent).toContain("4번 자리의 버림패");
  expect(panel.querySelectorAll('[data-step="1"] button[data-tile]')).toHaveLength(3);

  panel.querySelector<HTMLButtonElement>('[data-step="1"] button[data-tile="8"]')!.click();
  expect(send).not.toHaveBeenCalled();
  expect(panel.querySelector('[data-step="1"] button[data-tile="8"]')?.classList.contains("is-chosen")).toBe(true);
  const gives = [...panel.querySelectorAll<HTMLButtonElement>('[data-step="2"] button[data-tile]')];
  expect(gives.map(b => b.dataset.tile)).toEqual(["0", "4"]);

  gives[1].click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: exchanges[1] });
});

test("river_exchange_retargets_step_two", () => {
  const { panel, send } = mount(exchanges, prompt("river_exchange"));
  panel.querySelector<HTMLButtonElement>('[data-step="1"] button[data-tile="12"]')!.click();
  expect([...panel.querySelectorAll('[data-step="2"] button[data-tile]')].map(b => (b as HTMLElement).dataset.tile))
    .toEqual(["0"]);
  panel.querySelector<HTMLButtonElement>('[data-step="1"] button[data-tile="44"]')!.click();
  const gives = panel.querySelectorAll<HTMLButtonElement>('[data-step="2"] button[data-tile]');
  expect(gives).toHaveLength(1);
  expect(gives[0].dataset.tile).toBe("8");
  expect(send).not.toHaveBeenCalled();
  gives[0].click();
  expect(send).toHaveBeenCalledExactlyOnceWith({ type: "act", action: exchanges[3] });
});

test("river_exchange_keep_removes_panel", () => {
  const { panel, send } = mount(exchanges, prompt("river_exchange"));
  byText(panel, "이번 국은 그만").click();
  expect(send).not.toHaveBeenCalled();
  expect(document.querySelector(".ability-prompt")).toBeNull();
});

test("pending_renders_disabled_buttons_and_ignores_clicks", () => {
  const { panel, send } = mount([useAbility(0), useAbility(1)], prompt("wall_choice", [4, 40]), true);
  const buttons = [...panel.querySelectorAll("button")];
  expect(buttons.length).toBeGreaterThan(0);
  expect(buttons.every(b => b.disabled)).toBe(true);
  buttons[0].click();
  expect(send).not.toHaveBeenCalled();
});

test("button_without_legal_action_is_absent", () => {
  const { panel } = mount([useAbility(0)], prompt("wall_choice", [4, 40]));
  expect(panel.querySelectorAll("button[data-tile]")).toHaveLength(1);
  expect(panel.querySelector('button[data-tile="40"]')).toBeNull();
});

test("3D table lets the prompt panel take clicks (own-actions ignores pointer events)", async () => {
  const { readFileSync } = await import("node:fs");
  const css = readFileSync("src/style.css", "utf8");
  expect(css).toMatch(/\.is3d \.own-actions \{[^}]*pointer-events: none/);
  expect(css).toMatch(/\.is3d \.ability-prompt \{ pointer-events: auto; \}/);
});

test("a closed optional prompt stays hidden for the rest of the hand", () => {
  // vivi_swap was closed with "이번 국은 그만" above for this same round.
  const view: PlayerView = { ...fixture, legal_actions: [useAbility(1)], prompt: prompt("vivi_swap", [31, 100]) };
  expect(abilityPrompt(view, false, vi.fn(() => true))).toBeNull();
  const nextHand: PlayerView = { ...view, honba: view.honba + 1 };
  expect(abilityPrompt(nextHand, false, vi.fn(() => true))).not.toBeNull();
});
