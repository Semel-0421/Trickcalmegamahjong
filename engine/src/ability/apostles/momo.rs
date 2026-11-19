use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect};

pub(super) static MOMO: &dyn Ability = &Momo;

struct Momo;

impl Ability for Momo {
    fn name(&self) -> &'static str {
        "초살 람쥐썬더"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        ctx.tile
            .filter(|_| ctx.call == Some(CallKind::Pon))
            .map(|tile| Effect::TreatPonAsConcealed(tile.kind()))
            .into_iter()
            .collect()
    }
}
