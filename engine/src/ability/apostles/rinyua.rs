use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RINYUA: &dyn Ability = &Rinyua;

struct Rinyua;

impl Ability for Rinyua {
    fn name(&self) -> &'static str {
        "타임 브레이크"
    }

    fn on_discard(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.declaring_riichi {
            vec![Effect::ForbidCallsUntilTurn]
        } else {
            Vec::new()
        }
    }
}
