//! 실라 — a tsumo with 6+ souzu tiles gains +2 han (balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SILA: &dyn Ability = &Sila;

struct Sila;

impl Ability for Sila {
    fn name(&self) -> &'static str {
        "헥토파스칼 스윙!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let sou = snap
            .tiles
            .iter()
            .filter(|t| t.kind().suit() == Some(crate::tile::Suit::Sou))
            .count();
        if snap.tsumo && sou >= 6 {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
