//! Declare riichi on the discard that leaves the most winning tiles.

use super::{closed_counts, visible_counts};
use crate::profile::BotProfile;
use crate::shanten::ukeire;
use engine::action::Action;
use engine::tile::TileId;
use engine::view::PlayerView;

pub(super) fn decide(view: &PlayerView, profile: &BotProfile) -> Option<Action> {
    let c14 = closed_counts(view);
    let visible = visible_counts(view);
    let melds = view.melds[view.seat.0 as usize].len();
    let mut best: Option<(u32, TileId)> = None;
    for a in &view.legal_actions {
        let Action::Riichi(tile) = *a else { continue };
        let mut c = c14;
        c[tile.kind().0 as usize] -= 1;
        let waits: u32 = ukeire(&c, melds, &visible)
            .iter()
            .map(|&(_, n)| n as u32)
            .sum();
        let better = match best {
            None => true,
            Some((w, t)) => waits > w || (waits == w && tile < t),
        };
        if better {
            best = Some((waits, tile));
        }
    }
    best.filter(|&(w, _)| w >= profile.riichi_min_waits as u32)
        .map(|(_, t)| {
            // v2 리뉴아: the riichi that also uses her active, when the engine offers it.
            if view.legal_actions.contains(&Action::RiichiAbility(t)) {
                Action::RiichiAbility(t)
            } else {
                Action::Riichi(t)
            }
        })
}
