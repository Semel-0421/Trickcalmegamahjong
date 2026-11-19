//! 네티 — +1 han per discarded tile that is dora now, including tiles thrown earlier.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static NETI: &dyn Ability = &Neti;

struct Neti;

impl Ability for Neti {
    fn name(&self) -> &'static str {
        "기가 드릴 차지"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        if ctx.dora_discarded > 0 {
            vec![Effect::AddHan(u32::from(ctx.dora_discarded))]
        } else {
            Vec::new()
        }
    }
}
