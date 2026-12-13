import { codexButton } from "./codex/codexDialog";
import type { ClientMsg } from "../protocol/ClientMsg";
import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import type { TileId } from "../protocol/TileId";
import type { AppState } from "../state";
import { clipActions, DAYA, preloadClips } from "../overlay/clips";
import { clipLabels } from "../overlay/cutin";
import { buildResultDialog } from "../overlay/winScreen";
import type { SceneSink } from "../scene/director";
import { Director } from "../scene/director";
import { winEvent } from "../scene/fixtures";
import { Sfx } from "../scene/sfx";
import { preloadWinFx, setWinFxSound } from "../overlay/winTierFx";
import { Vector3 } from "three";
import { createTableScene, type TableScene } from "../scene/table3d";
import { tileFace, tileKind, tileLabel, tileSvg } from "../tiles";
import { abilityPrompt } from "./abilityPrompt";
import { sidewaysFlags } from "../scene/riverSideways";
import { drawSlotAnchor, lastDiscardAnchor, projectAnchor } from "../scene/tableCoords";
import * as wasm from "../wasm/engine_wasm.js";
import {
  currentWaits, furitenBadge, riichiCheck, tenpaiDiscards, waitHint, waitYaku, yakuSummary, type PreviewFn,
} from "./hints";
import { closeActionPicker, ownActions } from "./actions";
import { hud3d, matchPanel } from "./hud3d";
import { directions, meldTiles, relative } from "./meld";
import { domOverlay } from "./overlay";
import { profilePortrait, showProfileAbility } from "./profile";
import {
  autoActionFor, currentQuick, liveOptions, liveQuick, loadLowSpec, notifySettings, registerLowSpec, saveLowSpec, subscribeSettings,
  updateQuick, type QuickSettings,
} from "./settings";
import { optionsButton } from "./options";
import { getEquippedCosmetics, subscribeProgress } from "../progression";
import { emoteControls, resetEmotes, syncSeatEmotes } from "./emotes";

import { seatName } from "./room";

export { loadLowSpec, saveLowSpec };
export { meldTiles } from "./meld";

const positions = ["bottom", "right", "top", "left"];
const points = new Intl.NumberFormat("ko-KR");

function seatArea(view: PlayerView, seat: number): HTMLElement {
  const area = document.createElement("section");
  area.className = "seat-area";
  area.dataset.seat = String(seat);
  area.dataset.position = positions[relative(seat, view.seat)];
  const river = document.createElement("div");
  river.className = "river";
  river.setAttribute("aria-label", "버림패");
  const sideways = sidewaysFlags(view.rivers[seat]);
  for (const [index, entry] of view.rivers[seat].entries()) {
    const faceBack = entry.face_down === true;
    const item = document.createElement("span");
    item.dataset.tile = String(entry.tile);
    item.append(tileSvg(faceBack ? 0 : entry.tile, {
      back: faceBack,
      dim: entry.tsumogiri,
      sideways: sideways[index],
    }));
    if (faceBack) item.classList.add("river-face-down");
    if (entry.called_by !== null) {
      const direction = relative(entry.called_by, seat);
      item.classList.add("called-away");
      item.title = `${directions[direction]} 좌석에서 가져감`;
      const mark = document.createElement("span");
      mark.className = "call-direction";
      mark.textContent = ["", "→", "↑", "←"][direction];
      mark.setAttribute("aria-label", item.title);
      item.append(mark);
    }
    river.append(item);
  }
  const hand = document.createElement("div");
  hand.className = "seat-hand";
  if (seat !== view.seat) {
    const backs = document.createElement("div");
    backs.className = "backs";
    backs.setAttribute("aria-label", `손패 ${view.others_hand_sizes[seat]}장`);
    for (let i = 0; i < view.others_hand_sizes[seat]; i++) backs.append(tileSvg(0, { back: true }));
    hand.append(backs);
    hand.append(...view.melds[seat].map(meld => meldTiles(meld, seat)));
  }
  if (area.dataset.position === "top") area.append(hand, river);
  else area.append(river, hand);
  return area;
}

/** Repositions the across seat portrait after the 3D view resizes (set by the latest 3D render). */
let placeAcross: (() => void) | null = null;

