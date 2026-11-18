//! Kans: ankan only, and only when it does not cost a shanten. Never daiminkan or kakan.

use super::closed_counts;
use crate::shanten::shanten;
use engine::action::Action;
use engine::view::PlayerView;

pub(super) fn decide(view: &PlayerView) -> Option<Action> {
    let me = view.seat.0 as usize;
    if view.riichi[me] {
        return None;
    }
    let c14 = closed_counts(view);
    let melds = view.melds[me].len();
    let before = shanten(&c14, melds);
    view.legal_actions.iter().copied().find(|a| match a {
        Action::Ankan(kind) => {
            let mut c = c14;
            c[kind.0 as usize] -= 4;
            shanten(&c, melds + 1) <= before
        }
        _ => false,
    })
}
