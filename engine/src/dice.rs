//! First dealer by two dice rolls (the common Japanese method).
//!
//! The host (seat 0) rolls two dice; counting around the table from the host as 1, the sum
//! picks the seat that rolls again. That seat's roll, counted from itself as 1, picks the
//! dealer (oya). The wall is broken at the seat counted from the dealer by the second sum.

use crate::seed::{GameSeed, round_rng};
use crate::tile::Seat;
use rand::RngExt;
use serde::{Deserialize, Serialize};

/// Stream name for the first-dealer dice.
pub const STREAM_DICE: &str = "dice";

/// The host always rolls first.
pub const HOST: Seat = Seat(0);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct DiceRoll {
    /// First roll (host), then second roll (the seat the first roll picked).
    pub rolls: [[u8; 2]; 2],
    /// Seat that made the second roll.
    pub roller: Seat,
    /// The first dealer.
    pub dealer: Seat,
    /// Seat whose wall is broken (dealing starts there).
    pub break_at: Seat,
}

fn count_from(start: Seat, sum: u8) -> Seat {
    Seat((start.0 + sum - 1) % 4)
}

impl DiceRoll {
    /// Resolve two rolls of two dice (each value 1..=6).
    pub fn from_rolls(rolls: [[u8; 2]; 2]) -> DiceRoll {
        assert!(rolls.iter().flatten().all(|d| (1..=6).contains(d)));
        let sums = rolls.map(|r| r[0] + r[1]);
        let roller = count_from(HOST, sums[0]);
        DiceRoll {
            rolls,
            roller,
            dealer: count_from(roller, sums[1]),
            break_at: count_from(count_from(roller, sums[1]), sums[1]),
        }
    }

    pub fn roll(rng: &mut impl RngExt) -> DiceRoll {
        Self::from_rolls(std::array::from_fn(|_| {
            std::array::from_fn(|_| rng.random_range(1..=6u8))
        }))
    }

    /// The roll a game seed produces; the same seed always gives the same dealer.
    pub fn from_seed(seed: &GameSeed) -> DiceRoll {
        Self::roll(&mut round_rng(seed, STREAM_DICE, 0))
    }

    /// A fixed roll that makes the host the dealer (tests and replays).
    pub fn host_dealer() -> DiceRoll {
        Self::from_rolls([[2, 3], [2, 3]])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_picks_roller_then_roller_picks_dealer() {
        // 2+3=5 counted from seat 0 wraps to seat 0; 6+6=12 from seat 0 is seat 3.
        let r = DiceRoll::from_rolls([[2, 3], [6, 6]]);
        assert_eq!((r.roller, r.dealer), (Seat(0), Seat(3)));
        // 1+2=3 -> seat 2 rolls; 4+4=8 counted from seat 2 -> seat 1.
        let r = DiceRoll::from_rolls([[1, 2], [4, 4]]);
        assert_eq!((r.roller, r.dealer), (Seat(2), Seat(1)));
    }

    #[test]
    fn break_is_counted_from_the_dealer_by_the_second_sum() {
        let r = DiceRoll::from_rolls([[1, 2], [4, 4]]);
        assert_eq!(r.break_at, Seat(((1 + 8 - 1) % 4) as u8));
    }

    #[test]
    fn same_seed_same_roll_and_every_seat_is_reachable() {
        assert_eq!(
            DiceRoll::from_seed(&7.into()),
            DiceRoll::from_seed(&7.into())
        );
        let mut seen = [false; 4];
        for s in 0..64u64 {
            seen[DiceRoll::from_seed(&s.into()).dealer.0 as usize] = true;
        }
        assert!(seen.iter().all(|&b| b));
    }

    #[test]
    fn host_dealer_roll_makes_seat_zero_dealer() {
        assert_eq!(DiceRoll::host_dealer().dealer, Seat(0));
    }
}