function clock(turnMs: number, reserveMs: number, numeric = false): HTMLElement {
  const element = document.createElement("div");
  element.className = numeric ? "clock hand-clock" : "clock";
  const turnLabel = document.createElement("span");
  turnLabel.className = "turn";
  const reserveLabel = document.createElement("span");
  reserveLabel.className = "reserve";
  const bar = document.createElement("progress");
  const total = turnMs + reserveMs;
  bar.max = Math.max(total, 1);
  bar.setAttribute("aria-label", "행동 잔여 시간");
  element.append(turnLabel, reserveLabel, bar);
  const write = (turn: number, reserve: number) => {
    const turnSec = Math.ceil(turn / 1000);
    const reserveSec = Math.ceil(reserve / 1000);
    const turnText = numeric ? String(turnSec) : `${turnSec}초`;
    const reserveText = numeric ? `+${reserveSec}` : ` + ${reserveSec}초`;
    if (turnLabel.textContent !== turnText) turnLabel.textContent = turnText;
    if (reserveLabel.textContent !== reserveText) reserveLabel.textContent = reserveText;
  };
  const start = performance.now();
  const tick = () => {
    const elapsed = performance.now() - start;
    const turn = Math.max(0, turnMs - elapsed);
    const reserve = Math.max(0, reserveMs - Math.max(0, elapsed - turnMs));
    write(turn, reserve);
    if (!numeric) bar.value = turn + reserve;
    if (element.isConnected && turn + reserve > 0) {
      // Numeric clocks change at second boundaries. The progress bar needs finer steps.
      const nextSecond = (turn || reserve) % 1000 || 1000;
      setTimeout(tick, numeric ? nextSecond : Math.min(100, nextSecond));
    }
  };
  bar.value = total;
  write(turnMs, reserveMs);
  requestAnimationFrame(tick);
  return element;
}

type Stage = {
  canvas: HTMLCanvasElement; scene: TableScene & SceneSink; sfx: Sfx;
  observer?: ResizeObserver;
};
let stage: Stage | null | undefined; // undefined: WebGL not tried yet; null: unavailable, DOM board
let mySeat = 0;
let director: Director | undefined;
let presentationDone: ((event: Event) => void) | undefined;
let lastView: PlayerView | undefined;
let seated: Pick<AppState, "room" | "catalog"> | undefined;
/** Screen rect of another seat's winning tile, from table coordinates (scene/tableCoords): ron = the discarder's newest discard, tsumo = the winner's draw slot. */
function locateWinTile(winner: number, from: number | null): DOMRect | null {
  if (!stage || !lastView) return null;
  const anchor = from === null ? drawSlotAnchor(lastView, winner) : lastDiscardAnchor(lastView, from);
  if (!anchor) return null;
  const hit = projectAnchor(anchor, world => stage!.scene.project(world));
  const canvas = stage.canvas.getBoundingClientRect();
  // The canvas rect already includes the compositor translation and zoom.
  const scale = Number(stage.canvas.style.scale) || 1;
  return new DOMRect(canvas.left + hit.x * scale, canvas.top + hit.y * scale, hit.width * scale, hit.height * scale);
}
const overlayHost = () => document.querySelector<HTMLElement>(".table-stage, .table-screen .board");
const overlay = domOverlay(overlayHost, seat => {
  const name = seated?.room?.seats[seat].apostle;
  if (!name) return undefined;
  const info = seated?.catalog.find(entry => entry.name === name);
  return { name, ability: info?.ability_name, kind: info?.kind };
}, () => mySeat, seat => seatName(seated?.room, seat), locateWinTile);
const domScene: SceneSink = { snap() {}, async animate() {}, setSpeed() {}, flush() {} };

/** The 3D scene lives outside the screen DOM, which render() rebuilds on every update. */
function getStage(): Stage | null {
  if (stage === undefined) {
    const canvas = document.createElement("canvas");
    canvas.className = "table-canvas";
    const sfx = new Sfx(() => liveOptions().sfxMuted);
    sfx.setVolume(liveOptions().sfxVolume / 100);
    sfx.setTheme(liveOptions().sfxTheme);
    setWinFxSound(sfx);
    const choice = loadLowSpec();
    const scene = createTableScene(canvas, {
      lowSpec: effectiveLowSpec(),
      watchPerf: choice === null && runtimeLowSpec === null,
      onAutoLowSpec: () => applyLowSpec(true, false),
      sfx,
    });
    if (scene) {
      const { tileBack, tableMat } = getEquippedCosmetics();
      scene.setCosmetics({ tileBack, tableMat });
    }
    stage = scene ? { canvas, scene, sfx } : null;
    if (scene && typeof requestIdleCallback !== "undefined") requestIdleCallback(() => sfx.prepare());
    // Layout checks (browser tests) read tile rectangles through this hook.
    if (scene && new URLSearchParams(location.search).has("debug")) {
      (window as unknown as { __tableScene?: typeof scene }).__tableScene = scene;
    }
  }
  return stage;
}

/** Every server `update` goes through here: the Director animates its events on the 3D table. */
export function feedStage(
  update: { view: PlayerView; events: Event[] },
  state: Pick<AppState, "room" | "catalog">,
  options: { reconnect?: boolean; onPresentationDone?: (event: Event) => void } = {},
): void {
  seated = state;
  lastView = update.view;
  mySeat = update.view.seat;
  void preloadClips(state.room?.seats.map(seat => seat.apostle) ?? []);
  if (options.onPresentationDone) presentationDone = options.onPresentationDone;
  if (!director) {
    const current = new Director(getStage()?.scene ?? domScene, overlay, () => mySeat);
    current.onPresentationDone(event => { if (director === current) presentationDone?.(event); });
    current.onDealingChange(dealing => document.querySelector(".table-screen")?.classList.toggle("dealing", dealing));
    director = current;
  }
  director.push(update, options);
}

