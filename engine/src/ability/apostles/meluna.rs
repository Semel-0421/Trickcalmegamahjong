//! 멜루나 — honitsu of souzu and hatsu only gains +3 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::TileKind;
use crate::yaku::Yaku;

pub(super) static MELUNA: &dyn Ability = &Meluna;

struct Meluna;

impl Ability for Meluna {
    fn name(&self) -> &'static str {
        "멜론머스크 X"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let sou = cond::only_suit(&snap.tiles) == Some(crate::tile::Suit::Sou);
        let hatsu = TileKind(32);
        let only_hatsu = snap
            .tiles
            .iter()
            .filter(|t| t.kind().is_honor())
            .all(|t| t.kind() == hatsu);
        if cond::has_yaku(&snap.yaku, Yaku::Honitsu) && sou && only_hatsu {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
