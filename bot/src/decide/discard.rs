//! Discard choice: efficiency (shanten, then ukeire) while pushing, danger while folding.

use super::{
    closed_counts, honitsu_target_suit, is_own_yakuhai, should_fold, suit_index, visible_counts,
};
use crate::danger::danger;
use crate::profile::BotProfile;
use crate::shanten::{shanten, ukeire};
use engine::action::Action;
use engine::tile::{TileId, TileKind};
use engine::view::PlayerView;
use std::cmp::Ordering;

struct Cand {
    tile: TileId,
    shanten: i8,
    ukeire: u32,
    danger: f32,
    rank: u8,
    red: bool,
    tsumogiri: bool,
}

/// Non-yakuhai honors first, then terminals, then suited tiles farther from 5 first;
/// own yakuhai last.
fn rank(view: &PlayerView, kind: TileKind) -> u8 {
    if kind.is_honor() {
        return if is_own_yakuhai(view, kind) { 12 } else { 0 };
    }
    if kind.is_terminal() {
        return 1;
    }
    let n = kind.number().unwrap_or(5) as i8;
    2 + (4 - (n - 5).abs()) as u8
}

fn efficiency(a: &Cand, b: &Cand) -> Ordering {
    a.shanten.cmp(&b.shanten).then(b.ukeire.cmp(&a.ukeire))
}

/// Honor/terminal/distance rank, then keep red fives, then tsumogiri, then lowest id.
fn tie_breaks(a: &Cand, b: &Cand) -> Ordering {
    a.rank
        .cmp(&b.rank)
        .then(a.red.cmp(&b.red))
        .then(b.tsumogiri.cmp(&a.tsumogiri))
        .then(a.tile.cmp(&b.tile))
}

fn by_danger(a: &Cand, b: &Cand) -> Ordering {
    a.danger.partial_cmp(&b.danger).unwrap_or(Ordering::Equal)
}

pub(super) fn decide(view: &PlayerView, profile: &BotProfile) -> Option<Action> {
    let tiles: Vec<TileId> = view
        .legal_actions
        .iter()
        .filter_map(|a| match a {
            Action::Discard(t) => Some(*t),
            _ => None,
        })
        .collect();
    if tiles.is_empty() {
        return None;
    }
    let me = view.seat.0 as usize;
    let melds = view.melds[me].len();
    let c14 = closed_counts(view);
    let visible = visible_counts(view);
    let fold = should_fold(view, profile, shanten(&c14, melds));

    let mut cands: Vec<Cand> = tiles
        .iter()
        .map(|&tile| {
            let kind = tile.kind();
            let mut c = c14;
            c[kind.0 as usize] -= 1;
            Cand {
                tile,
                shanten: shanten(&c, melds),
                ukeire: 0,
                danger: danger(view, kind),
                rank: rank(view, kind),
                red: tile.is_red(),
                tsumogiri: view.my_draw == Some(tile),
            }
        })
        .collect();
    let best = cands.iter().map(|c| c.shanten).min()?;
    if !fold {
        if let Some(target) = honitsu_target_suit(view, profile) {
            let max_off_suit_shanten = if best >= 1 { best + 1 } else { best };
            let is_off_suit = |c: &Cand| {
                c.tile
                    .kind()
                    .suit()
                    .is_some_and(|s| suit_index(s) != target)
            };
            if cands
                .iter()
                .any(|c| is_off_suit(c) && c.shanten <= max_off_suit_shanten)
            {
                cands.retain(|c| is_off_suit(c) && c.shanten <= max_off_suit_shanten);
            } else {
                cands.retain(|c| c.shanten == best);
            }
        } else {
            cands.retain(|c| c.shanten == best);
        }
    }
    for cand in &mut cands {
        let mut c = c14;
        c[cand.tile.kind().0 as usize] -= 1;
        cand.ukeire = ukeire(&c, melds, &visible)
            .iter()
            .map(|&(_, n)| n as u32)
            .sum();
    }
    cands
        .into_iter()
        .min_by(|a, b| {
            if fold {
                by_danger(a, b)
                    .then_with(|| efficiency(a, b))
                    .then_with(|| tie_breaks(a, b))
            } else {
                efficiency(a, b)
                    .then_with(|| by_danger(a, b))
                    .then_with(|| tie_breaks(a, b))
            }
        })
        .map(|c| Action::Discard(c.tile))
}
