import type { Action } from "../protocol/Action";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { PlayerView } from "../protocol/PlayerView";
import { isRed, tileFace, tileKind, tileLabel } from "../tiles";
import type { QuickSettings } from "./settings";
import { SP_MAX } from "./hud3d";

/** Active ability shown on the button. Absent when this seat has no apostle. */
export type AbilityPrompt = { name: string; effect: string; trigger: string };

type UseAction = Extract<Action, { UseAbility: unknown }>;
type Picker = "ability" | "riichi" | "Chi" | "Pon" | "Kan";

/** Survives the table DOM being rebuilt on every server update. */
let picker: Picker | null = null;

export function closeActionPicker(): void {
  picker = null;
}

/** Why an active ability cannot be used, or null when it is legal or not player-activated. */
export function abilityBlockReason(view: PlayerView, ability: AbilityPrompt | undefined): string | null {
  if (!ability) return null;
  const active = ability.trigger.includes("임의") || ability.trigger.includes("내 차례");
  if (!active) return null;
  if (view.legal_actions.some(action => typeof action === "object" && action !== null && "UseAbility" in action)) {
    return null;
  }
  const uses = view.uses_left[view.seat];
  if (uses === 0) return "남은 횟수가 없습니다";
  if (view.sp[view.seat] < SP_MAX) return "SP가 부족합니다";
  return "지금은 사용할 수 없습니다";
}

function tileName(id: number): string {
  return `${isRed(id) ? "적" : ""}${tileLabel(tileKind(id))}`;
}

function callTiles(action: Action): { prefix: string; ids: number[] } | null {
  if (typeof action !== "object" || action === null) return null;
  if ("Chi" in action) return { prefix: "치", ids: action.Chi };
  if ("Pon" in action) return { prefix: "퐁", ids: action.Pon };
  if ("Ankan" in action) {
    // Ankan carries a TileKind (0..33); prefer the actual matching tile IDs from hand if needed, or kind * 4.
    const id = action.Ankan * 4;
    return { prefix: "안깡", ids: [id, id + 1, id + 2, id + 3] };
  }
  if ("Kakan" in action) return { prefix: "가깡", ids: [action.Kakan] };
  return null;
}

function actionLabel(action: Action): string {
  if (typeof action === "string") {
    return { Tsumo: "쯔모", Ron: "론", Pass: "취소", Daiminkan: "대명깡" }[action];
  }
  if ("UseAbility" in action) {
    const { target, choice } = action.UseAbility;
    if (target !== null) return `능력 → ${target + 1}번`;
    if (choice !== null) return `능력 · 패 ${choice + 1}`;
    return "능력 발동";
  }
  if ("Chi" in action) return `치 · ${action.Chi.map(tileName).join(" ")}`;
  if ("Pon" in action) return `퐁 · ${action.Pon.map(tileName).join(" ")}`;
  if ("Ankan" in action) return `안깡 · ${tileLabel(action.Ankan)}`;
  if ("Kakan" in action) return `가깡 · ${tileName(action.Kakan)}`;
  return "";
}

function isUse(action: Action): action is UseAction {
  return typeof action === "object" && action !== null && "UseAbility" in action;
}

/** Tiles a choice index points at: the offered wall, otherwise this seat's live river. */
export function abilityChoiceTiles(view: PlayerView, actions: UseAction[]): number[] {
  if (view.wall_choice) {
    return actions.flatMap(action => {
      const choice = action.UseAbility.choice;
      const id = choice === null ? undefined : view.wall_choice?.[choice];
      return id === undefined ? [] : [id];
    });
  }
  const river = view.rivers[view.seat].filter(tile => tile.called_by === null);
  return actions.flatMap(action => {
    const choice = action.UseAbility.choice;
    const id = choice === null ? undefined : river[choice]?.tile;
    return id === undefined ? [] : [id];
  });
}