/** Back to the lobby: forget the old game so the next one starts on an empty table. */
export function resetStage(): void {
  director = undefined;
  presentationDone = undefined;
  seated = undefined;
  lastView = undefined;
  closeActionPicker();
  resetEmotes();
  ownHandOrder = undefined;
  stage?.scene.snap(new Map());
}

function debugCutIns(view: PlayerView, state: AppState): HTMLElement {
  const group = document.createElement("div");
  group.className = "cutin-debug";
  const daya = domOverlay(overlayHost, () => ({
    name: DAYA, ability: state.catalog.find(entry => entry.name === DAYA)?.ability_name,
  }), () => view.seat);
  const fallback = domOverlay(overlayHost, () => ({ name: "요미", ability: "보름달" }), () => view.seat);
  for (const action of clipActions) {
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = clipLabels[action];
    button.onclick = async () => {
      await preloadClips([DAYA]);
      await daya.cutIn(view.seat, action === "ability" ? "ability" : "riichi", undefined, action);
    };
    group.append(button);
  }
  const still = document.createElement("button");
  still.type = "button";
  still.textContent = "대체 이미지";
  still.onclick = () => { void fallback.cutIn(view.seat, "ability"); };
  group.append(still);
  return group;
}

function debugPresentation(debug: string, view: PlayerView, state: AppState): HTMLButtonElement {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "presentation-debug";
  button.textContent = debug === "draw" ? "유국 연출 보기" : `${debug.at(-1)}단계 화료 연출 보기`;
  button.onclick = () => {
    if (document.querySelector(".round-presentation")) return;
    const hand = [0, 4, 8, 12, 16, 20, 36, 40, 44, 72, 76, 80, 108, 109];
    let event: Event;
    if (debug === "draw") {
      const hands: [number[], number[], number[], number[]] = [[], [], [], []];
      const tenpai: [boolean, boolean, boolean, boolean] = [false, false, false, false];
      hands[view.seat] = hand.slice(0, 13);
      tenpai[view.seat] = true;
      event = { Draw: { hands, tenpai, deltas: [0, 0, 0, 0], scores_after: view.scores } };
    } else {
      event = winEvent(view.seat);
      if ("Win" in event) {
        const tier = Number(debug.at(-1));
        const han = [1, 5, 6, 11, 13][tier - 1];
        event.Win.from = (view.seat + 1) % 4;
        event.Win.hand = tier === 5
          ? [0, 32, 36, 68, 72, 104, 108, 112, 116, 120, 124, 128, 132, 1]
          : hand;
        event.Win.win_tile = event.Win.hand.at(-1)!;
        event.Win.result.han = han;
        if (tier === 5) event.Win.result.yaku = [["Kokushi", han]];
        event.Win.deltas[view.seat] = [1_000_000, 8_000_000, 12_000_000, 24_000_000, 32_000_000][tier - 1];
      }
    }
    getStage()?.sfx.resume();
    // The real flow opens the result dialog (yaku lines, count-up, stamp) when the presentation ends; do the same here.
    const onPresentationDone = (done: Event) => {
      if (done !== event || !("Win" in done) || document.querySelector(".result-layer")) return;
      const dialog = buildResultDialog({ event: done, before: view.scores, after: done.Win.scores_after }, state as AppState, () => dialog.remove());
      document.body.append(dialog);
    };
    feedStage({ view, events: [event] }, state, { onPresentationDone });
  };
  return button;
}

/** Session override. Null until the player toggles or the frame check decides. */
let runtimeLowSpec: boolean | null = null;

function effectiveLowSpec(): boolean {
  return runtimeLowSpec ?? loadLowSpec() === true;
}

function applyLowSpec(on: boolean, persist: boolean): void {
  runtimeLowSpec = on;
  if (persist) saveLowSpec(on);
  if (stage) stage.scene.setLowSpec(on);
  preloadWinFx();
  notifySettings("lowSpec");
}

registerLowSpec({
  get: effectiveLowSpec,
  set: on => applyLowSpec(on, true),
  reset: () => {
    runtimeLowSpec = null;
    stage?.scene.setLowSpec(false);
    preloadWinFx();
  },
});

