//! 실라 — a souzu honitsu or chinitsu tsumo gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static SILA: &dyn Ability = &Sila;

struct Sila;

impl Ability for Sila {
    fn name(&self) -> &'static str {
        "헥토파스칼 스윙!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let sou = cond::only_suit(&snap.tiles) == Some(crate::tile::Suit::Sou);
        let itsu =
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu);
        if snap.tsumo && sou && itsu {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
