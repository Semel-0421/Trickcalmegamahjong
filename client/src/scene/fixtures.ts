import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";

const ids = (from: number, n: number) => Array.from({ length: n }, (_, i) => from + i);

export const dealtEvent: Event = {
  Dealt: { dealer: 0, hands: [ids(0, 14), ids(20, 13), ids(40, 13), ids(60, 13)], dora_indicator: 100 },
};

/** My view (seat 0, dealer) right after the deal: 14 + 13 + 13 + 13 tiles, 69 left in the live wall. */
export function dealtView(over: Partial<PlayerView> = {}): PlayerView {
  return {
    seat: 0,
    dealer: 0,
    my_hand: ids(0, 13),
    my_draw: 13,
    others_hand_sizes: [14, 13, 13, 13],
    melds: [[], [], [], []],
    rivers: [[], [], [], []],
    riichi: [false, false, false, false],
    dora_indicators: [100],
    scores: [25000, 25000, 25000, 25000],
    deposits: 0,
    honba: 0,
    round: [27, 1],
    wall_remaining: 69, wall_break: { seat: 0, stacks: 7 },
    legal_actions: [],
    sp: [0, 0, 0, 0],
    uses_left: [null, null, null, null],
    effects: [],
    ...over,
  };
}

export function winEvent(winner: number): Event {
  return {
    Win: {
      winner, from: 1, win_tile: 5, hand: [], melds: [],
      result: { yaku: [["Riichi", 1]], dora: 0, red: 0, ura: 0, honba_han: 0, han: 1, fu: 30, base: 240 },
      ura_indicators: [], dealer: 0, honba: 0, deposits: 0, pao: [],
      deltas: [0, 0, 0, 0], scores_after: [25000, 25000, 25000, 25000],
    },
  };
}
