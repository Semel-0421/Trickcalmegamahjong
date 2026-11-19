//! 에슈르(마도) — iipeikou is scored as 2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static ESHUR_MADO: &dyn Ability = &EshurMado;

struct EshurMado;

impl Ability for EshurMado {
    fn name(&self) -> &'static str {
        "마도학자의 길"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::Iipeikou) {
            vec![Effect::ReplaceYakuHan(Yaku::Iipeikou, 2)]
        } else {
            Vec::new()
        }
    }
}
