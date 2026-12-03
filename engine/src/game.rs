//! A whole game: rounds in sequence, dealer rotation, honba, final result (09 sections 1, 11, 12).

use crate::ability::{AbilityState, SeatApostle};
use crate::action::{Action, ActionError};
use crate::dice::{DiceRoll, WallBreak, hand_wall_break};
use crate::event::Event;
use crate::round::Round;
use crate::rules::{GameLength, Rules, consts};
use crate::seed::{GameSeed, STREAM_WALL, round_rng};
use crate::tile::{Seat, TileKind};
use crate::wall::Wall;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct GameResult {
    /// Scores after leftover deposits went to 1st.
    #[serde(deserialize_with = "crate::points::deserialize_scores")]
    pub final_scores: [i128; 4],
    /// Unclaimed riichi deposits awarded to first place at game end.
    #[serde(deserialize_with = "crate::points::deserialize_points")]
    pub leftover_deposits: i128,
    /// Placement per seat, 1..=4.
    pub ranks: [u8; 4],
    /// `(score - 25,000,000) / 500,000 + uma`.
    #[serde(deserialize_with = "deserialize_placement_points")]
    pub placement_points: [f64; 4],
}

fn deserialize_placement_points<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<[f64; 4], D::Error> {
    let decimal: [serde_json::Number; 4] = Deserialize::deserialize(d)?;
    let [Some(a), Some(b), Some(c), Some(d)] = decimal.map(|n| n.as_f64()) else {
        return Err(serde::de::Error::custom("expected finite placement points"));
    };
    Ok([a, b, c, d])
}

/// Final standings with seat 0 as the first dealer.
pub fn finalize(scores: [i128; 4], deposits: i128) -> GameResult {
    finalize_from(scores, deposits, Seat(0))
}

/// Final standings. Leftover deposits go to 1st; ties go to the seat closer to the first
/// dealer (counting on from `first_dealer`).
pub fn finalize_from(scores: [i128; 4], deposits: i128, first_dealer: Seat) -> GameResult {
    let mut order: [usize; 4] = [0, 1, 2, 3];
    order.sort_by_key(|&i| {
        (
            std::cmp::Reverse(scores[i]),
            (i + 4 - first_dealer.0 as usize) % 4,
        )
    });
    let mut final_scores = scores;
    final_scores[order[0]] = final_scores[order[0]].saturating_add(deposits);
    let mut ranks = [0u8; 4];
    let mut placement_points = [0f64; 4];
    for (pos, &seat) in order.iter().enumerate() {
        ranks[seat] = pos as u8 + 1;
        placement_points[seat] = final_scores[seat].saturating_sub(consts::START_SCORE) as f64
            / consts::PLACEMENT_DIVISOR as f64
            + consts::UMA[pos] as f64;
    }
    GameResult {
        final_scores,
        leftover_deposits: deposits,
        ranks,
        placement_points,
    }
}

#[derive(Clone, Debug)]
pub struct Game {
    rules: Rules,
    seed: GameSeed,
    /// Apostle per seat; `None` means no ability for that seat.
    apostles: [Option<SeatApostle>; 4],
    /// Rounds dealt so far minus one: 0 for the first round, +1 per round (renchan and draws too).
    round_index: u32,
    /// Notation of the current round's wall as dealt, for the commitment.
    wall_notation: String,
    pub(crate) round: Round,
    /// Round number from 0: wind = index / 4 (east, south), dealer seat = first dealer + index % 4.
    index: u8,
    /// Seat of the first dealer (seat 0 unless the dice chose another).
    first_dealer: Seat,
    /// Where this hand's wall is broken.
    wall_break: WallBreak,
    honba: u32,
    result: Option<GameResult>,
    settled: Option<SettledRound>,
    opening: Vec<Event>,
}

#[derive(Clone, Debug)]
struct SettledRound {
    scores: [i128; 4],
    deposits: i128,
    renchan: bool,
    next_honba: u32,
}

impl Game {
    pub fn new(rules: Rules, seed: GameSeed) -> Game {
        Self::new_with_apostles(rules, seed, std::array::from_fn(|_| None))
    }