function abilityChoiceLabel(view: PlayerView, action: UseAction, effect: string): string {
  const { target, choice } = action.UseAbility;
  if (choice !== null && view.wall_choice?.[choice] !== undefined) {
    return tileLabel(tileKind(view.wall_choice[choice]));
  }
  if (choice !== null && !view.wall_choice) {
    const river = view.rivers[view.seat].filter(tile => tile.called_by === null);
    const id = river[choice]?.tile;
    if (id !== undefined) {
      const name = tileLabel(tileKind(id));
      return effect.includes("지우") || effect.includes("지움") ? `${name} 지우기` : name;
    }
  }
  if (target !== null) return `${target + 1}번 자리`;
  return "능력 발동";
}

export function ownActions(
  view: PlayerView,
  pending: boolean,
  send: (msg: ClientMsg) => boolean,
  melds: HTMLElement[],
  onPreview: (kind: number | null, tiles?: number[] | null) => void = () => undefined,
  ability?: AbilityPrompt,
  settings?: QuickSettings,
  handOrder = () => [...view.my_hand].sort((a, b) => a - b),
  /** Tiles whose discard leaves the hand tenpai; marked with a small dot (riichi support). */
  tenpaiMarks: ReadonlySet<number> = new Set(),
  /** Riichi preview for a tile: waits after discarding it and the furiten risk. */
  riichiInfo?: (tile: number) => { waits: number[]; furiten: boolean; shanten?: number },
  previousHand?: Element | null,
) {
  const section = document.createElement("section");
  section.className = "own-actions";
  const hand = document.createElement("div");
  hand.className = "own-hand";
  hand.setAttribute("role", "list");
  hand.setAttribute("aria-label", "내 손패");
  const bar = document.createElement("div");
  bar.className = "action-bar";
  bar.setAttribute("aria-label", "가능한 행동");
  /** Active-ability button, drawn left of the hand (plan 20 task 3); not part of the action bar. */
  const abilitySlot = document.createElement("div");
  abilitySlot.className = "ability-slot";
  section.append(hand, bar, abilitySlot);

  const legal = view.legal_actions;
  let chosen: number | null = null;
  const riverCount = document.createElement("output");
  riverCount.className = "river-count";
  section.append(riverCount);
  const inspect = (id: number, control: HTMLButtonElement) => {
    const kind = tileKind(id);
    const visible = view.rivers.flat().filter(tile =>
      tile.called_by === null && !tile.face_down && tileKind(tile.tile) === kind);
    riverCount.textContent = `${tileLabel(kind)} · 강 ${visible.length}장`;
    for (const button of hand.querySelectorAll("[data-inspect]")) {
      button.setAttribute("aria-pressed", String(button === control));
    }
    const row = control.closest<HTMLElement>(".hand-row");
    if (row) {
      row.append(riverCount);
      const bounds = row.getBoundingClientRect();
      const tile = control.getBoundingClientRect();
      const width = riverCount.offsetWidth;
      const ideal = tile.left + (tile.width - width) / 2;
      const bubble = riverCount.getBoundingClientRect();
      const blocked = Array.from(section.querySelectorAll(".seat-card.me, .turn-status, .action-bar button, .ability-slot button"))
        .map(node => node.getBoundingClientRect())
        .filter(rect => rect.width && rect.bottom > bubble.top && rect.top < bubble.bottom);
      const candidates = [ideal, ...blocked.flatMap(rect => [rect.left - width - 4, rect.right + 4])]
        .map(x => Math.max(bounds.left, Math.min(x, bounds.right - width)))
        .filter(x => blocked.every(rect => x + width <= rect.left || x >= rect.right))
        .sort((a, b) => Math.abs(a - ideal) - Math.abs(b - ideal));
      if (candidates.length) {
        riverCount.style.left = `${candidates[0] - bounds.left}px`;
      } else {
        section.querySelector(".turn-status")?.prepend(riverCount);
      }
    }
    onPreview(null, visible.map(tile => tile.tile));
  };
  // Inspect-only tiles have no per-view listeners. Always read the current river.
  hand.addEventListener("click", event => {
    const control = event.target instanceof Element && event.target.closest<HTMLButtonElement>("button[data-inspect]");
    if (control && hand.contains(control)) inspect(Number(control.dataset.tile), control);
  });
  const abilities = () => view.legal_actions.filter(isUse);
  const callOptions = (key: "Chi" | "Pon" | "Kan"): Action[] => {
    if (key === "Pon") return view.legal_actions.filter(action => typeof action === "object" && "Pon" in action);
    if (key === "Chi") return view.legal_actions.filter(action => typeof action === "object" && "Chi" in action);
    return view.legal_actions.filter(action => action === "Daiminkan" ||
      (typeof action === "object" && ("Ankan" in action || "Kakan" in action)));
  };
  if (picker === "ability" && abilities().length === 0) picker = null;
  if (picker === "riichi" && !view.legal_actions.some(action => typeof action === "object" && "Riichi" in action)) picker = null;
  if (picker === "Chi" || picker === "Pon" || picker === "Kan") {
    if (callOptions(picker).length === 0) picker = null;
  }

  const submit = (action: Action) => {
    if (!pending && send({ type: "act", action })) {
      pending = true;
      picker = null;
      onPreview(null, null);
      section.querySelectorAll("button").forEach(button => { button.disabled = true; });
    }
  };
  const button = (key: string, label: string, onClick: () => void): HTMLButtonElement => {
    const control = document.createElement("button");
    control.type = "button";
    control.dataset.action = key;
    control.textContent = label;
    control.disabled = pending;
    control.addEventListener("click", () => { if (!pending && section.contains(control)) onClick(); });
    return control;
  };

  /** Riichi confirm panel in the action bar: the tile, its waits and a furiten warning. */
  const confirmRiichi = (id: number, action: Action) => {
    const info = riichiInfo!(id);
    bar.replaceChildren();
    const panel = document.createElement("div");
    panel.className = "riichi-confirm";
    panel.setAttribute("role", "alertdialog");
    panel.setAttribute("aria-label", "리치 확인");
    const line = document.createElement("p");
    line.append(tileFace(id), ` ${tileLabel(tileKind(id))} 버리고 리치 · 대기 `);
    for (const kind of info.waits) line.append(tileFace(kind * 4));
    if (!info.waits.length) line.append("없음");
    panel.append(line);
    if (info.furiten) {
      const warn = document.createElement("p");
      warn.className = "riichi-furiten";
      warn.textContent = "후리텐 주의: 대기패를 이미 버렸습니다. 리치 후에는 론을 할 수 없습니다.";
      panel.append(warn);
    }
    const ok = button("RiichiConfirm", "리치", () => submit(action));
    const cancel = button("Cancel", "취소", () => {
      picker = null;
      chosen = null;
      render();
    });
    panel.append(ok, cancel);
    bar.append(panel);
    ok.focus({ preventScroll: true });
  };

  const render = () => {
    const choosing = picker === "riichi" || picker === "ability" || picker === "Chi" || picker === "Pon" || picker === "Kan";
    const tileActions = new Map<number, Action>();
    for (const action of legal) {
      if (typeof action === "string") continue;
      if (picker === "riichi" && "Riichi" in action) tileActions.set(action.Riichi, action);
      if (!choosing && "Discard" in action) tileActions.set(action.Discard, action);
    }
    const focusedTile = hand.contains(document.activeElement)
      ? (document.activeElement as HTMLElement).dataset.tile
      : undefined;
    const concealed = handOrder();
    const ids = view.my_draw === null ? concealed : [...concealed, view.my_draw];
    const inspectOnly = !choosing && !pending && !tileActions.size;
    const old = inspectOnly && previousHand ? Array.from(previousHand.children) : [];
    previousHand = null;
    hand.replaceChildren(...ids.map((id, index) => {
      const prior = old[index];
      if (prior instanceof HTMLButtonElement && prior.hasAttribute("data-inspect")
          && prior.dataset.tile === String(id) && prior.classList.contains("drawn-tile") === (id === view.my_draw)
          && prior.classList.contains("tenpai-discard") === tenpaiMarks.has(id)) {
        prior.setAttribute("aria-pressed", "false");
        return prior;
      }
      const face = tileFace(id);
      const action = tileActions.get(id);
      const control = document.createElement(action || inspectOnly ? "button" : "span");
      control.className = "hand-tile";
      control.setAttribute("role", "listitem");
      const spoken = face.getAttribute("aria-label") ?? tileLabel(tileKind(id));
      control.setAttribute("aria-label", spoken);
      if (id === view.my_draw) control.classList.add("drawn-tile");
      if (tenpaiMarks.has(id)) {
        control.classList.add("tenpai-discard");
        control.title = "버리면 텐파이";
      }
      if (id === chosen) control.classList.add("is-chosen");
      control.dataset.tile = String(id);
      control.append(face);
      if (control instanceof HTMLButtonElement && action) {
        control.type = "button";
        control.disabled = pending;
        let touchStart: { id: number; y: number } | null = null;
        control.addEventListener("touchstart", event => {
          const touch = event.touches.length === 1 ? event.touches[0] : undefined;
          touchStart = touch ? { id: touch.identifier, y: touch.clientY } : null;
        }, { passive: true });
        control.addEventListener("touchcancel", () => { touchStart = null; });
        control.addEventListener("touchend", event => {
          const touch = Array.from(event.changedTouches).find(t => t.identifier === touchStart?.id);
          const movedUp = touchStart && touch && touchStart.y - touch.clientY >= 32;
          touchStart = null;
          if (movedUp && chosen === id && !pending && hand.contains(control)) {
            event.preventDefault();
            control.click();
          }
        });
        control.addEventListener("click", () => {
          if (!hand.contains(control) || pending) return;
          if (!settings?.oneTapDiscard && chosen !== id) {
            chosen = id;
            inspect(id, control);
            render();
            return;
          }
          onPreview(null, null);
          if (typeof action === "object" && "Riichi" in action && settings?.riichiConfirm && riichiInfo) {
            confirmRiichi(id, action);
            return;
          }
          submit(action);
        });
      } else if (control instanceof HTMLButtonElement && inspectOnly) {
        control.type = "button";
        control.dataset.inspect = "";
        control.setAttribute("aria-pressed", "false");
        control.setAttribute("role", "button");
        control.setAttribute("aria-label", `${spoken} 강에 있는 장수 확인`);
      } else {
        control.setAttribute("aria-disabled", "true");
      }
      return control;
    }), ...melds);
    if (focusedTile !== undefined) {
      hand.querySelector<HTMLButtonElement>(`button[data-tile="${focusedTile}"]`)?.focus({ preventScroll: true });
    }
    bar.replaceChildren();
    abilitySlot.replaceChildren();
    const uses = abilities();
    if (picker === "ability" || picker === "riichi" || picker === "Chi" || picker === "Pon" || picker === "Kan") {
      const options = picker === "ability" ? uses
        : picker === "riichi" ? []
        : callOptions(picker);
      if (picker === "riichi") bar.append("리치할 패를 선택하세요.");
      for (const action of options) {
        const label = isUse(action) ? abilityChoiceLabel(view, action, ability?.effect ?? "") : actionLabel(action);
        const choice = button("choice", label, () => submit(action));
        const call = !isUse(action) ? callTiles(action) : null;
        if (call) {
          choice.classList.add("action-choice-tiles");
          choice.setAttribute("aria-label", label);
          const prefix = document.createElement("span");
          prefix.textContent = call.prefix;
          choice.replaceChildren(
            prefix,
            ...call.ids.map(id => {
              const face = tileFace(id);
              if (isRed(id)) face.classList.add("is-red");
              return face;
            }),
          );
        }
        choice.dataset.choice = "";
        bar.append(choice);
      }
      bar.append(button("Cancel", "취소", () => {
        picker = null;
        chosen = null;
        onPreview(null, null);
        render();
      }));
      if (picker === "ability") onPreview(null, abilityChoiceTiles(view, uses));
      return;
    }

    if (chosen !== null && riichiInfo) {
      const info = riichiInfo(chosen);
      if (info.shanten !== undefined || info.waits.length) {
        const preview = document.createElement("span");
        preview.className = "discard-preview";
        preview.setAttribute("role", "status");
        const detail: string[] = [];
        if (info.shanten !== undefined) detail.push(`${info.shanten}샹텐`);
        if (info.waits.length) detail.push(`대기: ${info.waits.map(tileLabel).join(" · ")}`);
        if (info.furiten) detail.push("후리텐");
        preview.textContent = `버리면 ${detail.join(" · ")}`;
        bar.append(preview);
      }
    }

    const needsPick = uses.length > 1 || uses.some(action =>
      action.UseAbility.target !== null || action.UseAbility.choice !== null);
    const blocked = abilityBlockReason(view, ability);
    if (uses.length > 0) {
      const label = ability?.name || "능력";
      abilitySlot.append(button("UseAbility", label, () => {
        if (!needsPick && uses.length === 1) submit(uses[0]);
        else { picker = "ability"; render(); }
      }));
    } else if (blocked) {
      const disabled = button("UseAbility", ability?.name || "능력", () => undefined);
      disabled.disabled = true;
      disabled.title = blocked;
      abilitySlot.append(disabled);
    }
    for (const [action, label] of [["Tsumo", "쯔모"], ["Ron", "론"]] as const) {
      if (legal.includes(action)) bar.append(button(action, label, () => submit(action)));
    }
    if (legal.some(action => typeof action === "object" && "Riichi" in action)) {
      bar.append(button("Riichi", "리치", () => { picker = "riichi"; render(); }));
    }
    const groups = [
      ["Pon", "퐁", legal.filter(action => typeof action === "object" && "Pon" in action)],
      ["Chi", "치", legal.filter(action => typeof action === "object" && "Chi" in action)],
      ["Kan", "깡", legal.filter(action => action === "Daiminkan" ||
        (typeof action === "object" && ("Ankan" in action || "Kakan" in action)))],
    ] as const;
    for (const [key, label, options] of groups) {
      if (options.length) bar.append(button(key, label, () => {
        if (options.length === 1 && key !== "Kan") submit(options[0]);
        else { picker = key; render(); }
      }));
    }
    if (legal.includes("Pass")) bar.append(button("Pass", "취소", () => submit("Pass")));
    markDefault(focusedTile === undefined);
  };

  /** Default call: Ron/Tsumo, else the first call (Pon/Chi/Kan), else Riichi. Pass is never the default. */
  const markDefault = (mayFocus: boolean) => {
    const calls = Array.from(bar.querySelectorAll<HTMLButtonElement>("button[data-action]"))
      .filter(control => control.dataset.action !== "Pass");
    const rank = ["Ron", "Tsumo"];
    const target = calls.find(control => rank.includes(control.dataset.action ?? ""))
      ?? calls.find(control => ["Pon", "Chi", "Kan"].includes(control.dataset.action ?? ""))
      ?? calls.find(control => control.dataset.action === "Riichi");
    if (!target) return;
    target.classList.add("is-default");
    if (!mayFocus || target.disabled) return;
    // The table DOM is usually attached right after this render, so focus once it is connected.
    const focus = () => {
      if (target.isConnected && !hand.contains(document.activeElement)) target.focus({ preventScroll: true });
    };
    if (target.isConnected) focus(); else queueMicrotask(focus);
  };
  render();
  return Object.assign(section, { refresh: render });
}