/** Keep persistent quick toggles and the current action bar in step with the options window. */
let quickChanged: ((key: string | undefined) => void) | undefined;
subscribeSettings((change, key) => {
  stage?.sfx.setVolume(liveOptions().sfxVolume / 100);
  stage?.sfx.setTheme(liveOptions().sfxTheme);
  const quick = liveQuick();
  document.querySelectorAll<HTMLButtonElement>("[data-setting]").forEach(button => {
    button.setAttribute("aria-pressed", String(quick[button.dataset.setting as keyof QuickSettings]));
  });
  if (change === "quick" || change === "reset") quickChanged?.(key);
});

function syncLocalSeatTitleBadge(container: Element | null, title: string | null, afterSelector?: string): void {
  if (!container) return;
  let badge = container.querySelector<HTMLElement>(".seat-title");
  if (title) {
    if (!badge) {
      badge = document.createElement("span");
      badge.className = "seat-title";
      const anchor = afterSelector ? container.querySelector(afterSelector) : null;
      if (anchor) anchor.after(badge);
      else container.append(badge);
    }
    badge.textContent = `«${title}»`;
    badge.title = title;
  } else {
    badge?.remove();
  }
}

subscribeProgress(() => {
  const { tileBack, tableMat, title } = getEquippedCosmetics();
  stage?.scene.setCosmetics({ tileBack, tableMat });
  syncLocalSeatTitleBadge(document.querySelector(".table-screen .seat-card.me"), title, ".seat-nickname");
  syncLocalSeatTitleBadge(document.querySelector(`.table-screen .table-scores li[data-seat="${mySeat}"]`), title);
});

type QuickLabel = [keyof QuickSettings, string, string];
const playLabels: QuickLabel[] = [
  ["autoSort", "자동 패 정리", "손패를 종류와 숫자 순으로 정리합니다. 끄면 남은 패의 위치를 유지합니다"],
  ["autoWin", "자동 화료", "서버가 화료 가능한 것으로 판정하면 확인 없이 론이나 쯔모를 합니다"],
  ["noCalls", "후로 없음", "치·퐁·깡 기회를 자동으로 넘깁니다. 론은 넘기지 않습니다"],
  ["autoDiscard", "쯔모 버림", "쯔모한 패를 자동으로 버립니다. 화료·리치·깡이 가능하면 멈춥니다"],
  ["oneTapDiscard", "한 번 눌러 버리기", "켜면 손패를 한 번만 눌러 버립니다. 끄면 한 번 골라 다시 눌러 버립니다"],
];
const optionLabels: QuickLabel[] = [
  ["oneTapDiscard", "한 번 눌러 버리기", "켜면 손패를 한 번만 눌러 버립니다. 끄면 한 번 골라 다시 눌러 버립니다"],
  ["riichiConfirm", "리치 확인", "리치할 패를 고르면 대기패와 후리텐 위험을 보여 주고 한 번 더 확인합니다"],
];

/** Toggle row for the quick settings; every change is saved and re-checked against the current hand. */
function quickBar(
  settings: QuickSettings, labels: QuickLabel[], group: string,
): HTMLElement {
  const bar = document.createElement("div");
  bar.className = "quick-settings";
  bar.setAttribute("role", "group");
  bar.setAttribute("aria-label", group);
  for (const [key, label, help] of labels) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "quick-toggle";
    button.dataset.setting = key;
    button.textContent = label;
    button.title = help;
    button.setAttribute("aria-pressed", String(settings[key]));
    // updateQuick saves, then the subscription above refreshes every toggle and calls `quickChanged`.
    button.addEventListener("click", () => {
      updateQuick({ [key]: !settings[key] });
      button.setAttribute("aria-pressed", String(settings[key])); // this bar may not be in the document yet
    });
    bar.append(button);
  }
  return bar;
}

const SIDEBAR_KEY = "trickcal.sidebar.open";

function sidebarOpen(): boolean {
  try { return sessionStorage.getItem(SIDEBAR_KEY) === "1"; }
  catch { return false; }
}

function setSidebarOpen(open: boolean): void {
  try { sessionStorage.setItem(SIDEBAR_KEY, open ? "1" : "0"); }
  catch { /* private mode: the in-memory click still updates this screen */ }
}

let ownHandOrder: { hand: string; tiles: TileId[] } | undefined;

/** Engine wait finder; tests that stub the wasm module without it get no hints. */
function engineWaits(tiles: TileId[], meldCount: number, shell?: TableShell): number[] {
  // Only the current hand uses this slot. Discard previews must not evict it.
  const key = shell && `${meldCount}:${tiles.join(",")}`;
  if (shell?.waits && shell.waits.key === key) return shell.waits.kinds;
  try {
    const kinds = Array.from(wasm.hand_waits(Uint8Array.from(tiles), meldCount));
    if (shell && key) shell.waits = { key, kinds };
    return kinds;
  } catch {
    return [];
  }
}

function engineShanten(tiles: TileId[], meldCount: number): number | undefined {
  try {
    return wasm.hand_shanten(Uint8Array.from(tiles), meldCount);
  } catch {
    return undefined;
  }
}

