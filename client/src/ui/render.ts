import { FAN_NOTICE } from "../notice";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { AppState } from "../state";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import { tableScreen } from "./table";
import { gameOver, handOverlay } from "./result";

export function render(
  state: AppState, root: HTMLElement, send: (msg: ClientMsg) => boolean,
  version: string, back: () => void, practice?: (msg: ClientMsg) => void,
): void {
  const main = document.createElement("main");
  if (state.screen === "lobby") {
    main.append(lobby(state.nickname, send, practice ?? send));
  } else if (state.screen === "room" && state.room) {
    main.append(roomScreen(state.room, state.seat, send));
  } else if (state.screen === "table" && state.view) {
    main.className = "table-main";
    main.append(tableScreen(state.view, state, send));
  } else if (state.screen === "gameover" && state.game) {
    main.append(gameOver(state, state.game, back));
  } else {
    main.textContent = "대국에 연결하는 중…";
  }
  const footer = document.createElement("footer");
  footer.textContent = `${FAN_NOTICE} · 엔진 버전 ${version}`;
  root.replaceChildren(main, footer);
  if (state.handResult) {
    const overlay = handOverlay(state.handResult, state, () => send({ type: "next_round" }));
    main.inert = true;
    root.append(overlay);
    overlay.querySelector("button")!.focus({ preventScroll: true });
  }
}
