import init, { engine_version } from "./wasm/engine_wasm.js";
import { Net, savedSession, SESSION_KEY } from "./net";
import { initialState, reduce, verifyReveal } from "./state";
import type { AppState, HandResult } from "./state";
import { showToast } from "./toast";
import { passiveUpdate, scheduleDraw } from "./scheduleDraw";
import { render } from "./ui/render";
import { feedStage, resetStage } from "./ui/table";
import { showNicknameModal } from "./ui/nickname-modal";
import { loadNickname, saveNickname } from "./nickname";
import { refreshAccount } from "./account";
import { loadApostleChoice } from "./apostleChoice";
import type { ClientMsg } from "./protocol/ClientMsg";
import type { Event } from "./protocol/Event";
import { watchRotateGate } from "./rotateGate";
import { mountFullscreenToggle } from "./fullscreen";
import "@fontsource/jua/korean-400.css";
import "@fontsource/jua/latin-400.css";
import "@fontsource/gowun-dodum/korean-400.css";
import "@fontsource/gowun-dodum/latin-400.css";
import "./style.css";
import "./table-sidebar.css";
// --- BGM (dev build only, docs/plans/12_bgm-riichi-remix.md) ---
import { createBgm } from "./audio/bgm";
const bgm = createBgm();
// --- end BGM ---

try {
  localStorage.removeItem("trickcal.stats"); // Retire the browser-only records replaced by account stats.
} catch {
  // Storage may be blocked. The account features still work.
}
await init();
// Landscape lock happens inside the fullscreen toggle (browsers only allow it in fullscreen).
mountFullscreenToggle(document);
// Portrait is unsupported: the gate covers every screen on touch devices held in portrait.
const updateRotateGate = watchRotateGate();
const app = document.querySelector<HTMLDivElement>("#app")!;
const saved = savedSession();
// Optional login: a logged-in account's nickname replaces the guest one (plan 21 task 5).
const account = await refreshAccount();
let state: AppState = { ...initialState, nickname: account?.nickname ?? loadNickname() ?? "", seat: saved?.seat, token: saved?.token };
let incoming = Promise.resolve();
let connection = 0;
let autoStart = false;
/** Set when this client sent join_room: the home apostle is applied once the join lands. */
let joining = false;
let offer: { result?: HandResult } | undefined;
let readyTimer: ReturnType<typeof setTimeout> | undefined;
/** How long the hand result stays before readying by itself (public test: 4 s was too short to read). */
const RESULT_READ_MS = 15_000;
const draw = scheduleDraw(renderCurrent);
const net = new Net(msg => {
  const source = connection;
  incoming = incoming.then(async () => {
    if (source !== connection) return;
    const previous = state;
    const next = msg.type === "wall_reveal" ? await verifyReveal(state, msg) : reduce(state, msg);
    if (source !== connection) return;
    state = next;
    if (msg.type === "joined" && joining) {
      joining = false;
      const choice = loadApostleChoice();
      const known = !state.catalog.length || state.catalog.some(entry => entry.name === choice?.apostle);
      if (choice && known && !msg.room.seats[msg.seat]?.apostle) {
        send({ type: "choose_apostle", apostle: choice.apostle, personality: choice.personality });
      }
    }
    if (msg.type === "error") joining = false;
    if (msg.type === "joined" && autoStart) {
      autoStart = false;
      net.send({ type: "start_game" });
    }
    if (msg.type === "error") autoStart = false;
    if (state.handResult !== previous.handResult || msg.type === "joined") clearOffer();
    if (msg.type === "update") {
      const reconnect = msg.events.length === 0;
      if (reconnect) {
        const idle = !msg.view.legal_actions.length && !msg.timer.acting.length;
        const sameRound = idle && msg.view.honba === previous.view?.honba
          && msg.view.round.every((part, i) => part === previous.view?.round[i]);
        if (!sameRound) state = { ...state, handResult: undefined };
        if (!state.handResult) {
          clearOffer();
          if (idle && !state.game) offer = {};
        }
      } else if (offer && !offer.result) {
        clearOffer();
      }
      feedStage({ view: msg.view, events: msg.events }, state, { reconnect, onPresentationDone });
      bgm.update(msg.view, msg.events); // BGM (dev only)
    }
    if (state.error && (msg.type === "error" || state.error !== previous.error)) showToast(state.error);
    if (msg.type === "update") draw(passiveUpdate(previous, state, msg.events));
    else if (["board", "catalog", "joined", "room", "started", "game_over"].includes(msg.type)
      || (msg.type === "error" && state.screen === "table")) draw();
  });
});
{
  const params = new URLSearchParams(location.search);
  if (params.get("login") === "failed") {
    params.delete("login");
    const query = params.toString();
    history.replaceState(null, "", location.pathname + (query ? `?${query}` : "") + location.hash);
    showToast("로그인하지 못했습니다. 다시 시도해 주세요.");
  }
}
function send(msg: ClientMsg): boolean {
  if (msg.type === "act" && state.pending) return false;
  if (!net.send(msg)) {
    showToast("서버에 연결하는 중입니다. 잠시 후 다시 시도해 주세요.");
    return false;
  }
  if (msg.type === "act") state = { ...state, pending: true };
  if (msg.type === "create_room" || msg.type === "join_room") saveNickname(msg.nickname);
  if (msg.type === "join_room") joining = true;
  if (msg.type === "choose_apostle") state = { ...state, lastApostle: msg.apostle };
  if (msg.type === "create_room" && msg.apostle) state = { ...state, lastApostle: msg.apostle.apostle };
  return true;
}

function clearOffer(): void {
  clearTimeout(readyTimer);
  readyTimer = undefined;
  offer = undefined;
}

function confirmRound(active: NonNullable<typeof offer>): void {
  if (offer !== active) return;
  clearTimeout(readyTimer);
  readyTimer = undefined;
  if (!state.game && !send({ type: "next_round" })) return;
  clearOffer();
  state = { ...state, handResult: undefined };
  draw();
}

function onPresentationDone(event: Event): void {
  const result = state.handResult;
  if (!result || result.event !== event || offer?.result === result) return;
  clearOffer();
  const active = { result };
  offer = active;
  draw();
  readyTimer = setTimeout(() => confirmRound(active), RESULT_READ_MS);
}

function practice(msg: ClientMsg): void {
  autoStart = send(msg);
}
function back(): void {
  sessionStorage.removeItem(SESSION_KEY);
  connection++;
  autoStart = false;
  clearOffer();
  state = { ...initialState, nickname: state.nickname, lastApostle: state.lastApostle };
  resetStage();
  net.connect(url.href);
  draw();
}
function renderCurrent(): void {
  bgm.screen(state.screen); // BGM (dev only)
  const snapshot = state.view;
  const active = offer;
  const screen = state.game && state.handResult ? "table" : state.screen;
  const display: AppState = { ...state, screen, handResult: active?.result };
  updateRotateGate(screen);
  render(display, app, msg => (msg.type !== "act" || snapshot === state.view) && send(msg),
    engine_version(), back, practice, active ? () => confirmRound(active) : undefined);
}
const url = new URL("/ws", location.href);
url.protocol = location.protocol === "https:" ? "wss:" : "ws:";
url.searchParams.set("view_delta", "1");
draw();
if (!account) showNicknameModal(name => {
  state = { ...state, nickname: name };
  // The lobby is reused across draws, so fill its field directly.
  const field = app.querySelector<HTMLInputElement>('.lobby input[name="nickname"]');
  if (field && !field.value.trim()) {
    field.value = name;
    field.dispatchEvent(new Event("input"));
  }
});
net.connect(url.href);
