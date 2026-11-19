//! 셰럼 — a menzen ron from a seat who has called gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SHERUM: &dyn Ability = &Sherum;

struct Sherum;

impl Ability for Sherum {
    fn name(&self) -> &'static str {
        "생생한 흑역사"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.menzen && snap.payer_open {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
