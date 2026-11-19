//! 에피카 — the third open call of the round boosts her next three draws.

use super::super::hooks::{Ability, AbilityCtx, Effect, OddsGoal};

pub(super) static EPICA: &dyn Ability = &Epica;

struct Epica;

impl Ability for Epica {
    fn name(&self) -> &'static str {
        "교주에게 바칩니다"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.calls == 3 {
            vec![Effect::Odds {
                goal: OddsGoal::Waits,
                draws: 3,
                drawer: None,
            }]
        } else {
            Vec::new()
        }
    }
}