/** Engine yaku preview; null when the wasm module is stubbed or the reading has no yaku. */
const enginePreview: PreviewFn = (tiles, melds, win, seatWind, roundWind, riichi, tsumo) => {
  try {
    const out = JSON.parse(wasm.win_preview(Uint8Array.from(tiles), melds, win, seatWind, roundWind, riichi, tsumo));
    return out ?? null;
  } catch {
    return null;
  }
};

function orderOwnHand(view: PlayerView, roomCode: string | undefined, autoSort: boolean): TileId[] {
  const hand = [roomCode, view.seat, ...view.round, view.honba].join(":");
  const current = view.my_hand;
  const previous = ownHandOrder?.hand === hand ? ownHandOrder.tiles : [];
  // The server sorts its hand. Keep the last display order and append newly kept draws.
  const tiles = autoSort ? [...current].sort((a, b) => a - b) : [
    ...previous.filter(tile => current.includes(tile)),
    ...current.filter(tile => !previous.includes(tile)),
  ];
  ownHandOrder = { hand, tiles };
  return tiles;
}

function fallbackBoard(view: PlayerView, state: AppState, equippedCosmetics: ReturnType<typeof getEquippedCosmetics>): HTMLElement {
  const board = document.createElement("div");
  board.className = "board";
  const center = document.createElement("section");
  center.className = "table-center";
  const round = document.createElement("h1");
  round.textContent = `${tileLabel(view.round[0])}${view.round[1]}국`;
  const counts = document.createElement("p");
  counts.textContent = `본장 ${view.honba} · 공탁 ${view.deposits / 1_000_000} · 남은 패 ${view.wall_remaining}`;
  const dora = document.createElement("div");
  dora.className = "dora";
  dora.append("도라 표시패 ", ...view.dora_indicators.map(id => tileFace(id)));
  const scores = document.createElement("ul");
  scores.className = "table-scores";
  for (let seat = 0; seat < 4; seat++) {
    const row = document.createElement("li");
    row.dataset.seat = String(seat);
    const wind = tileLabel(27 + relative(seat, view.dealer));
    row.textContent = `${wind} ${seatName(state.room, seat)}${seat === view.seat ? " (나)" : ""}`;
    if (seat === view.seat && equippedCosmetics.title) {
      const badge = document.createElement("span");
      badge.className = "seat-title";
      badge.textContent = `«${equippedCosmetics.title}»`;
      badge.title = equippedCosmetics.title;
      row.append(" ", badge);
    }
    const apostle = state.catalog.find(entry => entry.name === state.room?.seats[seat].apostle);
    if (apostle) {
      row.prepend(profilePortrait(apostle, state.profiles.motions[seat]), " ");
      row.append(` · ${apostle.name}`);
    }
    row.append(` · ${points.format(view.scores[seat])}`);
    const spBar = document.createElement("progress");
    spBar.className = "sp-bar";
    spBar.max = 100;
    spBar.value = view.sp[seat];
    spBar.title = `SP ${view.sp[seat]}/100`;
    const uses = view.uses_left[seat];
    if (uses !== null) spBar.title += ` · 남은 능력 ${uses}회`;
    row.append(" ", spBar);
    if (view.riichi[seat]) row.append(" · 리치");
    if (state.timer?.acting.includes(seat)) {
      row.classList.add("acting");
      row.append(clock(state.timer.turn_ms_left[seat], state.timer.reserve_ms_left[seat]));
    }
    showProfileAbility(row, state.profiles.abilities.find(notice => notice.seat === seat));
    scores.append(row);
    board.append(seatArea(view, seat));
  }
  center.append(round, counts, dora, scores);
  board.append(center);
  return board;
}

type TableShell = {
  wrap?: HTMLElement;
  catalog: AppState["catalog"];
  send: (msg: ClientMsg) => boolean;
  dynamic: HTMLElement[];
  panelKey?: string;
  waits?: { key: string; kinds: number[] };
  idleCards: Map<number, { key: string; card: HTMLElement }>;
  scheduled?: ReturnType<typeof setTimeout>;
};
const shells = new WeakMap<HTMLElement, TableShell>();

