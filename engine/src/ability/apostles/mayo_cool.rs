//! 마요(멋짐) — one boast per other ability use, max 5, cleared at round end.
//! Boasts last the whole game (max 3); a win scores and spends them (balance 2026-12-01).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAYO_COOL: &dyn Ability = &MayoCool;

struct MayoCool;

impl Ability for MayoCool {
    fn name(&self) -> &'static str {
        "비장의 수단임."
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_some() && ctx.stacks > 0 {
            vec![Effect::ScoreStacks]
        } else {
            Vec::new()
        }
    }
}
