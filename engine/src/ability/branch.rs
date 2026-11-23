//! Random branches (B22): the branch is drawn first from the `ability` stream and shown to
//! everyone, then the player picks the target the branch needs.

use serde::{Deserialize, Serialize};

/// One outcome of a random ability. Public: it is sent in `Event::BranchDrawn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Branch {
    /// 페스타: red light, payment -2 han this round.
    SpotlightRed,
    /// 페스타: green light, win +2 han.
    SpotlightGreen,
    /// 페스타: blue light, ippatsu lasts one more turn.
    SpotlightBlue,
    /// 앨리스: umbrella, payment -1 han this round.
    FortuneUmbrella,
    /// 앨리스: embers, win +1 han.
    FortuneEmbers,
    /// 앨리스: scratch, a random opponent pays one more han on a deal-in.
    FortuneScratch,
    /// 셰이디(역전): one of my river tiles becomes my own dora.
    ShadyDora,
    /// 셰이디(역전): an opponent's latest discard is hidden.
    ShadyHide,
    /// 셰이디(역전): an opponent is sealed for 3 draws.
    ShadySeal,
}

/// One entry of `branches` is chosen with `pick` (a uniform roll in `0..branches.len()`).
pub fn choose<T: Copy>(branches: &[T], roll: usize) -> Option<T> {
    branches.get(roll).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_takes_the_rolled_entry_and_none_when_empty() {
        let list = [Branch::ShadyDora, Branch::ShadySeal];
        assert_eq!(choose(&list, 1), Some(Branch::ShadySeal));
        assert_eq!(choose(&list, 2), None);
        assert_eq!(choose::<Branch>(&[], 0), None);
    }
}
