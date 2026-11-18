import init, { engine_version } from "./wasm/engine_wasm.js";
import { Net, savedSession } from "./net";
import { initialState, reduce, verifyReveal } from "./state";
import type { AppState } from "./state";
import { showToast } from "./toast";
import { render } from "./ui/render";
import type { ClientMsg } from "./protocol/ClientMsg";
import "./style.css";

await init();
const app = document.querySelector<HTMLDivElement>("#app")!;
const saved = savedSession();
let state: AppState = { ...initialState, seat: saved?.seat, token: saved?.token };
let incoming = Promise.resolve();
const net = new Net(msg => {
  incoming = incoming.then(async () => {
    const previousError = state.error;
    state = msg.type === "wall_reveal" ? await verifyReveal(state, msg) : reduce(state, msg);
    if (state.error && (msg.type === "error" || state.error !== previousError)) showToast(state.error);
    if (["joined", "room", "started", "update", "game_over"].includes(msg.type)
      || (msg.type === "error" && state.screen === "table")) draw();
  });
});
function send(msg: ClientMsg): boolean {
  if (msg.type === "act" && state.pending) return false;
  if (!net.send(msg)) {
    showToast("서버에 연결하는 중입니다. 잠시 후 다시 시도해 주세요.");
    return false;
  }
  if (msg.type === "act") state = { ...state, pending: true };
  return true;
}
function draw(): void {
  const snapshot = state.view;
  render(state, app, msg => (msg.type !== "act" || snapshot === state.view) && send(msg), engine_version());
}
draw();
const url = new URL("/ws", location.href);
url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
net.connect(url.href);
