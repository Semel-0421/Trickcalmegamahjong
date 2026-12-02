//! 니콜 — honitsu with one or more honor triplets, or chinitsu, gains +3 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static NICOLE: &dyn Ability = &Nicole;

struct Nicole;

impl Ability for Nicole {
    fn name(&self) -> &'static str {
        "바삭 바삭 재촬영 파이어"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let honors = snap
            .bodies
            .iter()
            .filter(|b| !b.shuntsu && b.kind.is_honor())
            .count();
        if (cond::has_yaku(&snap.yaku, Yaku::Honitsu) && honors >= 1)
            || cond::has_yaku(&snap.yaku, Yaku::Chinitsu)
        {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
