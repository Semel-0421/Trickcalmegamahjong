import { createHash, webcrypto } from "node:crypto";
import { afterEach, expect, test, vi } from "vitest";
import { Net, SESSION_KEY } from "./net";
import { initialState, reduce, verifyReveal } from "./state";
import type { Event } from "./protocol/Event";
import type { PlayerView } from "./protocol/PlayerView";
import type { RoomInfo } from "./protocol/RoomInfo";
import type { ServerMsg } from "./protocol/ServerMsg";

const empty = { nickname: null, kind: "empty", apostle: null, personality: null } as const;
const room: RoomInfo = {
  code: "ABCDEF", length: "Tonpuu", host: 0, started: false, public: false, locked: false,
  seats: [{ nickname: "호스트", kind: "human", apostle: null, personality: null }, empty, empty, empty],
};
const joined = { type: "joined", code: room.code, token: "token", seat: 0, room } as const;
const view: PlayerView = {
  seat: 0, my_hand: [], my_draw: null, others_hand_sizes: [0, 0, 0, 0],
  melds: [[], [], [], []], rivers: [[], [], [], []], riichi: [false, false, false, false],
  scores: [25, 25, 25, 25], dora_indicators: [], round: [27, 1],
  deposits: 0, honba: 0, wall_remaining: 0, legal_actions: [],
  sp: [0, 0, 0, 0], uses_left: [null, null, null, null], effects: [],
};
const update: Extract<ServerMsg, { type: "update" }> = {
  type: "update", view, events: [],
  timer: { acting: [], turn_ms_left: [0, 0, 0, 0], reserve_ms_left: [0, 0, 0, 0] },
};
const win: Event = { Win: {
  winner: 0, from: 1, win_tile: 1, hand: [1], melds: [], ura_indicators: [],
  dealer: 0, honba: 0, deposits: 0, pao: [], deltas: [3, -3, 0, 0],
  scores_after: [28, 22, 25, 25],
  result: { yaku: [], dora: 0, red: 0, ura: 0, honba_han: 0, han: 1, fu: 30, base: 240 },
} };

afterEach(() => {
  sessionStorage.clear();
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

test("joined, room, started and update progress screens", () => {
  const waiting = reduce(initialState, joined);
  expect(waiting).toMatchObject({ screen: "room", nickname: "호스트", token: "token", seat: 0 });
  expect(reduce(waiting, { type: "room", ...room, started: true }).room?.started).toBe(true);
  const started = reduce(waiting, { type: "started" });
  expect(reduce({ ...started, pending: true }, update)).toMatchObject({
    screen: "table", view, timer: update.timer, pending: false,
  });
});

test("reconnect update restores the table directly", () => {
  const result = reduce(reduce(initialState, { type: "room", ...room, started: true }), update);
  expect(result).toMatchObject({ screen: "table", seat: 0, nickname: "호스트" });
});

test("win uses settled scores and next deal dismisses the result", () => {
  const before = reduce(initialState, update);
  const result = reduce(before, { ...update, events: [win] });
  expect(result.handResult).toMatchObject({ event: win, after: [28, 22, 25, 25] });
  expect(reduce(result, update).handResult).toBe(result.handResult);
  const deal: Event = { Dealt: { dealer: 1, hands: [[], [], [], []], dora_indicator: 0 } };
  expect(reduce(result, { ...update, events: [deal] }).handResult).toBeUndefined();
});

test("draw stores the result and keeps only 200 events", () => {
  const draw: Event = { Draw: {
    tenpai: [false, false, false, false], hands: [[], [], [], []],
    deltas: [0, 0, 0, 0], scores_after: view.scores,
  } };
  const result = reduce(initialState, { ...update, events: [...Array(201).fill(win), draw] });
  expect(result.log).toHaveLength(200);
  expect(result.handResult?.event).toEqual(draw);
});

test("reveal mismatch sets an error and matching bytes verify", async () => {
  const reveal = { type: "wall_reveal", round_index: 0, notation: "abc", salt_hex: "0102" } as const;
  const hash_hex = createHash("sha256").update(Buffer.from([1, 2])).update("abc").digest("hex");
  const commit = { type: "wall_commit", round_index: 0, hash_hex } as const;
  const state = reduce(initialState, commit);
  expect(reduce(state, reveal).verification[0]).toBe("unavailable");
  const subtle = webcrypto.subtle as unknown as SubtleCrypto;
  expect((await verifyReveal(state, reveal, subtle)).verification[0]).toBe("matched");
  const bad = await verifyReveal(state, { ...reveal, notation: "abd" }, subtle);
  expect(bad.verification[0]).toBe("mismatch");
  expect(bad.error).toBeTruthy();
});

test("error keeps view and game over stores final standings", () => {
  const table = reduce(initialState, update);
  const error = reduce({ ...table, pending: true }, { type: "error", code: "room_full", message: "" });
  expect(error).toMatchObject({ view, pending: false, error: "방이 가득 찼습니다." });
  const result = { final_scores: view.scores, ranks: [1, 2, 3, 4], placement_points: [0, 0, 0, 0], leftover_deposits: 0 } satisfies Extract<ServerMsg, { type: "game_over" }>["result"];
  const over = reduce(error, { type: "game_over", result, seed_hex: "ab" });
  expect(over).toMatchObject({ screen: "gameover", game: { result, seedHex: "ab" } });
  expect(reduce(over, { type: "pong" })).toBe(over);
});

test("joined saves the session and a replacement socket reconnects", () => {
  vi.useFakeTimers();
  const sockets: Socket[] = [];
  class Socket {
    static OPEN = 1;
    readyState = 1;
    onopen?: () => void;
    onclose?: () => void;
    onmessage?: (ev: { data: string }) => void;
    send = vi.fn();
    close = vi.fn();
    constructor() { sockets.push(this); }
  }
  vi.stubGlobal("WebSocket", Socket);
  const receive = vi.fn();
  const net = new Net(receive);
  net.connect("ws://localhost/ws");
  sockets[0].onopen?.();
  sockets[0].onmessage?.({ data: JSON.stringify(joined) });
  expect(JSON.parse(sessionStorage.getItem(SESSION_KEY)!)).toEqual({
    code: room.code, token: "token", seat: 0,
  });
  vi.advanceTimersByTime(20_000);
  expect(sockets[0].send).toHaveBeenCalledWith('{"type":"ping"}');
  sockets[0].onclose?.();
  vi.advanceTimersByTime(1_000);
  sockets[1].onopen?.();
  expect(sockets[1].send).toHaveBeenCalledWith('{"type":"reconnect","code":"ABCDEF","token":"token"}');
  net.close();
});
