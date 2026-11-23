import { afterEach, expect, test, vi } from "vitest";
import type { Event } from "../protocol/Event";
import type { ServerMsg } from "../protocol/ServerMsg";
import { dealtEvent, dealtView, winEvent } from "../scene/fixtures";

class Socket {
  static OPEN = 1;
  static current: Socket;
  readyState = 1;
  onmessage?: (event: { data: string }) => void;
  send = vi.fn();
  constructor() { Socket.current = this; }
  receive(msg: ServerMsg) { this.onmessage?.({ data: JSON.stringify(msg) }); }
  update(events: Event[], view = dealtView()) {
    this.receive({
      type: "update", view, events,
      timer: { acting: [], turn_ms_left: [0, 0, 0, 0], reserve_ms_left: [0, 0, 0, 0] },
    });
  }
}

const confirm = () => document.querySelector<HTMLButtonElement>(".hand-result button");
const sentReady = () => Socket.current.send.mock.calls.filter(([text]) => JSON.parse(text).type === "next_round");

async function connect() {
  vi.resetModules();
  vi.useFakeTimers();
  vi.stubGlobal("WebSocket", Socket);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
  vi.doMock("../wasm/engine_wasm.js", () => ({ default: async () => {}, engine_version: () => "test" }));
  localStorage.setItem("trickcal.notice.v1", "1");
  document.body.innerHTML = '<div id="app"></div>';
  await import("../main");
  return Socket.current;
}

async function playWin() {
  const socket = await connect();
  socket.update([dealtEvent]);
  await vi.advanceTimersByTimeAsync(0);
  socket.update([winEvent(0)]);
  return socket;
}

const draw: Event = {
  Draw: {
    tenpai: [false, false, false, false], hands: [[], [], [], []],
    deltas: [0, 0, 0, 0], scores_after: [25000, 25000, 25000, 25000],
  },
};

afterEach(() => {
  localStorage.clear();
  sessionStorage.clear();
  document.body.replaceChildren();
  vi.clearAllTimers();
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
  vi.doUnmock("../wasm/engine_wasm.js");
});

test("next_round not sent before presentation done", async () => {
  await playWin();
  await vi.advanceTimersByTimeAsync(1799);
  expect(confirm()).toBeNull();
  expect(sentReady()).toHaveLength(0);
  await vi.advanceTimersByTimeAsync(1);
  expect(confirm()).not.toBeNull();
  await vi.advanceTimersByTimeAsync(14999);
  expect(sentReady()).toHaveLength(0);
  await vi.advanceTimersByTimeAsync(1);
  expect(sentReady()).toHaveLength(1);
  await vi.advanceTimersByTimeAsync(15000);
  expect(sentReady()).toHaveLength(1);
});

test("single win per update readies once", async () => {
  await playWin();
  await vi.advanceTimersByTimeAsync(1800);
  const button = confirm()!;
  button.click();
  button.click();
  await vi.advanceTimersByTimeAsync(15000);
  expect(sentReady()).toHaveLength(1);
});

test.each(["confirm", "timeout"])("last hand shows presentation then standings without next_round (%s)", async mode => {
  const socket = await connect();
  socket.update([dealtEvent]);
  await vi.advanceTimersByTimeAsync(0);
  socket.update([mode === "confirm" ? winEvent(0) : draw]);
  socket.receive({ type: "game_over", seed_hex: "00", result: {
    final_scores: [31000, 19000, 25000, 25000], leftover_deposits: 0,
    ranks: [1, 4, 2, 3], placement_points: [16, -16, 5, -5],
  } });
  await vi.advanceTimersByTimeAsync(1799);
  expect(document.querySelector(".table-screen")).not.toBeNull();
  expect(document.querySelector(".round-presentation")).not.toBeNull();
  expect(confirm()).toBeNull();
  expect(document.querySelector(".game-over")).toBeNull();
  await vi.advanceTimersByTimeAsync(1);
  expect(confirm()).not.toBeNull();
  expect(document.querySelector(".table-screen")).not.toBeNull();
  if (mode === "confirm") confirm()!.click();
  else {
    await vi.advanceTimersByTimeAsync(14999);
    expect(document.querySelector(".game-over")).toBeNull();
    await vi.advanceTimersByTimeAsync(1);
  }
  expect(document.querySelector(".game-over")).not.toBeNull();
  expect(confirm()).toBeNull();
  expect(sentReady()).toHaveLength(0);
});

test("reconnect keeps a known result without replaying or restarting its deadline", async () => {
  const socket = await playWin();
  await vi.advanceTimersByTimeAsync(2800);
  socket.update([]);
  await vi.advanceTimersByTimeAsync(13999);
  expect(confirm()).not.toBeNull();
  expect(document.querySelector(".round-presentation")).toBeNull();
  expect(sentReady()).toHaveLength(0);
  await vi.advanceTimersByTimeAsync(1);
  expect(sentReady()).toHaveLength(1);
});

test("reconnect without history offers manual ready and doesn't replay the hand", async () => {
  const socket = await connect();
  socket.update([]);
  await vi.advanceTimersByTimeAsync(15000);
  expect(sentReady()).toHaveLength(0);
  expect(document.querySelector(".round-presentation")).toBeNull();
  const button = document.querySelector<HTMLButtonElement>(".reconnect-ready")!;
  expect(button.textContent).toBe("다음 국 준비");
  button.click();
  button.click();
  expect(sentReady()).toHaveLength(1);
});

test("a new deal cancels the result timer", async () => {
  const socket = await playWin();
  await vi.advanceTimersByTimeAsync(1800);
  expect(confirm()).not.toBeNull();
  socket.update([dealtEvent], dealtView({ honba: 1 }));
  await vi.advanceTimersByTimeAsync(15000);
  expect(confirm()).toBeNull();
  expect(sentReady()).toHaveLength(0);
});
