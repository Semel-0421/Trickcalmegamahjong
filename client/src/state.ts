import type { ApostleInfo } from "./protocol/ApostleInfo";
import type { BoardRoom } from "./protocol/BoardRoom";
import type { Event } from "./protocol/Event";
import type { GameResult } from "./protocol/GameResult";
import type { PlayerView } from "./protocol/PlayerView";
import type { RoomInfo } from "./protocol/RoomInfo";
import type { Seat } from "./protocol/Seat";
import type { ServerMsg } from "./protocol/ServerMsg";
import type { TimerInfo } from "./protocol/TimerInfo";
import { errorText } from "./toast";
import { advanceProfiles, type ProfilePresentation } from "./profile-motion";

export type HandResult = {
  event: Extract<Event, { Win: unknown } | { Draw: unknown }>;
  before?: number[];
  after: number[];
};

export type EmoteEvent = {
  seat: number;
  emote: number;
  seq: number;
};

export type AppState = {
  board: BoardRoom[];
  catalog: ApostleInfo[];
  screen: "lobby" | "room" | "table" | "gameover";
  nickname: string;
  lastApostle?: string;
  room?: RoomInfo;
  seat?: Seat;
  token?: string;
  view?: PlayerView;
  timer?: TimerInfo;
  log: Event[];
  profiles: ProfilePresentation;
  handResult?: HandResult;
  game?: { result: GameResult; seedHex: string };
  commits: Record<number, string>;
  verification: Record<number, "matched" | "mismatch" | "unavailable">;
  lastEmote: EmoteEvent | null;
  pending: boolean;
  error?: string;
};

export const initialState: AppState = {
  profiles: { motions: {}, abilities: [] },
  board: [], catalog: [],
  screen: "lobby", nickname: "", log: [], commits: {}, verification: {}, lastEmote: null, pending: false,
};

type EmoteListener = (emote: EmoteEvent) => void;
const emoteListeners = new Set<EmoteListener>();

export function subscribeEmotes(listener: EmoteListener): () => void {
  emoteListeners.add(listener);
  return () => { emoteListeners.delete(listener); };
}

export function reduce(state: AppState, msg: ServerMsg, now = Date.now()): AppState {
  switch (msg.type) {
    case "joined":
      return {
        ...initialState, catalog: state.catalog, room: msg.room, seat: msg.seat, token: msg.token,
        nickname: msg.room.seats[msg.seat].nickname ?? "", lastApostle: state.lastApostle, screen: "room",
      };
    case "room": {
      const { type, ...room } = msg;
      return { ...state, room, screen: state.game ? "gameover" : room.started ? "table" : "room" };
    }
    case "started":
      return { ...state, screen: "table", pending: false };
    case "update": {
      let handResult = state.handResult;
      for (const event of msg.events) {
        if ("Dealt" in event) handResult = undefined;
        if ("Win" in event || "Draw" in event) {
          handResult = {
            event, before: state.view?.scores,
            after: ("Win" in event ? event.Win : event.Draw).scores_after,
          };
        }
      }
      return {
        ...state, screen: state.game ? "gameover" : "table",
        seat: msg.view.seat, view: msg.view, timer: msg.timer, pending: false,
        nickname: state.room?.seats[msg.view.seat].nickname ?? state.nickname,
        log: state.log.concat(msg.events).slice(-200), handResult,
        profiles: advanceProfiles(state.profiles, msg.events, now),
      };
    }
    case "wall_commit":
      return { ...state, commits: { ...state.commits, [msg.round_index]: msg.hash_hex } };
    case "wall_reveal":
      return { ...state, verification: { ...state.verification, [msg.round_index]: "unavailable" } };
    case "error":
      return { ...state, error: errorText[msg.code], pending: false };
    case "game_over":
      return { ...state, screen: "gameover", game: { result: msg.result, seedHex: msg.seed_hex } };
    case "board":
      return { ...state, board: msg.rooms };
    case "catalog":
      return { ...state, catalog: msg.apostles };
    case "emote": {
      const lastEmote: EmoteEvent = {
        seat: msg.seat,
        emote: msg.emote,
        seq: (state.lastEmote?.seq ?? 0) + 1,
      };
      for (const listener of emoteListeners) listener(lastEmote);
      return { ...state, lastEmote };
    }
    case "pong":
      return state;
  }
}

export async function verifyReveal(
  state: AppState,
  msg: Extract<ServerMsg, { type: "wall_reveal" }>,
  subtle = globalThis.crypto?.subtle,
): Promise<AppState> {
  const next = reduce(state, msg);
  const expected = state.commits[msg.round_index];
  if (!subtle || !expected || !/^(?:[0-9a-f]{2})+$/i.test(msg.salt_hex)) return next;

  const salt = msg.salt_hex.match(/../g)!.map(pair => Number.parseInt(pair, 16));
  const notation = new TextEncoder().encode(msg.notation);
  const input = new Uint8Array(salt.length + notation.length);
  input.set(salt);
  input.set(notation, salt.length);
  const digest = await subtle.digest("SHA-256", input).catch(() => undefined);
  if (!digest) return next;
  const actual = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
  const matched = actual === expected;
  return {
    ...next, error: matched ? next.error : "패산 검증에 실패했습니다.",
    verification: { ...next.verification, [msg.round_index]: matched ? "matched" : "mismatch" },
  };
}
