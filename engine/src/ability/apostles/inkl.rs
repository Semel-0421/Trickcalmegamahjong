//! 잉클 — pinzu itsu gains +1 han per 2/4/8-pin or wind body, up to 3.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static INKL: &dyn Ability = &Inkl;

struct Inkl;

impl Ability for Inkl {
    fn name(&self) -> &'static str {
        "한 폭 수묵화"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let pin = cond::only_suit(&snap.tiles) == Some(crate::tile::Suit::Pin);
        let itsu =
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu);
        let n = snap
            .bodies
            .iter()
            .filter(|b| !b.shuntsu && cond::inkl_kind(b.kind))
            .count() as u32;
        if pin && itsu && n > 0 {
            vec![Effect::AddHan(n.min(3))]
        } else {
            Vec::new()
        }
    }
}
