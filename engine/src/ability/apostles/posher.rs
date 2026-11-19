//! 포셔 — a riichi does not pay the deposit. A short score can still declare (B18).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static POSHER: &dyn Ability = &Posher;

struct Posher;

impl Ability for Posher {
    fn name(&self) -> &'static str {
        "감자 고구마!"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::RiichiWithoutDeposit]
    }
}
