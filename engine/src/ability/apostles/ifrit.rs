//! 이프리트 — a manzu honitsu or chinitsu ron gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static IFRIT: &dyn Ability = &Ifrit;

struct Ifrit;

impl Ability for Ifrit {
    fn name(&self) -> &'static str {
        "캠프파이어"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let man = cond::only_suit(&snap.tiles) == Some(crate::tile::Suit::Man);
        let itsu =
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu);
        if !snap.tsumo && man && itsu {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
