//! 나이아 — pinzu honitsu is scored as chinitsu han (6 closed, 5 open).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static NAIA: &dyn Ability = &Naia;

struct Naia;

impl Ability for Naia {
    fn name(&self) -> &'static str {
        "물의 세례를 받아라!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let pin = cond::only_suit(&snap.tiles) == Some(crate::tile::Suit::Pin);
        if cond::has_yaku(&snap.yaku, Yaku::Honitsu) && pin {
            let han = if snap.menzen { 6 } else { 5 };
            vec![Effect::ReplaceYakuHan(Yaku::Honitsu, han)]
        } else {
            Vec::new()
        }
    }
}
