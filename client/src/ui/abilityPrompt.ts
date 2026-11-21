import type { Action } from "../protocol/Action";
import type { AbilityPrompt } from "../protocol/AbilityPrompt";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { PlayerView } from "../protocol/PlayerView";
import type { PromptKind } from "../protocol/PromptKind";
import type { Seat } from "../protocol/Seat";
import type { TileId } from "../protocol/TileId";
import { tileFace, tileKind, tileLabel } from "../tiles";

interface Ctx {
  view: PlayerView;
  section: HTMLElement;
  send: (msg: ClientMsg) => boolean;
  pending: boolean;
  sent: boolean;
}

const SEAT_COUNT = 4;
const KIND_COUNT = 34;

const TITLES: Record<PromptKind, string> = {
  wall_choice: "다음 쯔모로 가져올 패를 고르세요",
  rinyua_designate: "일발 쯔모로 지정할 패를 고르세요",
  shady_dora: "나만의 도라로 삼을 패를 고르세요",
  vivi_swap: "왕패를 확인했습니다",
  cycle: "패산을 돌릴 수 있습니다",
  baron_disguise: "상대에게 보일 패를 고르세요",
  shady_hide: "버림패를 숨길 상대를 고르세요",
  shady_seal: "봉인할 상대를 고르세요",
  river_exchange: "상대 버림패와 내 손패를 바꿉니다",
  riichi_ability: "능력을 쓰며 리치합니다",
};

/** Deep equality for the plain JSON-like values that make up an Action. */
function same(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (Array.isArray(a) && Array.isArray(b)) {
    return a.length === b.length && a.every((item, i) => same(item, b[i]));
  }
  if (a && b && typeof a === "object" && typeof b === "object") {
    const left = a as Record<string, unknown>;
    const right = b as Record<string, unknown>;
    const keys = Object.keys(left);
    return keys.length === Object.keys(right).length
      && keys.every(key => same(left[key], right[key]));
  }
  return false;
}

/** Returns the legal action equal to `candidate`, so only server-listed actions are ever sent. */
function findLegal(ctx: Ctx, candidate: Action): Action | undefined {
  return ctx.view.legal_actions.find(action => same(action, candidate));
}

function group(className: string, children: Array<Node | null>): HTMLElement {
  const node = document.createElement("div");
  node.className = className;
  node.append(...children.filter((child): child is Node => child !== null));
  return node;
}

function captionNode(text: string): HTMLElement {
  const node = document.createElement("p");
  node.className = "prompt-caption";
  node.textContent = text;
  return node;
}

function submit(ctx: Ctx, action: Action): void {
  if (ctx.sent || ctx.pending) return;
  if (!ctx.send({ type: "act", action })) return;
  ctx.sent = true;
  ctx.section.querySelectorAll("button").forEach(control => { control.disabled = true; });
}

function button(ctx: Ctx, label: string, onClick: () => void): HTMLButtonElement {
  const control = document.createElement("button");
  control.type = "button";
  control.textContent = label;
  control.disabled = ctx.pending;
  control.addEventListener("click", () => {
    if (!ctx.sent && !ctx.pending) onClick();
  });
  return control;
}

function actionButton(ctx: Ctx, label: string, candidate: Action): HTMLButtonElement | null {
  const action = findLegal(ctx, candidate);
  return action ? button(ctx, label, () => submit(ctx, action)) : null;
}

/** Optional prompts the player closed: not shown again in the same hand (public-test request). */
const muted = new Set<string>();

function muteKey(view: PlayerView): string {
  return `${view.round[0]}-${view.round[1]}-${view.honba}-${view.prompt?.kind ?? ""}`;
}

function dismissButton(ctx: Ctx): HTMLButtonElement {
  return button(ctx, "이번 국은 그만", () => {
    muted.add(muteKey(ctx.view));
    ctx.section.remove();
  });
}

function tileButton(ctx: Ctx, id: TileId, onClick: () => void): HTMLButtonElement {
  const control = button(ctx, "", onClick);
  control.classList.add("prompt-tile");
  control.dataset.tile = String(id);
  control.setAttribute("aria-label", tileLabel(tileKind(id)));
  control.append(tileFace(id));
  return control;
}

function tilePick(ctx: Ctx, tiles: TileId[]): void {
  const choices = tiles.map((id, index) => {
    const action = findLegal(ctx, { UseAbility: { target: null, choice: index } });
    return action ? tileButton(ctx, id, () => submit(ctx, action)) : null;
  });
  ctx.section.append(group("prompt-choices", choices));
}

function viviSwap(ctx: Ctx, tiles: TileId[]): void {
  const captions = ["현재 도라 표시패", "왕패의 한 장"];
  const slots = tiles.map((id, index) => {
    const slot = document.createElement("figure");
    slot.className = "prompt-slot";
    const label = document.createElement("figcaption");
    label.textContent = captions[index] ?? "";
    slot.append(tileFace(id), label);
    return slot;
  });
  ctx.section.append(
    group("prompt-slots", slots),
    group("prompt-choices", [
      actionButton(ctx, "교체", { UseAbility: { target: null, choice: 1 } }),
      dismissButton(ctx),
    ]),
  );
}

