//! 사리 — a ron before the dealer's second discard gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SARI: &dyn Ability = &Sari;

struct Sari;

impl Ability for Sari {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 사리"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.first_round {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
