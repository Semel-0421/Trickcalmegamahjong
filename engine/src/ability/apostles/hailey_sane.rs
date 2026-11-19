//! 헤일리(멀쩡) — one medal per deal-in, max 4, kept across rounds. No SP to gain one.
//! A win adds that many han and spends the medals.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook};

pub(super) static HAILEY_SANE: &dyn Ability = &HaileySane;

struct HaileySane;

impl Ability for HaileySane {
    fn name(&self) -> &'static str {
        "전함 호출"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook == Hook::DealIn && ctx.winner.is_some() {
            vec![Effect::GainMedal]
        } else {
            Vec::new()
        }
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.medals > 0 {
            vec![Effect::ScoreMedals]
        } else {
            Vec::new()
        }
    }
}