function addControls(screen: HTMLElement, shell: TableShell, settings: QuickSettings): void {
  const playBar = quickBar(settings, playLabels, "대국 자동 설정");
  playBar.classList.add("quick-play");
  const sidebar = document.createElement("aside");
  sidebar.className = "quick-sidebar";
  const sidebarToggle = document.createElement("button");
  sidebarToggle.type = "button";
  sidebarToggle.dataset.sidebarToggle = "";
  sidebarToggle.setAttribute("aria-controls", "quick-sidebar-controls");
  playBar.id = "quick-sidebar-controls";
  const syncSidebar = () => {
    const open = sidebarOpen();
    playBar.hidden = !open;
    sidebarToggle.setAttribute("aria-expanded", String(open));
    sidebarToggle.setAttribute("aria-label", open ? "자동 설정 닫기" : "자동 설정 열기");
    sidebarToggle.textContent = open ? "◀" : "▸";
  };
  sidebarToggle.addEventListener("click", () => {
    setSidebarOpen(!sidebarOpen());
    syncSidebar();
  });
  sidebar.addEventListener("keydown", event => {
    if (event.key === "Escape" && sidebarOpen()) {
      setSidebarOpen(false);
      syncSidebar();
      sidebarToggle.focus();
    }
  });
  sidebar.append(sidebarToggle, playBar);
  syncSidebar();
  (screen.querySelector(".table-stage") ?? screen).append(sidebar, emoteControls(message => shell.send(message)));
  const settingsRow = document.createElement("div");
  settingsRow.className = "table-settings";
  const bar = quickBar(settings, optionLabels, "표시 및 입력 설정");
  const menu = document.createElement("details");
  menu.className = "stage-menu";
  const summary = document.createElement("summary");
  summary.textContent = "메뉴";
  if (shell.catalog.length) {
    bar.append(codexButton("apostles", () => shell.catalog));
  }
  menu.append(summary, bar);
  settingsRow.append(menu);
  if (!shell.wrap) settingsRow.append(optionsButton({ compact: true }));
  screen.append(settingsRow);
}

