//! 벨리타 — a menzen win is +2 han, or +3 when she is in first place.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BELITA: &dyn Ability = &Belita;

struct Belita;

impl Ability for Belita {
    fn name(&self) -> &'static str {
        "크림슨 레인"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.melds.iter().any(|m| m.is_open()) {
            return Vec::new();
        }
        let han = if ctx.rank == 1 { 3 } else { 2 };
        vec![Effect::AddHan(han)]
    }
}
