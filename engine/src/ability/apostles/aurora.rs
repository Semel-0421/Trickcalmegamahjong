//! 오로라 — last place itsu wins gain +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static AURORA: &dyn Ability = &Aurora;

struct Aurora;

impl Ability for Aurora {
    fn name(&self) -> &'static str {
        "고요한 빛무리"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let itsu =
            cond::has_yaku(&snap.yaku, Yaku::Honitsu) || cond::has_yaku(&snap.yaku, Yaku::Chinitsu);
        if ctx.rank == 4 && itsu {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
