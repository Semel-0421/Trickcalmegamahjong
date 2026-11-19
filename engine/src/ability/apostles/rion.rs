//! 리온 — a ron gains +1 han per call taken from that payer, up to 3.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RION: &dyn Ability = &Rion;

struct Rion;

impl Ability for Rion {
    fn name(&self) -> &'static str {
        "즉결심판"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = u32::from(snap.calls_from_payer);
        if !snap.tsumo && n > 0 {
            vec![Effect::AddHan(n.min(3))]
        } else {
            Vec::new()
        }
    }
}
