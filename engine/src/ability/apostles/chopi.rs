//! 쵸피 — a ron gains +1 han per pon, up to 2 (balance 2026-11-30).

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
        if !snap.tsumo && pons >= 1 {
            vec![Effect::AddHan(pons.min(2) as u32)]
        } else {
            Vec::new()
        }
    }
}
