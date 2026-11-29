import type { ClientMsg } from "../protocol/ClientMsg";
import type { AppState } from "../state";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import { tableScreen } from "./table";
import { gameOver, handOverlay } from "./result";

export function render(
  state: AppState, root: HTMLElement, send: (msg: ClientMsg) => boolean,
  version: string, back: () => void, practice?: (msg: ClientMsg) => void, ready?: () => void,
): void {
  if (state.screen === "lobby") {
    const existing = root.querySelector<ReturnType<typeof lobby>>(".lobby");
    if (existing) {
      existing.refresh(state.board, state.catalog);
      return;
    }
  }
  const main = document.createElement("main");
  if (state.screen === "lobby") {
    const screen = lobby(state.nickname, send, practice ?? send, state.lastApostle);
    screen.refresh(state.board, state.catalog);
    main.append(screen);
  } else if (state.screen === "room" && state.room) {
    const screen = roomScreen(state.room, state.seat, send, state.catalog, back);
    const existing = root.querySelector(".room-picker .apostle-picker");
    if (existing && !state.room.locked) screen.querySelector(".room-picker")?.replaceChildren(existing);
    main.append(screen);
  } else if (state.screen === "table" && state.view) {
    main.className = "table-main";
    const screen = tableScreen(state.view, state, send);
    if (root.querySelector(".ability-codex[open]")) {
      screen.querySelector(".ability-codex")?.setAttribute("open", "");
    }
    if (ready && !state.handResult) {
      const button = document.createElement("button");
      button.type = "button";
      button.className = "reconnect-ready";
      button.textContent = "다음 국 준비";
      button.addEventListener("click", ready);
      screen.append(button);
    }
    main.append(screen);
  } else if (state.screen === "gameover" && state.game) {
    main.append(gameOver(state, state.game, back));
  } else {
    main.textContent = "대국에 연결하는 중…";
  }
  const swap = () => {
    root.replaceChildren(main);
    if (state.screen !== "table") {
      const footer = document.createElement("footer");
      footer.textContent = `엔진 버전 ${version}`;
      root.append(footer);
    }
    if (state.handResult && ready) {
      const overlay = handOverlay(state.handResult, state, ready);
      main.inert = true;
      root.append(overlay);
      overlay.querySelector("button")!.focus({ preventScroll: true });
    }
  };
  const previous = root.dataset.screen;
  root.dataset.screen = state.screen;
  const token = String(++renders);
  root.dataset.render = token;
  const canFade = typeof document.startViewTransition === "function";
  const reduced = globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches ?? false;
  if (previous && previous !== state.screen && canFade && !reduced) {
    // Fade between screens; a newer render during the fade wins (stale swaps are dropped).
    const transition = document.startViewTransition(() => { if (root.dataset.render === token) swap(); });
    // Rapid screen changes can cancel the animation before it starts.
    void transition.ready.catch(() => {});
  } else {
    swap();
  }
}

let renders = 0;
