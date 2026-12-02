//! 사리 — a ron within her first 4 draws/discards gains +2 han.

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
        if !snap.tsumo && ctx.draws <= 4 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
