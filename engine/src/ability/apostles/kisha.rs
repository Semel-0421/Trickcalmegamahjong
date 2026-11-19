//! 키샤 — +1 han per six discards after her riichi declaration, up to 3.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static KISHA: &dyn Ability = &Kisha;

struct Kisha;

impl Ability for Kisha {
    fn name(&self) -> &'static str {
        "고! 고! 러브 스테이지!"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(_snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = ctx.discards_after_riichi.unwrap_or(0) / 6;
        if n > 0 {
            vec![Effect::AddHan(u32::from(n.min(3)))]
        } else {
            Vec::new()
        }
    }
}
