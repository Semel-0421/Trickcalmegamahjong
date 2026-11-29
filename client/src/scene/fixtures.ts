import type { Event } from "../protocol/Event";
import type { PlayerView } from "../protocol/PlayerView";
import type { Yaku } from "../protocol/Yaku";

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

/** A Win event with the given yaku (yakuman fixtures for plan 20 task 9a). */
export function yakumanWin(yaku: [Yaku, number][], hand: number[], winTile: number, winner = 0): Event {
  const han = yaku.reduce((sum, [, h]) => sum + h, 0);
  return {
    Win: {
      winner, from: null, win_tile: winTile, hand, melds: [],
      result: { yaku, dora: 0, red: 0, ura: 0, honba_han: 0, han, fu: 30, base: 8000 * (han / 13) },
      ura_indicators: [], dealer: 0, honba: 0, deposits: 0, pao: [],
      deltas: [48000, -16000, -16000, -16000], scores_after: [73000, 9000, 9000, 9000],
    },
  };
}

const kinds = (list: number[]) => list.map(kind => kind * 4);
/** Kokushi: 13 orphans plus a second 1m; the pair tile wins. */
export const kokushiHand = [...kinds([0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33]), 1];
/** Daisangen: three dragon triplets, a 5m-6m-7m run and a 2p pair. */
export const daisangenHand = kinds([31, 31, 31, 32, 32, 32, 33, 33, 33, 4, 5, 6, 10, 10]).map((id, i) => id + (i < 9 ? i % 3 : 0) + (i === 13 ? 1 : 0));
/** Daichisei: seven honor pairs. */
export const daichiseiHand = kinds([27, 27, 28, 28, 29, 29, 30, 30, 31, 31, 32, 32, 33, 33]).map((id, i) => id + (i % 2));

export const kokushiWin = yakumanWin([["Kokushi13", 13]], kokushiHand, 1);
/** 대삼원: a standard yakuman with no theme clip of its own. */
export const daisangenWin = yakumanWin([["Daisangen", 13]], daisangenHand, daisangenHand[13]);
export const doubleYakumanWin = yakumanWin([["Daisangen", 13], ["Tsuuiisou", 13]], daisangenHand, daisangenHand[13]);
/** 대삼원 + 대차륜: the excluded local yakuman is named on the title card too. */
export const doubleWithLocalWin = yakumanWin([["Daisangen", 13], ["Daisharin", 13]], daisangenHand, daisangenHand[13]);
/** 대차륜: a local yakuman with no yakuman presentation. */
export const daisharinWin = yakumanWin([["Daisharin", 13]], daisangenHand, daisangenHand[13]);
export const daichiseiWin = yakumanWin([["Daichisei", 26]], daichiseiHand, daichiseiHand[13]);

/** Winner (seat 0) apostle per fixture; each has art under public/apostles. */
export const yakumanFixtureApostle: Record<string, string> = {
  kokushiWin: "디아나(왕년)", daisangenWin: "다야(퓨어샤인)", doubleYakumanWin: "실비아", doubleWithLocalWin: "실비아",
  daisharinWin: "벨라", daichiseiWin: "요미",
};
