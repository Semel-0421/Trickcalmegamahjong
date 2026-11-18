import type { Action } from "../protocol/Action";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { PlayerView } from "../protocol/PlayerView";
import { tileKind, tileLabel, tileSvg } from "../tiles";

function actionLabel(action: Action): string {
  if (typeof action === "string") {
    return { Tsumo: "쯔모", Ron: "론", Pass: "통과", Daiminkan: "대명깡" }[action];
  }
  if ("UseAbility" in action) {
    const { target, choice } = action.UseAbility;
    if (target !== null) return `능력 → ${target + 1}번`;
    if (choice !== null) return `능력 · 패 ${choice + 1}`;
    return "능력 발동";
  }
  if ("Chi" in action) return `치 · ${action.Chi.map(id => tileLabel(tileKind(id))).join(" ")}`;
  if ("Pon" in action) return `퐁 · ${action.Pon.map(id => tileLabel(tileKind(id))).join(" ")}`;
  if ("Ankan" in action) return `안깡 · ${tileLabel(action.Ankan)}`;
  if ("Kakan" in action) return `가깡 · ${tileLabel(tileKind(action.Kakan))}`;
  return "";
}

export function ownActions(
  view: PlayerView,
  pending: boolean,
  send: (msg: ClientMsg) => boolean,
  melds: HTMLElement[],
): HTMLElement {
  const section = document.createElement("section");
  section.className = "own-actions";
  const hand = document.createElement("div");
  hand.className = "own-hand";
  hand.setAttribute("aria-label", "내 손패");
  const bar = document.createElement("div");
  bar.className = "action-bar";
  bar.setAttribute("aria-label", "가능한 행동");
  section.append(hand, bar);

  const legal = view.legal_actions;
  const concealed = [...view.my_hand].sort((a, b) => a - b);
  const ids = view.my_draw === null ? concealed : [...concealed, view.my_draw];
  let riichi = false;
  let choices: Action[] | undefined;

  const submit = (action: Action) => {
    if (!pending && send({ type: "act", action })) {
      pending = true;
      section.querySelectorAll("button").forEach(button => { button.disabled = true; });
    }
  };
  const button = (key: string, label: string, onClick: () => void): HTMLButtonElement => {
    const control = document.createElement("button");
    control.type = "button";
    control.dataset.action = key;
    control.textContent = label;
    control.disabled = pending;
    control.addEventListener("click", () => { if (!pending && bar.contains(control)) onClick(); });
    return control;
  };

  const render = () => {
    const tileActions = new Map<number, Action>();
    for (const action of legal) {
      if (typeof action === "string") continue;
      if (riichi && "Riichi" in action) tileActions.set(action.Riichi, action);
      if (!riichi && !choices && "Discard" in action) tileActions.set(action.Discard, action);
    }
    hand.replaceChildren(...ids.map(id => {
      const face = tileSvg(id);
      const action = tileActions.get(id);
      const control = document.createElement(action ? "button" : "span");
      control.className = "hand-tile";
      if (id === view.my_draw) control.classList.add("drawn-tile");
      control.dataset.tile = String(id);
      control.append(face);
      if (control instanceof HTMLButtonElement && action) {
        control.type = "button";
        control.disabled = pending;
        control.setAttribute("aria-label", face.querySelector("title")!.textContent!);
        control.addEventListener("click", () => { if (hand.contains(control)) submit(action); });
      }
      return control;
    }), ...melds);
    bar.replaceChildren();
    if (riichi || choices) {
      if (riichi) bar.append("리치할 패를 선택하세요.");
      for (const action of choices ?? []) {
        const choice = button("choice", actionLabel(action), () => submit(action));
        choice.dataset.choice = "";
        bar.append(choice);
      }
      bar.append(button("Cancel", "취소", () => { choices = undefined; riichi = false; render(); }));
      return;
    }

    const abilities = legal.filter(
      (action): action is Extract<Action, { UseAbility: unknown }> =>
        typeof action === "object" && action !== null && "UseAbility" in action,
    );
    if (abilities.length === 1) {
      bar.append(button("UseAbility", actionLabel(abilities[0]), () => submit(abilities[0])));
    } else if (abilities.length > 1) {
      bar.append(button("UseAbility", "능력", () => { choices = abilities; render(); }));
    }
    for (const [action, label] of [["Tsumo", "쯔모"], ["Ron", "론"]] as const) {
      if (legal.includes(action)) bar.append(button(action, label, () => submit(action)));
    }
    if (legal.some(action => typeof action === "object" && "Riichi" in action)) {
      bar.append(button("Riichi", "리치", () => { riichi = true; render(); }));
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
        else { choices = options; render(); }
      }));
    }
    if (legal.includes("Pass")) bar.append(button("Pass", "통과", () => submit("Pass")));
  };
  render();
  return section;
}
