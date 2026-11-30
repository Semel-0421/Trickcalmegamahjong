//! 쥬비 — bee stacks add han (max 2) on any win and reset each round (balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static JUBI: &dyn Ability = &Jubi;

struct Jubi;

impl Ability for Jubi {
    fn name(&self) -> &'static str {
        "행복했쮸비"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.stacks > 0 {
            vec![Effect::AddHan(u32::from(ctx.stacks.min(2)))]
        } else {
            Vec::new()
        }
    }
}
