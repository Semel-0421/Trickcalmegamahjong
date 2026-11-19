//! 메죵 — a ron whose wait is a suji of her river gains +2 han.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static MEJONG: &dyn Ability = &Mejong;

struct Mejong;

impl Ability for Mejong {
    fn name(&self) -> &'static str {
        "교주의 천벌 - 메죵"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let hit = ctx
            .tile
            .is_some_and(|t| ctx.river.iter().any(|d| cond::is_suji(t.kind(), d.kind())));
        if !snap.tsumo && hit {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
