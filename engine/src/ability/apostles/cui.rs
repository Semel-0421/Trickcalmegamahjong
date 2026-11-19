//! 큐이 — last place pinfu wins gain +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static CUI: &dyn Ability = &Cui;

struct Cui;

impl Ability for Cui {
    fn name(&self) -> &'static str {
        "교주의 축복 - 큐이"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if ctx.rank == 4 && cond::has_yaku(&snap.yaku, Yaku::Pinfu) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
