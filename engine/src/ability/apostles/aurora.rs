//! 오로라 — a win from 3rd or 4th place gains +2 han (balance 2026-12-01).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static AURORA: &dyn Ability = &Aurora;

struct Aurora;

impl Ability for Aurora {
    fn name(&self) -> &'static str {
        "고요한 빛무리"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_none() {
            return Vec::new();
        }

        if ctx.rank >= 3 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
