//! Per-seat profile statistics counted from a match's engine events (spec 30, sections 7 and 9a).

use engine::{event::Event, hand::Meld, tile::TileId, win::WinResult, yaku::Yaku};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Everything counted for one seat over one match. Stored as JSON by later stages.
#[derive(Default, Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SeatCounters {
    pub rounds: i64,
    pub riichi: i64,
    pub call_rounds: i64,
    pub wins: i64,
    pub wins_ron: i64,
    pub wins_tsumo: i64,
    pub wins_riichi: i64,
    pub wins_dama: i64,
    pub wins_open: i64,
    pub ron_riichi: i64,
    pub ron_dama: i64,
    pub ron_open: i64,
    pub tsumo_riichi: i64,
    pub tsumo_dama: i64,
    pub tsumo_open: i64,
    pub riichi_won: i64,
    pub ippatsu_wins: i64,
    pub draw_rounds: i64,
    pub win_points: i64,
    pub deal_ins: i64,
    pub deal_in_points: i64,
    pub max_deal_in: i64,
    pub max_renchan: i64,
    pub win_draw_turns: i64,
    pub han_buckets: BTreeMap<String, i64>,
    pub yaku: BTreeMap<String, i64>,
}

/// A win that reached 13 han without any yakuman yaku, kept for balance checks.
#[derive(Clone, Debug, Serialize)]
pub struct HighHanWin {
    pub seat: usize,
    pub han: u32,
    pub fu: u32,
    pub points: i64,
    pub yaku: Vec<(String, u32)>,
    pub hand: Vec<TileId>,
    pub melds: Vec<Meld>,
}

/// Yakuman multiples of a result: each yaku worth 13 han or more counts han / 13.
fn yakuman_multiple(result: &WinResult) -> u32 {
    result
        .yaku
        .iter()
        .filter(|&&(_, h)| h >= 13)
        .map(|&(_, h)| h / 13)
        .sum()
}

/// Fixed han bucket key of a win.
pub fn han_bucket(result: &WinResult) -> &'static str {
    match yakuman_multiple(result) {
        0 => {}
        1 => return "yakuman",
        _ => return "double_yakuman",
    }
    match result.han {
        13.. => "han13",
        11..=12 => "sanbaiman",
        8..=10 => "baiman",
        6..=7 => "haneman",
        5 => "mangan",
        _ if result.base >= 2000 => "mangan",
        4 => "4",
        3 => "3",
        2 => "2",
        _ => "1",
    }
}

fn yaku_key(y: Yaku) -> String {
    match serde_json::to_value(y) {
        Ok(serde_json::Value::String(s)) => s,
        _ => format!("{y:?}"),
    }
}

fn points(v: i128) -> i64 {
    i64::try_from(v).unwrap_or(if v < 0 { i64::MIN } else { i64::MAX })
}

#[derive(Default, Clone, Debug)]
struct RoundState {
    riichi: [bool; 4],
    called: [bool; 4],
    draws: [i64; 4],
    /// Points each seat lost by ron this round (one deal-in per seat, points summed).
    deal_in: [Option<i64>; 4],
}

#[derive(Default, Clone, Debug)]
pub struct MatchStatsTracker {
    seats: [SeatCounters; 4],
    round: RoundState,
    last_dealer: Option<usize>,
    streak: i64,
    high_han: Vec<HighHanWin>,
}

impl MatchStatsTracker {
    pub fn counters(&self, seat: usize) -> &SeatCounters {
        &self.seats[seat]
    }

