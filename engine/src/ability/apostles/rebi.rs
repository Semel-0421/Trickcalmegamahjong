//! 레비 — a menzen ron before the dealer's second discard gains +3 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static REBI: &dyn Ability = &Rebi;

struct Rebi;

impl Ability for Rebi {
    fn name(&self) -> &'static str {
        "레비드 더 레드"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.menzen && snap.first_round {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
