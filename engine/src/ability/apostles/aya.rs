use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static AYA: &dyn Ability = &Aya;

struct Aya;

impl Ability for Aya {
    fn name(&self) -> &'static str {
        "만개설화"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::FreezeWaits { draws: 5 }]
    }
}