    pub fn high_han_wins(&self) -> &[HighHanWin] {
        &self.high_han
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn observe_events(&mut self, events: &[Event]) {
        for event in events {
            self.observe(event);
        }
    }

    fn observe(&mut self, event: &Event) {
        match event {
            Event::Dealt { dealer, .. } => {
                self.round = RoundState::default();
                for c in &mut self.seats {
                    c.rounds += 1;
                }
                let dealer = dealer.0 as usize;
                self.streak = if self.last_dealer == Some(dealer) {
                    self.streak + 1
                } else {
                    0
                };
                self.last_dealer = Some(dealer);
                let c = &mut self.seats[dealer];
                c.max_renchan = c.max_renchan.max(self.streak);
            }
            // Other seats' draws arrive as `DrewHidden` in a seat-filtered log.
            Event::Drew { seat, .. } | Event::DrewHidden { seat } => {
                self.round.draws[seat.0 as usize] += 1
            }
            Event::Called { seat, meld } => {
                let i = seat.0 as usize;
                if !matches!(meld, Meld::Ankan { .. }) && !self.round.called[i] {
                    self.round.called[i] = true;
                    self.seats[i].call_rounds += 1;
                }
            }
            Event::RiichiAccepted { seat } => {
                let i = seat.0 as usize;
                if !self.round.riichi[i] {
                    self.round.riichi[i] = true;
                    self.seats[i].riichi += 1;
                }
            }
            Event::Win {
                winner,
                from,
                hand,
                melds,
                result,
                deposits,
                deltas,
                ..
            } => self.observe_win(
                winner.0 as usize,
                from.map(|s| s.0 as usize),
                hand,
                melds,
                result,
                *deposits,
                deltas,
            ),
            Event::Draw { .. } => {
                for c in &mut self.seats {
                    c.draw_rounds += 1;
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn observe_win(
        &mut self,
        w: usize,
        from: Option<usize>,
        hand: &[TileId],
        melds: &[Meld],
        result: &WinResult,
        deposits: i128,
        deltas: &[i128; 4],
    ) {
        let win_points = points(deltas[w] - deposits);
        let ron = from.is_some();
        let riichi = self.round.riichi[w];
        let open = !riichi && self.round.called[w];
        let bucket = han_bucket(result);
        let draws = self.round.draws[w];

        let c = &mut self.seats[w];
        c.wins += 1;
        c.win_points = c.win_points.saturating_add(win_points);
        c.win_draw_turns += draws;
        match (ron, riichi, open) {
            (true, true, _) => c.ron_riichi += 1,
            (true, false, true) => c.ron_open += 1,
            (true, false, false) => c.ron_dama += 1,
            (false, true, _) => c.tsumo_riichi += 1,
            (false, false, true) => c.tsumo_open += 1,
            (false, false, false) => c.tsumo_dama += 1,
        }
        if ron {
            c.wins_ron += 1;
        } else {
            c.wins_tsumo += 1;
        }
        match (riichi, open) {
            (true, _) => {
                c.wins_riichi += 1;
                c.riichi_won += 1;
            }
            (false, true) => c.wins_open += 1,
            (false, false) => c.wins_dama += 1,
        }
        *c.han_buckets.entry(bucket.to_string()).or_default() += 1;
        for &(y, _) in &result.yaku {
            *c.yaku.entry(yaku_key(y)).or_default() += 1;
            if y == Yaku::Ippatsu {
                c.ippatsu_wins += 1;
            }
        }
        for (key, n) in [
            ("dora", result.dora),
            ("ura", result.ura),
            ("red", result.red),
        ] {
            if n > 0 {
                *c.yaku.entry(key.to_string()).or_default() += i64::from(n);
            }
        }

        if bucket == "han13" {
            self.high_han.push(HighHanWin {
                seat: w,
                han: result.han,
                fu: result.fu,
                points: win_points,
                yaku: result.yaku.iter().map(|&(y, h)| (yaku_key(y), h)).collect(),
                hand: hand.to_vec(),
                melds: melds.to_vec(),
            });
        }

        if let Some(f) = from {
            let lost = points(-deltas[f]);
            let first = self.round.deal_in[f].is_none();
            let total = self.round.deal_in[f].unwrap_or(0).saturating_add(lost);
            self.round.deal_in[f] = Some(total);
            let fc = &mut self.seats[f];
            if first {
                fc.deal_ins += 1;
            }
            fc.deal_in_points = fc.deal_in_points.saturating_add(lost);
            fc.max_deal_in = fc.max_deal_in.max(total);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::tile::Seat;

    fn result(yaku: Vec<(Yaku, u32)>, han: u32, fu: u32) -> WinResult {
        WinResult {
            yaku,
            dora: 0,
            red: 0,
            ura: 0,
            honba_han: 0,
            han,
            fu,
            base: i128::from(fu) << (han + 2),
            wait: None,
            kotsu: 0,
            shuntsu: 0,
            bodies: vec![],
        }
    }

    fn dealt(dealer: u8) -> Event {
        Event::Dealt {
            dealer: Seat(dealer),
            hands: [vec![], vec![], vec![], vec![]],
            dora_indicator: TileId(0),
        }
    }

    fn win(winner: u8, from: Option<u8>, r: WinResult, deposits: i128, deltas: [i128; 4]) -> Event {
        Event::Win {
            winner: Seat(winner),
            from: from.map(Seat),
            win_tile: TileId(0),
            hand: vec![],
            melds: vec![],
            result: r,
            ura_indicators: vec![],
            dealer: Seat(0),
            honba: 0,
            deposits,
            pao: vec![],
            deltas,
            scores_after: [0; 4],
        }
    }

    fn pon(seat: u8) -> Event {
        Event::Called {
            seat: Seat(seat),
            meld: Meld::Pon {
                tiles: [TileId(0), TileId(1), TileId(2)],
                called: TileId(2),
                from: Seat(1),
            },
        }
    }

    fn track(events: &[Event]) -> MatchStatsTracker {
        let mut t = MatchStatsTracker::default();
        t.observe_events(events);
        t
    }

    #[test]
    fn riichi_ron_win_counts() {
        let t = track(&[
            dealt(0),
            Event::RiichiAccepted { seat: Seat(0) },
            win(
                0,
                Some(2),
                result(vec![(Yaku::Riichi, 1)], 4, 30),
                0,
                [8000, 0, -8000, 0],
            ),
        ]);
        let a = t.counters(0);
        assert_eq!(
            (a.rounds, a.riichi, a.wins, a.wins_ron, a.wins_riichi),
            (1, 1, 1, 1, 1)
        );
        assert_eq!((a.ron_riichi, a.riichi_won, a.win_points), (1, 1, 8000));
        let b = t.counters(2);
        assert_eq!(
            (b.deal_ins, b.deal_in_points, b.max_deal_in),
            (1, 8000, 8000)
        );
    }

    #[test]
    fn dama_and_open_classification() {
        let t = track(&[
            dealt(0),
            win(
                0,
                None,
                result(vec![(Yaku::MenzenTsumo, 1)], 1, 30),
                0,
                [3000, -1000, -1000, -1000],
            ),
            dealt(0),
            pon(1),
            win(
                1,
                Some(2),
                result(vec![(Yaku::Tanyao, 1)], 1, 30),
                0,
                [0, 1000, -1000, 0],
            ),
            dealt(0),
            Event::Called {
                seat: Seat(3),
                meld: Meld::Ankan {
                    tiles: [TileId(0), TileId(1), TileId(2), TileId(3)],
                },
            },
        ]);
        let a = t.counters(0);
        assert_eq!((a.wins_dama, a.tsumo_dama), (1, 1));
        let b = t.counters(1);
        assert_eq!((b.call_rounds, b.wins_open, b.ron_open), (1, 1, 1));
        assert_eq!(t.counters(3).call_rounds, 0);
    }

    #[test]
    fn deposits_excluded_from_win_points() {
        let t = track(&[
            dealt(0),
            win(
                0,
                None,
                result(vec![], 1, 30),
                1000,
                [9300, -3100, -3100, -3100],
            ),
        ]);
        assert_eq!(t.counters(0).win_points, 8300);
    }

    #[test]
    fn huge_points_saturate() {
        let big = i128::from(i64::MAX);
        let t = track(&[
            dealt(0),
            win(0, Some(3), result(vec![], 1, 30), 0, [big, 0, 0, -big]),
            win(0, Some(3), result(vec![], 1, 30), 0, [big, 0, 0, -big]),
        ]);
        assert_eq!(t.counters(0).win_points, i64::MAX);
        let c = t.counters(3);
        assert_eq!((c.deal_in_points, c.max_deal_in), (i64::MAX, i64::MAX));
    }

    #[test]
    fn double_ron_counts_one_deal_in() {
        let t = track(&[
            dealt(0),
            win(0, Some(3), result(vec![], 2, 30), 0, [3900, 0, 0, -3900]),
            win(1, Some(3), result(vec![], 2, 30), 0, [0, 2000, 0, -2000]),
        ]);
        let c = t.counters(3);
        assert_eq!(
            (c.deal_ins, c.deal_in_points, c.max_deal_in),
            (1, 5900, 5900)
        );
    }

    #[test]
    fn exhaustive_draw_counts() {
        let t = track(&[
            dealt(0),
            Event::Draw {
                tenpai: [false; 4],
                hands: [vec![], vec![], vec![], vec![]],
                deltas: [0; 4],
                scores_after: [0; 4],
            },
        ]);
        for s in 0..4 {
            assert_eq!(t.counters(s).draw_rounds, 1);
        }
    }

    #[test]
    fn ippatsu_and_dora_counts() {
        let mut r = result(vec![(Yaku::Riichi, 1), (Yaku::Ippatsu, 1)], 6, 30);
        r.dora = 2;
        r.red = 1;
        r.ura = 1;
        let t = track(&[
            dealt(0),
            Event::RiichiAccepted { seat: Seat(0) },
            win(0, None, r, 0, [6000, -2000, -2000, -2000]),
        ]);
        let a = t.counters(0);
        assert_eq!(a.ippatsu_wins, 1);
        assert_eq!(a.yaku["dora"], 2);
        assert_eq!(a.yaku["red"], 1);
        assert_eq!(a.yaku["ura"], 1);
        assert_eq!(a.yaku["Riichi"], 1);
    }

    #[test]
    fn han_bucket_edges() {
        assert_eq!(han_bucket(&result(vec![], 4, 30)), "4");
        assert_eq!(han_bucket(&result(vec![], 3, 70)), "mangan");
        assert_eq!(han_bucket(&result(vec![], 5, 30)), "mangan");
        assert_eq!(han_bucket(&result(vec![], 6, 30)), "haneman");
        assert_eq!(han_bucket(&result(vec![], 8, 30)), "baiman");
        assert_eq!(han_bucket(&result(vec![], 11, 30)), "sanbaiman");
        assert_eq!(han_bucket(&result(vec![], 12, 30)), "sanbaiman");
        assert_eq!(
            han_bucket(&result(vec![(Yaku::Tanyao, 1)], 13, 30)),
            "han13"
        );
        assert_eq!(
            han_bucket(&result(vec![(Yaku::Tanyao, 1)], 20, 30)),
            "han13"
        );
        assert_eq!(
            han_bucket(&result(vec![(Yaku::Kokushi, 13)], 13, 30)),
            "yakuman"
        );
        assert_eq!(
            han_bucket(&result(vec![(Yaku::Kokushi13, 26)], 26, 30)),
            "double_yakuman"
        );
        assert_eq!(
            han_bucket(&result(
                vec![(Yaku::Kokushi, 13), (Yaku::Daisangen, 13)],
                26,
                30
            )),
            "double_yakuman"
        );
    }

    #[test]
    fn max_renchan_tracks_dealer_streak() {
        let t = track(&[dealt(1), dealt(1), dealt(1), dealt(2)]);
        assert_eq!(t.counters(1).max_renchan, 2);
        assert_eq!(t.counters(2).max_renchan, 0);
    }

    #[test]
    fn high_han_win_is_logged() {
        let t = track(&[
            dealt(0),
            win(
                0,
                None,
                result(vec![(Yaku::Tanyao, 1)], 13, 30),
                0,
                [1, -1, 0, 0],
            ),
            dealt(0),
            win(
                0,
                None,
                result(vec![(Yaku::Kokushi, 13)], 13, 30),
                0,
                [1, -1, 0, 0],
            ),
        ]);
        assert_eq!(t.high_han_wins().len(), 1);
        assert_eq!(t.high_han_wins()[0].seat, 0);
        assert_eq!(t.counters(0).han_buckets["han13"], 1);
    }

    #[test]
    fn round_state_resets_on_dealt() {
        let t = track(&[
            dealt(0),
            Event::RiichiAccepted { seat: Seat(0) },
            pon(0),
            win(1, Some(0), result(vec![], 2, 30), 0, [-2000, 2000, 0, 0]),
            dealt(0),
            win(
                0,
                None,
                result(vec![], 1, 30),
                0,
                [3000, -1000, -1000, -1000],
            ),
            dealt(0),
            win(1, Some(0), result(vec![], 2, 30), 0, [-2000, 2000, 0, 0]),
        ]);
        let a = t.counters(0);
        assert_eq!((a.riichi, a.call_rounds), (1, 1));
        assert_eq!((a.wins_dama, a.tsumo_dama), (1, 1));
        assert_eq!(a.deal_ins, 2);
    }

    #[test]
    fn win_draw_turns_counts_winner_draws() {
        let drew = |s: u8| Event::Drew {
            seat: Seat(s),
            tile: TileId(0),
        };
        let t = track(&[
            dealt(0),
            drew(0),
            drew(1),
            drew(2),
            drew(1),
            drew(3),
            drew(1),
            win(
                1,
                None,
                result(vec![], 1, 30),
                0,
                [-1000, 3000, -1000, -1000],
            ),
        ]);
        assert_eq!(t.counters(1).win_draw_turns, 3);
    }

    #[test]
    fn drew_hidden_counts_as_draw() {
        let hidden = |s: u8| Event::DrewHidden { seat: Seat(s) };
        let t = track(&[
            dealt(0),
            hidden(1),
            hidden(2),
            hidden(1),
            hidden(1),
            win(
                1,
                None,
                result(vec![], 1, 30),
                0,
                [-1000, 3000, -1000, -1000],
            ),
        ]);
        assert_eq!(t.counters(1).win_draw_turns, 3);
    }

    #[test]
    fn counters_parse_from_empty_json() {
        let c: SeatCounters = serde_json::from_str("{}").unwrap();
        assert_eq!(c, SeatCounters::default());
    }
}