function cycle(ctx: Ctx): void {
  ctx.section.append(group("prompt-choices", [
    actionButton(ctx, "패산 맨 앞 패를 맨 뒤로", { UseAbility: { target: null, choice: 0 } }),
    dismissButton(ctx),
  ]));
}

function baronDisguise(ctx: Ctx, tiles: TileId[]): void {
  if (tiles.length > 0) ctx.section.append(group("prompt-slots", [tileFace(tiles[0])]));
  const kinds = Array.from({ length: KIND_COUNT }, (_, kind) => {
    const control = actionButton(ctx, tileLabel(kind), { UseAbility: { target: null, choice: kind } });
    if (control) control.dataset.kind = String(kind);
    return control;
  });
  ctx.section.append(group("prompt-choices", kinds));
}

function seatPick(ctx: Ctx): void {
  const seats = Array.from({ length: SEAT_COUNT }, (_, seat) =>
    actionButton(ctx, `${seat + 1}번 자리`, { UseAbility: { target: seat, choice: null } }));
  ctx.section.append(group("prompt-choices", seats));
}

function riverExchange(ctx: Ctx): void {
  const exchanges = ctx.view.legal_actions.flatMap(action =>
    typeof action !== "string" && "RiverExchange" in action ? [action.RiverExchange] : []);
  const body = group("prompt-body", []);
  let chosen: { from: Seat; take: TileId } | null = null;

  const renderStepOne = (): HTMLElement => {
    const step = group("prompt-step", []);
    step.dataset.step = "1";
    for (let seat = 0; seat < SEAT_COUNT; seat++) {
      const takes = [...new Set(exchanges.filter(e => e.from === seat).map(e => e.take))];
      if (takes.length === 0) continue;
      const tiles = takes.map(take => {
        const control = tileButton(ctx, take, () => {
          chosen = { from: seat, take };
          render();
        });
        control.classList.toggle("is-chosen", chosen?.from === seat && chosen.take === take);
        return control;
      });
      step.append(captionNode(`${seat + 1}번 자리의 버림패`), group("prompt-choices", tiles));
    }
    return step;
  };

  const renderStepTwo = (from: Seat, take: TileId): HTMLElement => {
    const gives = [...new Set(exchanges
      .filter(e => e.from === from && e.take === take)
      .map(e => e.give))];
    const step = group("prompt-step", [captionNode("내놓을 손패")]);
    step.dataset.step = "2";
    const tiles = gives.map(give => {
      const action = findLegal(ctx, { RiverExchange: { from, take, give } });
      return action ? tileButton(ctx, give, () => submit(ctx, action)) : null;
    });
    step.append(group("prompt-choices", tiles));
    return step;
  };

  const render = (): void => {
    const picked = chosen;
    body.replaceChildren(
      renderStepOne(),
      ...(picked ? [renderStepTwo(picked.from, picked.take)] : []),
    );
  };

  ctx.section.append(body, group("prompt-choices", [dismissButton(ctx)]));
  render();
}

function riichiAbility(ctx: Ctx): void {
  const tiles = ctx.view.legal_actions.flatMap(action =>
    typeof action !== "string" && "RiichiAbility" in action ? [action.RiichiAbility] : []);
  const buttons = tiles.map(id => {
    const action = findLegal(ctx, { RiichiAbility: id });
    return action ? tileButton(ctx, id, () => submit(ctx, action)) : null;
  });
  ctx.section.append(captionNode("버릴 패를 고르면 리치와 능력이 함께 쓰입니다"), group("prompt-choices", buttons), group("prompt-choices", [dismissButton(ctx)]));
}

/** Builds the ability-choice panel for `view.prompt`, or null when there is no prompt. */
export function abilityPrompt(
  view: PlayerView,
  pending: boolean,
  send: (msg: ClientMsg) => boolean,
): HTMLElement | null {
  const prompt = view.prompt;
  if (!prompt) return null;
  if (muted.has(muteKey(view))) return null;

  const section = document.createElement("section");
  section.className = "ability-prompt";
  section.dataset.kind = prompt.kind;
  section.setAttribute("aria-label", "능력 선택");
  const title = document.createElement("h3");
  title.textContent = TITLES[prompt.kind];
  section.append(title);

  const ctx: Ctx = { view, section, send, pending, sent: false };
  switch (prompt.kind) {
    case "wall_choice":
    case "rinyua_designate":
    case "shady_dora":
      tilePick(ctx, prompt.tiles);
      break;
    case "vivi_swap":
      viviSwap(ctx, prompt.tiles);
      break;
    case "cycle":
      cycle(ctx);
      break;
    case "baron_disguise":
      baronDisguise(ctx, prompt.tiles);
      break;
    case "shady_hide":
    case "shady_seal":
      seatPick(ctx);
      break;
    case "river_exchange":
      riverExchange(ctx);
      break;
    case "riichi_ability":
      riichiAbility(ctx);
      break;
  }
  return section;
}