export function tableScreen(real: PlayerView, state: AppState, send: (msg: ClientMsg) => boolean, previous?: HTMLElement): HTMLElement {
  // `?debug=riichi` shows every seat as riichi so the badges and sticks can be checked by eye.
  const debug = new URLSearchParams(location.search).get("debug") ?? "";
  const view = debug === "riichi"
    ? { ...real, riichi: [true, true, true, true] as PlayerView["riichi"] }
    : real;
  const gl = getStage();
  const cached = previous && shells.get(previous);
  const reuse = gl && cached?.wrap && cached.catalog === state.catalog && !debug.match(/^(cutin|draw|win[1-5])$/);
  const screen = reuse ? previous! : document.createElement("section");
  const shell: TableShell = reuse ? cached : { send, catalog: state.catalog, dynamic: [], idleCards: new Map() };
  shell.send = send;
  if (cached) clearTimeout(cached.scheduled);
  const previousHand = shell.wrap?.querySelector(".own-hand");
  for (const node of shell.dynamic) node.remove();
  shell.dynamic = [];
  if (!reuse) screen.className = "table-screen";
  // The Director owns this: no hand, hint, buttons or clock until the deal has landed (re-renders keep it).
  const dealt = () => director?.isDealing() !== true;
  const equippedCosmetics = getEquippedCosmetics();
  if (!reuse) gl?.scene.setCosmetics({ tileBack: equippedCosmetics.tileBack, tableMat: equippedCosmetics.tableMat });
  const ownMelds = view.melds[view.seat].map(meld => meldTiles(meld, view.seat));
  const settings = reuse ? liveQuick() : currentQuick();
  const mine = state.catalog.find(entry => entry.name === state.room?.seats[view.seat].apostle);
  const preview = (kind: number | null, tiles: number[] | null = null) => {
    const marked = tiles ? new Set(tiles) : null;
    screen.querySelectorAll<HTMLElement>(".river [data-tile], .meld [data-tile]").forEach(node => {
      const id = Number(node.dataset.tile);
      const hit = (kind !== null && tileKind(id) === kind) || marked?.has(id) === true;
      node.classList.toggle("kind-match", hit);
    });
    const scene = getStage()?.scene;
    scene?.highlightKind(kind);
    scene?.highlightTiles(tiles);
  };
  const actions = ownActions(view, state.pending, send, gl ? [] : ownMelds, preview, mine && {
    name: mine.ability_name, effect: mine.effect, trigger: mine.trigger,
  }, settings, () => orderOwnHand(view, state.room?.code, settings.autoSort), tenpaiDiscards(view, engineWaits),
  tile => riichiCheck(view, tile, engineWaits, engineShanten), previousHand);
  // --- M7 ability prompt (Task 6): the choice panel replaces the plain ability buttons ---
  const prompt = abilityPrompt(view, state.pending, send);
  const dropPlainAbility = () => actions.querySelectorAll('[data-action="UseAbility"]').forEach(node => node.remove());
  if (prompt) {
    dropPlainAbility();
    actions.append(prompt);
    // A hand refresh (e.g. the 자동 패 정리 toggle) redraws the bar; keep the plain button out while the panel is up.
    const refresh = actions.refresh;
    actions.refresh = () => {
      refresh();
      if (prompt.isConnected) dropPlainAbility();
    };
  }
  // --- end M7 ability prompt ---
  if (gl) {
    screen.classList.add("is3d");
    const wrap = shell.wrap ??= document.createElement("div");
    if (!reuse) {
      wrap.className = "table-stage";
      wrap.append(gl.canvas);
    }
    const panelKey = [state.room?.length, view.deposits, view.honba, ...view.dora_indicators].join(":");
    if (shell.panelKey !== panelKey) {
      wrap.querySelector(".hud-info")?.remove();
      wrap.append(matchPanel(view, state));
      shell.panelKey = panelKey;
    }
    const hud = hud3d(view, state, clock, shell.idleCards, equippedCosmetics.title);
    wrap.append(...hud);
    const row = document.createElement("div");
    row.className = "hand-row";
    const hand = actions.querySelector(".own-hand");
    if (hand) {
      const status = document.createElement("div");
      status.className = "own-status";
      const profile = wrap.querySelector(".seat-card.me");
      const turnStatus = document.createElement("div");
      turnStatus.className = "turn-status";
      const turnHint = wrap.querySelector<HTMLElement>(".table-hint");
      if (turnHint) {
        turnHint.title = turnHint.textContent ?? "";
        if (turnHint.title.startsWith("내 차례")) turnHint.textContent = "내 차례";
        if (turnHint.title === "다른 사람의 차례입니다" && actions.querySelector("[data-inspect]")) {
          turnHint.textContent = "손패 눌러 강 확인";
          turnHint.classList.add("is-inspect-hint");
        }
        turnStatus.append(turnHint);
      }
      status.append(turnStatus);
      if (state.timer?.acting.includes(view.seat)) {
        turnStatus.append(clock(state.timer.turn_ms_left[view.seat], state.timer.reserve_ms_left[view.seat], true));
      }
      hand.before(status, row);
      row.append(hand);
      if (profile) row.append(profile);
      const abilitySlot = actions.querySelector(".ability-slot");
      if (abilitySlot) row.append(abilitySlot);
      const waits = currentWaits(view, (tiles, melds) => engineWaits(tiles, melds, shell));
      const hint = waitHint(waits, () => {
        const yaku = waitYaku(view, waits.map(w => w.kind), enginePreview);
        const hans = new Map(yaku.map(w => [w.kind, (w.ron ?? w.tsumo)?.han ?? null] as const));
        return { summary: yakuSummary(view, yaku), hans };
      });
      if (hint) row.append(hint);
      const furiten = furitenBadge(view, waits);
      if (furiten) row.append(furiten);
    }
    const openMelds = document.createElement("div");
    openMelds.className = "open-melds";
    openMelds.append(...ownMelds);
    wrap.append(actions, openMelds);
    if (prompt) wrap.append(prompt);
    shell.dynamic = [...hud, actions, openMelds];
    if (prompt) shell.dynamic.push(prompt);
    if (!reuse) {
      const rotate = document.createElement("p");
      rotate.className = "rotate-prompt";
      rotate.setAttribute("role", "status");
      rotate.textContent = "가로 화면으로 돌려 주세요";
      wrap.append(rotate);
      screen.append(optionsButton({ compact: true }), wrap);
      shells.set(screen, shell);
    }
    if (!director) feedStage({ view, events: [] }, state);
    screen.classList.toggle("dealing", !dealt());
    let latest: number | null = null;
    for (let i = state.log.length - 1; i >= 0 && latest === null; i--) {
      const event = state.log[i];
      if (!("Discarded" in event)) continue;
      const id = event.Discarded.tile;
      if (view.rivers.some(river => river.some(tile => tile.tile === id && tile.called_by === null))) latest = id;
    }
    gl.scene.setLatestDiscard(latest);
    gl.scene.setPanel({
      round: `${tileLabel(view.round[0])}${view.round[1]}국`,
      wallRemaining: view.wall_remaining,
      honba: view.honba,
      sticks: view.deposits / 1_000_000,
      scores: view.scores,
      winds: [0, 1, 2, 3].map(seat => tileLabel(27 + relative(seat, view.dealer))) as [string, string, string, string],
      riichi: view.riichi,
      dealer: view.dealer,
      me: view.seat,
      acting: state.timer?.acting ?? [],
    });
    // clicking a tile presses the matching hand button, so riichi mode and pending checks stay in one place
    // across seat: the free corner between the across river and the right river (CSS gives the fallback spot)
    // Portraits sit on the wall, outside the rivers. The far seat keeps to the right half so the dora strip stays clear.
    const seats = {
      top: wrap.querySelector<HTMLElement>('.seat-card[data-slot="top"]'),
      left: wrap.querySelector<HTMLElement>('.seat-card[data-slot="left"]'),
      right: wrap.querySelector<HTMLElement>('.seat-card[data-slot="right"]'),
    };
    // My own portrait lives in the hand row, above the ability button (plan 20 task 4), not on the wall.
    const onWall = (card: HTMLElement | null, at: Vector3, nudge?: (box: { left: number; top: number; size: number }) => void) => {
      if (!card?.isConnected || gl.canvas.clientWidth <= 0) return;
      const spot = gl.scene.project(at);
      const size = card.offsetWidth || 44;
      const box = { left: spot.x - size / 2, top: spot.y - size / 2, size };
      nudge?.(box);
      const w = gl.canvas.clientWidth, h = gl.canvas.clientHeight;
      card.style.left = `${Math.max(2, Math.min(box.left, w - size - 2))}px`;
      card.style.top = `${Math.max(2, Math.min(box.top, h - size - 2))}px`;
      card.style.right = "auto";
      card.style.translate = "none";
    };
    /** Pushes portraits outward so they clear the projected walls, rivers and melds. */
    const clearTableTiles = (tiles: ReturnType<typeof gl.scene.tileRects>, box: { left: number; top: number; size: number }, outward: 1 | -1) => {
      const gap = 8;
      for (let pass = 0; pass < 40; pass++) {
        const hits = tiles.filter(t => t.x < box.left + box.size + gap && t.x + t.width + gap > box.left
          && t.y < box.top + box.size + gap && t.y + t.height + gap > box.top);
        if (!hits.length) return;
        box.left = outward > 0 ? Math.max(...hits.map(t => t.x + t.width)) + gap : Math.min(...hits.map(t => t.x)) - box.size - gap;
      }
    };
    placeAcross = () => {
      wrap.style.background = gl.scene.backdrop;
      if (window.matchMedia("(orientation: landscape) and (max-height: 520px)").matches) {
        for (const card of Object.values(seats)) {
          if (card) for (const key of ["left", "right", "top", "translate"]) card.style.removeProperty(key);
        }
        return;
      }
      if (!gl.canvas.isConnected || !gl.canvas.clientWidth) return;
      const tiles = gl.scene.tileRects().filter(t => t.zone !== "hand" && t.zone !== "draw" && t.zone !== "stick");
      onWall(seats.left, new Vector3(-13, 0.5, -7), box => { box.left -= box.size / 2; clearTableTiles(tiles, box, -1); });
      onWall(seats.right, new Vector3(13, 0.5, 0), box => { box.left += box.size / 2; clearTableTiles(tiles, box, 1); });
      onWall(seats.top, new Vector3(7, 0.5, -13), box => {
        box.top -= box.size / 2;
        const hint = wrap.querySelector<HTMLElement>(".table-hint");
        if (hint) {
          const base = wrap.getBoundingClientRect(), h = hint.getBoundingClientRect();
          if (h.right - base.left > box.left && h.left - base.left < box.left + box.size) {
            box.top = Math.max(box.top, h.bottom - base.top + 4);
          }
        }
        clearTableTiles(tiles, box, 1);
      });
    };
    placeAcross();
    wrap.onpointerdown = () => gl.sfx.resume();
    gl.canvas.onclick = event => {
      const rect = gl.canvas.getBoundingClientRect();
      const id = gl.scene.pick(event.clientX - rect.left, event.clientY - rect.top);
      if (id !== null && dealt()) screen.querySelector<HTMLButtonElement>(`button.hand-tile[data-tile="${id}"]`)?.click();
    };
    if (!reuse && typeof ResizeObserver !== "undefined") {
      gl.observer ??= new ResizeObserver(([entry]) => {
        const { width, height } = entry.contentRect;
        gl.scene.observedVisible = width > 0 && height > 0;
        if (!gl.scene.observedVisible) return;
        requestAnimationFrame(() => {
          if (stage !== gl || !gl.canvas.isConnected || !gl.scene.observedVisible) return;
          gl.scene.resize(Math.round(width), Math.round(height));
          placeAcross?.();
        });
      });
      gl.observer.disconnect();
      gl.observer.observe(gl.canvas);
    }
  } else {
    screen.append(fallbackBoard(view, state, equippedCosmetics), actions);
    screen.classList.toggle("dealing", !dealt());
  }
  const autoPlay = () => {
    clearTimeout(shell.scheduled);
    const action = autoActionFor(view, settings);
    if (!dealt()) { shell.scheduled = setTimeout(() => { if (screen.isConnected) autoPlay(); }, 200); return; }
    if (!action || state.pending) return;
    // Let the draw show briefly. main.ts rejects actions from an older view.
    shell.scheduled = setTimeout(() => { if (screen.isConnected) send({ type: "act", action }); }, 350);
  };
  quickChanged = key => {
    if (key === "autoSort") actions.refresh();
    else autoPlay();
  };
  if (!reuse) addControls(screen, shell, settings);
  syncSeatEmotes(screen, state.lastEmote);
  autoPlay();
  if (debug === "cutin") screen.append(debugCutIns(view, state));
  if (debug === "draw" || /^win[1-5]$/.test(debug)) screen.append(debugPresentation(debug, view, state));
  return screen;
}
