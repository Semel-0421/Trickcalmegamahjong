import { FOOTER_EPID_NOTICE } from "../notice";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { AppState } from "../state";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import { tableScreen } from "./table";
import { gameOver, handOverlay } from "./result";

// Showing a result on the same immutable server view only changes the modal.
const boardViews = new WeakMap<HTMLElement, AppState["view"]>();

export function render(
  state: AppState, root: HTMLElement, send: (msg: ClientMsg) => boolean,
  version: string, back: () => void, practice?: (msg: ClientMsg) => void, ready?: () => void,
): void {
  const previousLobby = root.querySelector<ReturnType<typeof lobby>>(".lobby");
  if (state.screen === "lobby" && previousLobby && root.dataset.screen === "lobby") {
    previousLobby.refresh(state.board, state.catalog);
    return;
  }
  function showResult(main: HTMLElement) {
    if (state.handResult && ready) {
      const overlay = handOverlay(state.handResult, state, ready);
      main.inert = true;
      root.append(overlay);
      const button = overlay.querySelector("button")!;
      // Focus after initial layout without forcing a synchronous layout of the entire result.
      if (typeof ResizeObserver === "undefined") button.focus({ preventScroll: true });
      else {
        const observer = new ResizeObserver(() => {
          observer.disconnect();
          if (button.isConnected && document.activeElement === document.body) button.focus({ preventScroll: true });
        });
        observer.observe(button);
      }
    }
  }
  // Keep the table mounted under round results. Reconnect still needs its own ready button.
  if (state.screen === "table" && state.view && !!ready === !!state.handResult && root.dataset.screen === "table") {
    const board = root.querySelector<HTMLElement>("main.table-main");
    const previous = board?.querySelector<HTMLElement>(":scope > .table-screen.is3d");
    if (board && previous && !previous.querySelector(".reconnect-ready")) {
      root.querySelector(":scope > .result-layer")?.remove();
      if (!ready) board.inert = false;
      if (!ready || boardViews.get(board) !== state.view) {
        const next = tableScreen(state.view, state, send, previous);
        if (next !== previous) previous.replaceWith(next);
        boardViews.set(board, state.view);
      }
      showResult(board);
      root.dataset.render = String(++renders);
      return;
    }
  }
  const main = document.createElement("main");
  let reopenPicker: HTMLDialogElement | null = null;
  let pickerFocus: HTMLElement | null = null;
  if (state.screen === "room" && state.room) {
    const screen = roomScreen(state.room, state.seat, send, state.catalog, back);
    const previousPicker = root.querySelector<HTMLDialogElement>(".room-picker");
    const nextPicker = screen.querySelector<HTMLDialogElement>(".room-picker");
    const existing = previousPicker?.querySelector(".apostle-picker");
    if (existing && nextPicker) {
      const active = document.activeElement;
      if (active instanceof HTMLElement && existing.contains(active)) pickerFocus = active;
      if (previousPicker?.open) reopenPicker = nextPicker;
      nextPicker.querySelector(".apostle-picker")!.replaceWith(existing);
    }
    main.append(screen);
  } else if (state.screen === "table" && state.view) {
    main.className = "table-main";
    const screen = tableScreen(state.view, state, send);
    boardViews.set(main, state.view);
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
  } else if (state.screen !== "lobby") {
    main.textContent = "대국에 연결하는 중…";
  }
  const swap = () => {
    previousLobby?.dispose();
    // A superseded view transition must never create lobby subscriptions.
    if (state.screen === "lobby") {
      const screen = lobby(state.nickname, send, practice ?? send, state.lastApostle);
      screen.refresh(state.board, state.catalog);
      main.append(screen);
    }
    root.replaceChildren(main);
    if (reopenPicker) {
      reopenPicker.showModal();
      (pickerFocus ?? reopenPicker.querySelector<HTMLButtonElement>("[data-close-room-apostle]"))?.focus();
    }
    if (state.screen !== "table") {
      const footer = document.createElement("footer");
      footer.textContent = `엔진 버전 ${version} · ${FOOTER_EPID_NOTICE}`;
      root.append(footer);
    }
    showResult(main);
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