    /// Seat 0 is the first dealer and no dice event is emitted.
    pub fn new_with_apostles(
        rules: Rules,
        seed: GameSeed,
        apostles: [Option<SeatApostle>; 4],
    ) -> Game {
        Self::build(rules, seed, apostles, None, None)
    }

    /// The dice decide the first dealer; the opening events start with `DiceRolled`.
    pub fn new_with_dice(
        rules: Rules,
        seed: GameSeed,
        apostles: [Option<SeatApostle>; 4],
        dice: DiceRoll,
    ) -> Game {
        Self::build(rules, seed, apostles, Some(dice), None)
    }

    /// Like [`Game::new_with_dice`] with a prepared first-hand wall (dev rigging and tests).
    /// Later hands are shuffled from the seed as usual.
    pub fn new_with_wall(
        rules: Rules,
        seed: GameSeed,
        apostles: [Option<SeatApostle>; 4],
        dice: DiceRoll,
        wall: Wall,
    ) -> Game {
        Self::build(rules, seed, apostles, Some(dice), Some(wall))
    }

    fn build(
        rules: Rules,
        seed: GameSeed,
        apostles: [Option<SeatApostle>; 4],
        dice: Option<DiceRoll>,
        wall: Option<Wall>,
    ) -> Game {
        let first_dealer = dice.map_or(Seat(0), |d| d.dealer);
        let wall_break = dice.map_or_else(
            || hand_wall_break(&seed, 0, first_dealer).1,
            |d| d.wall_break(),
        );
        let wall = wall.unwrap_or_else(|| Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0)));
        let wall_notation = wall.notation();
        let (round, opening) = Round::new_from(
            rules,
            wall,
            first_dealer,
            first_dealer,
            TileKind(27),
            0,
            [consts::START_SCORE; 4],
            0,
            &apostles,
            opening_ability(&rules, &apostles),
            &seed,
            0,
        );
        let mut opening = opening;
        if let Some(d) = dice {
            opening.insert(
                0,
                Event::DiceRolled {
                    rolls: d.rolls,
                    roller: d.roller,
                    dealer: d.dealer,
                    break_at: d.break_at,
                },
            );
        }
        Game {
            rules,
            seed,
            apostles,
            round_index: 0,
            wall_notation,
            round,
            index: 0,
            first_dealer,
            wall_break,
            honba: 0,
            result: None,
            settled: None,
            opening,
        }
    }

    /// Where the current hand's wall is broken.
    pub fn wall_break(&self) -> WallBreak {
        self.wall_break
    }

    pub fn apostles(&self) -> &[Option<SeatApostle>; 4] {
        &self.apostles
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    /// Server-only inputs of the current round's wall commitment: the round index and the
    /// wall notation as dealt. Never part of `PlayerView`.
    pub fn wall_commitment_inputs(&self) -> (u32, String) {
        (self.round_index, self.wall_notation.clone())
    }

    /// The events of the first deal (later deals are returned by `start_next_round`).
    pub fn opening_events(&self) -> &[Event] {
        &self.opening
    }

    pub fn legal_actions(&self, seat: Seat) -> Vec<Action> {
        if self.result.is_some() || self.is_between_rounds() {
            return Vec::new();
        }
        self.round.legal_actions(seat)
    }

    /// Apply an action and settle any outcome before returning its events.
    pub fn apply(&mut self, seat: Seat, action: Action) -> Result<Vec<Event>, ActionError> {
        if self.result.is_some() || self.is_between_rounds() {
            return Err(ActionError::NotYourTurn);
        }
        let events = self.round.apply(seat, action)?;
        if let Some(outcome) = events
            .iter()
            .find(|e| matches!(e, Event::Win { .. } | Event::Draw { .. }))
        {
            self.settle(outcome);
        }
        Ok(events)
    }

    pub fn scores(&self) -> [i128; 4] {
        match &self.result {
            Some(r) => r.final_scores,
            None => self
                .settled
                .as_ref()
                .map_or_else(|| self.round.scores(), |round| round.scores),
        }
    }

    /// Riichi sticks on the table, in points.
    pub fn deposits(&self) -> i128 {
        match self.result {
            Some(_) => 0,
            None => self
                .settled
                .as_ref()
                .map_or_else(|| self.round.deposits(), |round| round.deposits),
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
        Seat((self.first_dealer.0 + self.index % 4) % 4)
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

    fn settle(&mut self, outcome: &Event) {
        let dealer = self.dealer();
        let (scores, deposits, renchan, next_honba) = match outcome {
            Event::Win {
                winner,
                scores_after,
                ..
            } => {
                let renchan = *winner == dealer;
                (
                    *scores_after,
                    0,
                    renchan,
                    if renchan { self.honba + 1 } else { 0 },
                )
            }
            Event::Draw {
                tenpai,
                scores_after,
                ..
            } => (
                *scores_after,
                self.round.deposits(),
                tenpai[dealer.0 as usize],
                self.honba + 1,
            ),
            _ => unreachable!("a round ends with a win or a draw"),
        };
        if !renchan && self.index >= self.last_index() {
            self.result = Some(finalize_from(scores, deposits, self.first_dealer));
        } else {
            self.settled = Some(SettledRound {
                scores,
                deposits,
                renchan,
                next_honba,
            });
        }
    }

    pub fn is_between_rounds(&self) -> bool {
        self.settled.is_some()
    }

    /// Start and return the next deal when a finished round has been settled.
    pub fn start_next_round(&mut self) -> Vec<Event> {
        let Some(SettledRound {
            scores,
            deposits,
            renchan,
            next_honba,
        }) = self.settled.take()
        else {
            return Vec::new();
        };
        self.honba = next_honba;
        if !renchan {
            self.index += 1;
        }
        self.round_index += 1;
        let (roll, wall_break) = hand_wall_break(&self.seed, self.round_index, self.dealer());
        self.wall_break = wall_break;
        let wall = Wall::shuffled(&mut round_rng(&self.seed, STREAM_WALL, self.round_index));
        self.wall_notation = wall.notation();
        let ability = self.round.carried_ability();
        let (round, events) = Round::new_from(
            self.rules,
            wall,
            self.dealer(),
            self.first_dealer,
            TileKind(27 + self.index / 4),
            self.honba,
            scores,
            deposits,
            &self.apostles,
            ability,
            &self.seed,
            self.round_index,
        );
        self.round = round;
        let mut all = vec![Event::WallBreakRolled {
            roll,
            dealer: self.dealer(),
            break_at: wall_break.seat,
        }];
        all.extend(events);
        all
    }
}

fn opening_ability(rules: &Rules, apostles: &[Option<SeatApostle>; 4]) -> [AbilityState; 4] {
    if !rules.abilities {
        return [AbilityState::default(); 4];
    }
    std::array::from_fn(|i| {
        AbilityState::for_version(
            apostles[i].as_ref().map(|a| a.apostle.as_str()),
            rules.ability_version,
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settle::settle_draw;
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

    fn win(winner: u8, from: Option<u8>, deposits: i128) -> Event {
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
                wait: None,
                kotsu: 0,
                shuntsu: 0,
                bodies: Vec::new(),
            },
            ura_indicators: Vec::new(),
            dealer: Seat(0),
            honba: 0,
            deposits,
            pao: Vec::new(),
            deltas: [0; 4],
            scores_after: [0; 4],
        }
    }

    fn draw(tenpai: [bool; 4]) -> Event {
        Event::Draw {
            tenpai,
            hands: Default::default(),
            deltas: [0; 4],
            scores_after: [0; 4],
        }
    }

    #[test]
    fn dice_choose_first_dealer_and_dealer_rotates_from_there() {
        let roll = DiceRoll::from_rolls([[1, 2], [4, 4]]); // dealer seat 1
        let mut g = Game::new_with_dice(
            Rules::default(),
            1.into(),
            std::array::from_fn(|_| None),
            roll,
        );
        assert_eq!(g.dealer(), Seat(1));
        assert!(matches!(
            g.opening_events()[0],
            Event::DiceRolled {
                dealer: Seat(1),
                ..
            }
        ));
        assert!(matches!(
            g.opening_events()[1],
            Event::Dealt {
                dealer: Seat(1),
                ..
            }
        ));
        assert_eq!(g.round_label(), (TileKind(27), 1));
        g.settled = Some(SettledRound {
            scores: [consts::START_SCORE; 4],
            deposits: 0,
            renchan: false,
            next_honba: 0,
        });
        g.start_next_round();
        assert_eq!(g.dealer(), Seat(2));
        assert_eq!(g.round_label(), (TileKind(27), 2));
    }

    #[test]
    fn every_hand_has_its_own_wall_break_and_event() {
        let mut g = game(GameLength::Hanchan);
        // opening hand without dice: the break comes from the seeded per-hand roll
        assert_eq!(
            g.wall_break(),
            crate::dice::hand_wall_break(&1.into(), 0, Seat(0)).1
        );
        let mut seen = vec![g.wall_break()];
        for _ in 0..6 {
            g.settle(&win(g.dealer().0 + 1, None, 0));
            let events = g.start_next_round();
            let Event::WallBreakRolled {
                roll,
                dealer,
                break_at,
            } = events[0]
            else {
                panic!("first event is the wall break roll")
            };
            assert_eq!(dealer, g.dealer());
            assert_eq!(break_at, g.wall_break().seat);
            assert_eq!(g.wall_break().stacks, roll[0] + roll[1]);
            assert!(matches!(events[1], Event::Dealt { .. }));
            seen.push(g.wall_break());
        }
        assert!(seen.iter().any(|b| *b != seen[0]));
    }

    #[test]
    fn plain_game_keeps_seat_zero_dealer_without_dice_event() {
        let g = game(GameLength::Tonpuu);
        assert_eq!(g.dealer(), Seat(0));
        assert!(matches!(g.opening_events()[0], Event::Dealt { .. }));
    }

    #[test]
    fn ties_go_to_the_seat_closest_after_the_first_dealer() {
        let r = finalize_from([100; 4], 0, Seat(2));
        assert_eq!(r.ranks, [3, 4, 1, 2]);
    }

    #[test]
    fn round_end_waits_for_start_next_round() {
        let mut g = game(GameLength::Tonpuu);
        let events = loop {
            let (seat, action) = (0..4)
                .map(Seat)
                .find_map(|seat| {
                    g.legal_actions(seat)
                        .into_iter()
                        .find(|action| matches!(action, Action::Discard(_) | Action::Pass))
                        .map(|action| (seat, action))
                })
                .expect("a discard or pass");
            let events = g.apply(seat, action).unwrap();
            if events
                .iter()
                .any(|event| matches!(event, Event::Draw { .. }))
            {
                break events;
            }
        };
        assert!(
            !events
                .iter()
                .any(|event| matches!(event, Event::Dealt { .. }))
        );
        assert!(g.is_between_rounds());
        assert!((0..4).all(|seat| g.legal_actions(Seat(seat)).is_empty()));
        assert_eq!(g.wall_commitment_inputs().0, 0);
        assert!(matches!(
            g.start_next_round().get(1),
            Some(Event::Dealt { .. })
        ));
        assert!(!g.is_between_rounds());
        assert_eq!(g.wall_commitment_inputs().0, 1);
    }

    #[test]
    fn win_event_deltas_sum_zero_except_deposits() {
        let mut g = game(GameLength::Tonpuu);
        let mut event = win(1, Some(0), 500_000);
        event.settle(g.scores());
        g.settle(&event);
        let Event::Win {
            deltas,
            scores_after,
            ..
        } = event
        else {
            unreachable!()
        };
        assert_eq!(deltas.iter().sum::<i128>(), 500_000);
        assert_eq!(
            scores_after,
            deltas.map(|delta| consts::START_SCORE + delta)
        );
    }

    #[test]
    fn draw_event_deltas_match_noten() {
        let mut g = game(GameLength::Tonpuu);
        let mut event = draw([false, true, false, false]);
        event.settle(g.scores());
        g.settle(&event);
        let Event::Draw {
            deltas,
            scores_after,
            ..
        } = event
        else {
            unreachable!()
        };
        assert_eq!(deltas, settle_draw([false, true, false, false]).delta);
        assert_eq!(g.scores(), scores_after);
    }

    #[test]
    fn leftover_deposits_in_result() {
        assert_eq!(
            finalize([24_000_000; 4], 4_000_000).leftover_deposits,
            4_000_000
        );
    }

    fn advance(g: &mut Game, mut outcome: Event) {
        if let Event::Win { dealer, .. } = &mut outcome {
            *dealer = g.dealer();
        }
        outcome.settle(g.scores());
        g.settle(&outcome);
        g.start_next_round();
    }

    /// Force the game to round `index` (the live round object is irrelevant to progression).
    fn at(mut g: Game, index: u8) -> Game {
        g.index = index;
        g
    }

    #[test]
    fn dealer_renchan_on_tenpai_draw() {
        let mut g = game(GameLength::Hanchan);
        advance(&mut g, draw([true, false, false, false]));
        assert_eq!(g.round_label(), (TileKind(27), 1));
        assert_eq!(g.honba(), 1);
        // dealer noten: the deal passes on, honba still grows
        advance(&mut g, draw([false, true, false, false]));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 2);
        assert_eq!(g.dealer(), Seat(1));
    }

    #[test]
    fn child_win_resets_honba() {
        let mut g = game(GameLength::Hanchan);
        advance(&mut g, draw([true, false, false, false]));
        assert_eq!(g.honba(), 1);
        advance(&mut g, win(1, Some(2), 0));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 0);
        assert_eq!(g.scores().iter().sum::<i128>() + g.deposits(), 100_000_000);
        // dealer win keeps the deal and adds honba
        advance(&mut g, win(1, None, 0));
        assert_eq!(g.round_label(), (TileKind(27), 2));
        assert_eq!(g.honba(), 1);
    }

    #[test]
    fn tonpuu_ends_after_east4() {
        let mut g = at(game(GameLength::Tonpuu), 3);
        advance(&mut g, win(3, Some(0), 0));
        assert!(g.result().is_none(), "dealer win continues");
        advance(&mut g, win(0, Some(3), 0));
        assert!(g.result().is_some());
        let mut g = at(game(GameLength::Tonpuu), 2);
        advance(&mut g, draw([false; 4]));
        assert_eq!(g.round_label(), (TileKind(27), 4));
        advance(&mut g, draw([false; 4]));
        assert!(g.result().is_some());
    }

    #[test]
    fn hanchan_no_west() {
        let mut g = at(game(GameLength::Hanchan), 3);
        advance(&mut g, draw([false; 4]));
        assert_eq!(g.round_label(), (TileKind(28), 1));
        let mut g = at(game(GameLength::Hanchan), 7);
        assert_eq!(g.round_label(), (TileKind(28), 4));
        advance(&mut g, draw([false; 4]));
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
        advance(&mut g, win(3, Some(0), 0));
        assert!(g.result().is_none());
        assert_eq!(g.round_label(), (TileKind(28), 4));
        assert_eq!(g.honba(), 1);
        // dealer tenpai at the draw also continues
        advance(&mut g, draw([false, false, false, true]));
        assert!(g.result().is_none());
        assert_eq!(g.honba(), 2);
        // a child win ends it
        advance(&mut g, win(0, Some(1), 0));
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
        assert_eq!(r.final_scores.iter().sum::<i128>(), 100_000_000);
        // through the game: deposits left on the table at the end are paid out too
        let mut g = at(game(GameLength::Tonpuu), 3);
        advance(&mut g, draw([false; 4]));
        assert!(g.result().is_some());
        assert_eq!(g.deposits(), 0);
        assert_eq!(g.scores().iter().sum::<i128>(), 100_000_000);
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
            g.start_next_round();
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

    #[test]
    fn game_new_without_apostles_unchanged() {
        let a = Game::new(Rules::default(), 42.into());
        let b = Game::new_with_apostles(Rules::default(), 42.into(), std::array::from_fn(|_| None));
        assert_eq!(a.apostles(), &std::array::from_fn(|_| None));
        assert_eq!(b.apostles(), &std::array::from_fn(|_| None));
        assert_eq!(a.wall_commitment_inputs(), b.wall_commitment_inputs());
        assert_eq!(a.scores(), [consts::START_SCORE; 4]);
        assert_eq!(a.deposits(), 0);
        assert_eq!(a.honba(), 0);
        assert_eq!(a.round_label(), (TileKind(27), 1));
        assert!(!a.rules().abilities);
        assert_eq!(a.rules().ability.sp_max, 100);
        assert_eq!(a.rules().ability.sp_per_draw, 10);
    }
}
