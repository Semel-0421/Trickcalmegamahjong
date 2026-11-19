//! 다야 — hand dora (indicators and reds, not ura or ability dora) is doubled.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static DAYA: &dyn Ability = &Daya;

struct Daya;

impl Ability for Daya {
    fn name(&self) -> &'static str {
        "다이아 브레…츄!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.hand_dora > 0 {
            vec![Effect::AddHan(snap.hand_dora)]
        } else {
            Vec::new()
        }
    }
}
