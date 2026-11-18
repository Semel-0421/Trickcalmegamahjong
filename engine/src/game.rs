//! A whole game: rounds in sequence, dealer rotation, honba, final result (09 sections 1, 11, 12).

use crate::action::{Action, ActionError};
use crate::event::Event;
use crate::round::Round;
use crate::rules::{GameLength, Rules, consts};
use crate::seed::{GameSeed, STREAM_WALL, round_rng};
use crate::settle::{settle_draw, settle_win};
use crate::tile::{Seat, TileKind};
use crate::wall::Wall;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct GameResult {
    /// Scores after leftover deposits went to 1st.
    pub final_scores: [i64; 4],
    /// Placement per seat, 1..=4.
    pub ranks: [u8; 4],
    /// `(score - 25,000,000) / 500,000 + uma`.
    pub placement_points: [f64; 4],
}

/// Final standings. Leftover deposits go to 1st; ties go to the seat closer to the first
/// dealer (seat 0).
pub fn finalize(scores: [i64; 4], deposits: i64) -> GameResult {
    let mut order: [usize; 4] = [0, 1, 2, 3];
    order.sort_by_key(|&i| (std::cmp::Reverse(scores[i]), i));
    let mut final_scores = scores;
    final_scores[order[0]] += deposits;
    let mut ranks = [0u8; 4];
    let mut placement_points = [0f64; 4];
    for (pos, &seat) in order.iter().enumerate() {
        ranks[seat] = pos as u8 + 1;
        placement_points[seat] = (final_scores[seat] - consts::START_SCORE) as f64
            / consts::PLACEMENT_DIVISOR as f64
            + consts::UMA[pos] as f64;
    }
    GameResult {
        final_scores,
        ranks,
        placement_points,
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    rules: Rules,
    seed: GameSeed,
    /// Rounds dealt so far minus one: 0 for the first round, +1 per round (renchan and draws too).
    round_index: u32,
    /// Notation of the current round's wall as dealt, for the commitment.
    wall_notation: String,
    pub(crate) round: Round,
    /// Round number from 0: wind = index / 4 (east, south), dealer seat = index % 4.
    index: u8,
    honba: u32,
    result: Option<GameResult>,
    opening: Vec<Event>,
}

impl Game {
    pub fn new(rules: Rules, seed: GameSeed) -> Game {
        let wall = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0));
        let wall_notation = wall.notation();
        let (round, opening) = Round::new(
            rules,
            wall,
            Seat(0),
            TileKind(27),
            0,
            [consts::START_SCORE; 4],
            0,
        );
        Game {
            rules,
            seed,
            round_index: 0,
            wall_notation,
            round,
            index: 0,
            honba: 0,
            result: None,
            opening,
        }
    }

    /// Server-only inputs of the current round's wall commitment: the round index and the
    /// wall notation as dealt. Never part of `PlayerView`.
    pub fn wall_commitment_inputs(&self) -> (u32, String) {
        (self.round_index, self.wall_notation.clone())
    }

    /// The events of the first deal (later deals are returned by `apply`).
    pub fn opening_events(&self) -> &[Event] {
        &self.opening
    }

    pub fn legal_actions(&self, seat: Seat) -> Vec<Action> {
        if self.result.is_some() {
            return Vec::new();
        }
        self.round.legal_actions(seat)
    }

    /// Apply an action. When it ends the round, the events include the next deal
    /// (`Dealt`, `Drew`) unless the game is over.
    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<Vec<Event>, ActionError> {
        if self.result.is_some() {
            return Err(ActionError::NotYourTurn);
        }
        let mut events = self.round.apply(seat, action)?;
        if let Some(outcome) = self.round.outcome().cloned() {
            events.extend(self.advance(&outcome));
        }
        Ok(events)
    }

    pub fn scores(&self) -> [i64; 4] {
        match &self.result {
            Some(r) => r.final_scores,
            None => self.round.scores(),
        }
    }

    /// Riichi sticks on the table, in points.
    pub fn deposits(&self) -> i64 {
        match self.result {
            Some(_) => 0,
            None => self.round.deposits(),
        }
    }

    pub fn honba(&self) -> u32 {
        self.honba
    }

    /// Round wind tile and dealer number 1..=4 (East 1 .. South 4).
    pub fn round_label(&self) -> (TileKind, u8) {
        (TileKind(27 + self.index / 4), self.index % 4 + 1)
    }

    pub fn dealer(&self) -> Seat {
        Seat(self.index % 4)
    }

    pub fn result(&self) -> Option<GameResult> {
        self.result
    }

    fn last_index(&self) -> u8 {
        match self.rules.length {
            GameLength::Hanchan => 7,
            GameLength::Tonpuu => 3,
        }
    }

    /// Settle the finished round and start the next one, or end the game.
    /// Returns the events of the next deal.
    fn advance(&mut self, outcome: &Event) -> Vec<Event> {
        let dealer = self.dealer();
        let base = self.round.scores();
        let (delta, deposits, renchan) = match outcome {
            Event::Win {
                winner,
                from,
                result,
                deposits,
                pao,
                ..
            } => {
                let s = settle_win(*winner, *from, dealer, result, *deposits, pao);
                (s.delta, *deposits - s.deposits_taken, *winner == dealer)
            }
            Event::Draw { tenpai, .. } => (
                settle_draw(*tenpai).delta,
                self.round.deposits(),
                tenpai[dealer.0 as usize],
            ),
            _ => unreachable!("a round ends with a win or a draw"),
        };
        let mut scores = base;
        for (s, d) in scores.iter_mut().zip(delta) {
            *s += d;
        }
        let won_by_child = matches!(outcome, Event::Win { .. }) && !renchan;
        self.honba = if won_by_child { 0 } else { self.honba + 1 };
        if !renchan {
            if self.index >= self.last_index() {
                self.result = Some(finalize(scores, deposits));
                return Vec::new();
            }
            self.index += 1;
        }
        self.round_index += 1;
        let wall = Wall::shuffled(&mut round_rng(&self.seed, STREAM_WALL, self.round_index));
        self.wall_notation = wall.notation();
        let (round, events) = Round::new(
            self.rules,
            wall,
            self.dealer(),
            TileKind(27 + self.index / 4),
            self.honba,
            scores,
            deposits,
        );
        self.round = round;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tile::TileId;
    use crate::win::WinResult;
    use crate::yaku::Yaku;

    fn game(length: GameLength) -> Game {
        Game::new(
            Rules {
                length,
                ..Rules::default()
            },
            1.into(),
        )
    }

    fn win(winner: u8, from: Option<u8>, deposits: i64) -> Event {
        Event::Win {
            winner: Seat(winner),
            from: from.map(Seat),
            win_tile: TileId(0),
            hand: Vec::new(),
            melds: Vec::new(),
            result: WinResult {
                yaku: vec![(Yaku::Riichi, 1)],
                dora: 0,
                red: 0,
                ura: 0,
                honba_han: 0,
                han: 1,
                fu: 30,
                base: 240,
            },
            ura_indicators: Vec::new(),
            dealer: Seat(0),
            honba: 0,
            deposits,
            pao: Vec::new(),
        }
    }

    fn draw(tenpai: [bool; 4]) -> Event {
        Event::Draw {
            tenpai,
            hands: Default::default(),
        }
    }

    /// Force the game to round `index` (the live round object is irrelevant to progression).
    fn at(mut g: Game, index: u8) -> Game {
        g.index = index;
        g
    }

    #[test]
    fn dealer_renchan_on_tenpai_draw() {
        let mut g = game(GameLength::Hanchan);
        g.advance(&draw([true, false, false, false]));
        assert_eq!(g.round_label(), (TileKind(27), 1));
        assert_eq!(g.honba(), 1);
        // dealer noten: the deal passes on, honba still grows
        g.advance(&draw([false, true, false, false]));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 2);
        assert_eq!(g.dealer(), Seat(1));
    }

    #[test]
    fn child_win_resets_honba() {
        let mut g = game(GameLength::Hanchan);
        g.advance(&draw([true, false, false, false]));
        assert_eq!(g.honba(), 1);
        g.advance(&win(1, Some(2), 0));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 0);
        assert_eq!(g.scores().iter().sum::<i64>() + g.deposits(), 100_000_000);
        // dealer win keeps the deal and adds honba
        g.advance(&win(1, None, 0));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 1);
    }

    #[test]
    fn tonpuu_ends_after_east4() {
        let mut g = at(game(GameLength::Tonpuu), 3);
        g.advance(&win(3, Some(0), 0));
        assert!(g.result().is_none(), "dealer win continues");
        g.advance(&win(0, Some(3), 0));
        assert!(g.result().is_some());
        let mut g = at(game(GameLength::Tonpuu), 2);
        g.advance(&draw([false; 4]));
        assert_eq!(g.round_label(), (TileKind(27), 4));
        g.advance(&draw([false; 4]));
        assert!(g.result().is_some());
    }

    #[test]
    fn hanchan_no_west() {
        let mut g = at(game(GameLength::Hanchan), 3);
        g.advance(&draw([false; 4]));
        assert_eq!(g.round_label(), (TileKind(28), 1));
        let mut g = at(game(GameLength::Hanchan), 7);
        assert_eq!(g.round_label(), (TileKind(28), 4));
        g.advance(&draw([false; 4]));
        assert!(g.result().is_some());
        assert!(g.legal_actions(Seat(0)).is_empty());
        assert_eq!(
            g.apply(Seat(0), Action::Pass),
            Err(ActionError::NotYourTurn)
        );
    }

    #[test]
    fn all_last_dealer_win_continues() {
        let mut g = at(game(GameLength::Hanchan), 7);
        g.advance(&win(3, Some(0), 0));
        assert!(g.result().is_none());
        assert_eq!(g.round_label(), (TileKind(28), 4));
        assert_eq!(g.honba(), 1);
        // dealer tenpai at the draw also continues
        g.advance(&draw([false, false, false, true]));
        assert!(g.result().is_none());
        assert_eq!(g.honba(), 2);
        // a child win ends it
        g.advance(&win(0, Some(1), 0));
        assert!(g.result().is_some());
    }

    #[test]
    fn placement_points() {
        let r = finalize([40_000_000, 30_000_000, 20_000_000, 10_000_000], 0);
        assert_eq!(r.ranks, [1, 2, 3, 4]);
        assert_eq!(r.placement_points, [60.0, 20.0, -20.0, -60.0]);
    }

    #[test]
    fn tie_goes_to_seat_closer_to_first_dealer() {
        let r = finalize([20_000_000, 30_000_000, 30_000_000, 20_000_000], 0);
        assert_eq!(r.ranks, [3, 1, 2, 4]);
    }

    #[test]
    fn leftover_deposits_to_first() {
        let r = finalize([24_000_000, 26_000_000, 24_000_000, 24_000_000], 2_000_000);
        assert_eq!(r.ranks[1], 1);
        assert_eq!(
            r.final_scores,
            [24_000_000, 28_000_000, 24_000_000, 24_000_000]
        );
        assert_eq!(r.final_scores.iter().sum::<i64>(), 100_000_000);
        // through the game: deposits left on the table at the end are paid out too
        let mut g = at(game(GameLength::Tonpuu), 3);
        g.advance(&draw([false; 4]));
        assert!(g.result().is_some());
        assert_eq!(g.deposits(), 0);
        assert_eq!(g.scores().iter().sum::<i64>(), 100_000_000);
    }

    /// Play until the round index reaches `target` (or the game ends), taking the first
    /// or the last legal action; returns the wall notation of every round dealt.
    fn walls_playing(seed: u64, last: bool, target: u32) -> Vec<String> {
        let mut g = Game::new(Rules::default(), seed.into());
        let mut walls = vec![g.wall_commitment_inputs().1];
        for _ in 0..20_000 {
            if g.result().is_some() || g.wall_commitment_inputs().0 >= target {
                break;
            }
            let options: Vec<(Seat, Action)> = (0..4u8)
                .flat_map(|s| {
                    g.legal_actions(Seat(s))
                        .into_iter()
                        .map(move |a| (Seat(s), a))
                })
                .collect();
            let (seat, action) = if last {
                options.last().cloned()
            } else {
                options.first().cloned()
            }
            .expect("a legal action");
            let before = g.wall_commitment_inputs().0;
            g.apply(seat, action).expect("legal");
            if g.wall_commitment_inputs().0 != before {
                walls.push(g.wall_commitment_inputs().1);
            }
        }
        walls
    }

    #[test]
    fn same_seed_same_walls_every_round() {
        let a = walls_playing(9, false, 3);
        let b = walls_playing(9, false, 3);
        assert!(a.len() >= 4);
        assert_eq!(a, b);
        assert_ne!(a[0], a[1]);
        assert_ne!(walls_playing(10, false, 1)[0], a[0]);
    }

    #[test]
    fn round_walls_independent_of_play() {
        let a = walls_playing(4, false, 2);
        let b = walls_playing(4, true, 2);
        assert_eq!(a[0], b[0]);
        assert_eq!(a[1], b[1], "round 1 wall does not depend on round 0 play");
    }

    #[test]
    fn commitment_inputs_follow_round_index() {
        let g = game(GameLength::Hanchan);
        let (idx, notation) = g.wall_commitment_inputs();
        assert_eq!((idx, notation.len()), (0, 272));
    }
}
