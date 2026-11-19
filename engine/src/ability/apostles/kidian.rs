//! 키디언 — ura dora of the riichi she declared is doubled.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static KIDIAN: &dyn Ability = &Kidian;

struct Kidian;

impl Ability for Kidian {
    fn name(&self) -> &'static str {
        "쉐도우 다이브"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.ura > 0 {
            vec![Effect::AddHan(snap.ura)]
        } else {
            Vec::new()
        }
    }
}
