import { FAN_NOTICE } from "../notice";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { AppState } from "../state";
import { lobby } from "./lobby";
import { roomScreen } from "./room";
import { tableScreen } from "./table";

export function render(state: AppState, root: HTMLElement, send: (msg: ClientMsg) => boolean, version: string): void {
  const main = document.createElement("main");
  if (state.screen === "lobby") {
    main.append(lobby(state.nickname, send));
  } else if (state.screen === "room" && state.room) {
    main.append(roomScreen(state.room, state.seat, send));
  } else if (state.screen === "table" && state.view) {
    main.className = "table-main";
    main.append(tableScreen(state.view, state, send));
  } else {
    main.textContent = "대국에 연결하는 중…";
  }
  const footer = document.createElement("footer");
  footer.textContent = `${FAN_NOTICE} · 엔진 버전 ${version}`;
  root.replaceChildren(main, footer);
}
