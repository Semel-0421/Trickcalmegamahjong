//! 리온 — a win gains +1 han per own open call, up to 3.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RION: &dyn Ability = &Rion;

struct Rion;

impl Ability for Rion {
    fn name(&self) -> &'static str {
        "즉결심판"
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
