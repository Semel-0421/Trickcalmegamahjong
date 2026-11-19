//! 쵸피 — a ron with two or more pons gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::hand::Meld;

pub(super) static CHOPI: &dyn Ability = &Chopi;

struct Chopi;

impl Ability for Chopi {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 쵸피"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let pons = ctx
            .melds
            .iter()
            .filter(|m| matches!(m, Meld::Pon { .. }))
            .count();
        if !snap.tsumo && pons >= 2 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
