//! 마고 — a win gains +1 han per open call, up to 3 (ron too since balance 2026-11-30).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MAGO: &dyn Ability = &Mago;

struct Mago;

impl Ability for Mago {
    fn name(&self) -> &'static str {
        "메…에~류겐!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_none() {
            return Vec::new();
        }
        let calls = ctx.melds.iter().filter(|m| m.is_open()).count() as u32;
        if calls > 0 {
            vec![Effect::AddHan(calls.min(3))]
        } else {
            Vec::new()
        }
    }
}
