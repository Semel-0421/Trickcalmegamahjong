use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static ESPIE: &dyn Ability = &Espie;

struct Espie;

impl Ability for Espie {
    fn name(&self) -> &'static str {
        "까~꿍!"
    }

    fn on_discard(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        ctx.tile.map(Effect::GhostDiscard).into_iter().collect()
    }
}
