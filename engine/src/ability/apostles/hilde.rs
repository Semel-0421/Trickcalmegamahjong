//! 힐데 — pinfu is scored as 4 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static HILDE: &dyn Ability = &Hilde;

struct Hilde;

impl Ability for Hilde {
    fn name(&self) -> &'static str {
        "과잉진료"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::Pinfu) {
            vec![Effect::ReplaceYakuHan(Yaku::Pinfu, 4)]
        } else {
            Vec::new()
        }
    }
}
