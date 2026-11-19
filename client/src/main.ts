import init, { engine_version } from "./wasm/engine_wasm.js";
import { Net, savedSession, SESSION_KEY } from "./net";
import { initialState, reduce, verifyReveal } from "./state";
import type { AppState } from "./state";
import { showToast } from "./toast";
import { render } from "./ui/render";
import { feedStage, resetStage } from "./ui/table";
import { showNoticeModal } from "./ui/notice-modal";
import type { ClientMsg } from "./protocol/ClientMsg";
import "./style.css";

await init();
const app = document.querySelector<HTMLDivElement>("#app")!;
const saved = savedSession();
let state: AppState = { ...initialState, seat: saved?.seat, token: saved?.token };
let incoming = Promise.resolve();
let connection = 0;
let autoStart = false;
const net = new Net(msg => {
  const source = connection;
  incoming = incoming.then(async () => {
    if (source !== connection) return;
    const previousError = state.error;
    const next = msg.type === "wall_reveal" ? await verifyReveal(state, msg) : reduce(state, msg);
    if (source !== connection) return;
    state = next;
    if (msg.type === "joined" && autoStart) {
      autoStart = false;
      net.send({ type: "start_game" });
    }
    if (msg.type === "error") autoStart = false;
    if (msg.type === "update") feedStage({ view: msg.view, events: msg.events }, state);
    if (state.error && (msg.type === "error" || state.error !== previousError)) showToast(state.error);
    if (["board", "catalog", "joined", "room", "started", "update", "game_over"].includes(msg.type)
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
  if (msg.type === "next_round") {
    state = { ...state, handResult: undefined };
    draw();
  }
  return true;
}
function practice(msg: ClientMsg): void {
  autoStart = send(msg);
}
function back(): void {
  sessionStorage.removeItem(SESSION_KEY);
  connection++;
  autoStart = false;
  state = { ...initialState, nickname: state.nickname };
  resetStage();
  net.connect(url.href);
  draw();
}
function draw(): void {
  const snapshot = state.view;
  render(state, app, msg => (msg.type !== "act" || snapshot === state.view) && send(msg), engine_version(), back, practice);
}
const url = new URL("/ws", location.href);
url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
draw();
showNoticeModal();
net.connect(url.href);
