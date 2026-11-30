//! 디아나 — from 3rd or 4th place, +1 han per open call, up to 3 (balance 2026-12-01).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static DIANA: &dyn Ability = &Diana;

struct Diana;

impl Ability for Diana {
    fn name(&self) -> &'static str {
        "진정한 치료법"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        let calls = ctx.melds.iter().filter(|m| m.is_open()).count() as u32;
        if ctx.rank >= 3 && calls > 0 {
            vec![Effect::AddHan(calls.min(3))]
        } else {
            Vec::new()
        }
    }
}
