//! 에르핀 — within three of her own draws after riichi, a body-family win gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ERPIN: &dyn Ability = &Erpin;

struct Erpin;

impl Ability for Erpin {
    fn name(&self) -> &'static str {
        "돌겨어어어!!! 억⋯?"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::ArmScore { mark: None }]
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let within = ctx.draws_since_riichi.is_some_and(|n| n <= 3);
        if within && cond::has_body_yaku(&snap.yaku) {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
