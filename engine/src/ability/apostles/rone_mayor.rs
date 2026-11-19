//! 로네(시장) — +1 han per player who declared riichi this round.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RONE_MAYOR: &dyn Ability = &RoneMayor;

struct RoneMayor;

impl Ability for RoneMayor {
    fn name(&self) -> &'static str {
        "사랑받는 시장 로네!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        if ctx.riichi_count > 0 {
            vec![Effect::AddHan(u32::from(ctx.riichi_count))]
        } else {
            Vec::new()
        }
    }
}
