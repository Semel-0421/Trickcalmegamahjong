//! 폴랑 — a win holding two or more runs of one suit gains +2 han (balance 2026-12-01).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static POLANG: &dyn Ability = &Polang;

struct Polang;

impl Ability for Polang {
    fn name(&self) -> &'static str {
        "로얄 스트레이트"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if (0..3u8).any(|suit| runs_of_suit(&snap.tiles, &ctx.melds, suit) >= 2) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
/// Runs (closed and chi) of one suit: man 0, pin 1, sou 2.
fn runs_of_suit(tiles: &[crate::tile::TileId], melds: &[crate::hand::Meld], suit: u8) -> usize {
    let mut counts = cond::counts_of(tiles);
    for (k, n) in counts.iter_mut().enumerate() {
        if k >= 27 || k / 9 != usize::from(suit) {
            *n = 0;
        }
    }
    let open = melds
        .iter()
        .filter(|m| matches!(m, crate::hand::Meld::Chi { .. }))
        .filter(|m| usize::from(m.kind().0) / 9 == usize::from(suit))
        .count();
    cond::closed_shuntsu(&counts) + open
}
