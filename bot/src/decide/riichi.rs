//! Declare riichi on the discard that leaves the most winning tiles, unless a human damaten
//! heuristic applies (only when the hand already has a non-riichi yaku).

use super::{
    closed_counts, dora_and_red_count, is_all_last, is_first_place, seat_wind, visible_counts,
};
use crate::profile::BotProfile;
use crate::shanten::ukeire;
use engine::action::Action;
use engine::fu::WinContext;
use engine::hand::{Counts, Meld, decompose};
use engine::rules::Rules;
use engine::tile::{TileId, TileKind};
use engine::view::PlayerView;

fn any_opponent_riichi(view: &PlayerView) -> bool {
    let me = view.seat.0 as usize;
    (0..4).any(|i| i != me && view.riichi[i])
}

fn has_non_riichi_yaku(view: &PlayerView, c13: &Counts, visible: &Counts, melds: &[Meld]) -> bool {
    let wait_kinds: Vec<TileKind> = ukeire(c13, melds.len(), visible)
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    if wait_kinds.is_empty() {
        return false;
    }
    let seat = seat_wind(view);
    let round = view.round.0;
    let menzen = melds.iter().all(|m| !m.is_open());
    let rules = Rules::default();
    wait_kinds.into_iter().all(|wt| {
        let mut closed = *c13;
        closed[wt.0 as usize] += 1;
        let ctx = WinContext::new(seat, round, wt, false, menzen);
        decompose(&closed, melds.len())
            .iter()
            .any(|shape| !engine::yaku::detect(shape, melds, &ctx, &rules).is_empty())
    })
}

pub(super) fn decide(view: &PlayerView, profile: &BotProfile) -> Option<Action> {
    let c14 = closed_counts(view);
    let visible = visible_counts(view);
    let me = view.seat.0 as usize;
    let melds = &view.melds[me];
    let mut best: Option<(u32, TileId)> = None;
    for a in &view.legal_actions {
        let Action::Riichi(tile) = *a else { continue };
        let mut c = c14;
        c[tile.kind().0 as usize] -= 1;
        let waits: u32 = ukeire(&c, melds.len(), &visible)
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
    let (waits, tile) = best.filter(|&(w, _)| w >= profile.riichi_min_waits as u32)?;
    let mut c_after = c14;
    c_after[tile.kind().0 as usize] -= 1;
    if has_non_riichi_yaku(view, &c_after, &visible, melds) {
        if profile.damaten_all_last_lead && is_all_last(view) && is_first_place(view) {
            return None;
        }
        if dora_and_red_count(view, Some(tile)) >= profile.damaten_high_dora {
            return None;
        }
        if profile.damaten_bad_wait_max > 0
            && (waits <= profile.damaten_bad_wait_max as u32 || any_opponent_riichi(view))
        {
            return None;
        }
    }
    // v2 리뉴아: the riichi that also uses her active, when the engine offers it.
    if view.legal_actions.contains(&Action::RiichiAbility(tile)) {
        Some(Action::RiichiAbility(tile))
    } else {
        Some(Action::Riichi(tile))
    }
}
