use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect};

pub(super) static BENI_HONEY: &dyn Ability = &BeniHoney;

struct BeniHoney;

impl Ability for BeniHoney {
    fn name(&self) -> &'static str {
        "베니는 꿀도 나눠"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if !ctx.call.is_some_and(CallKind::claims_discard) {
            return Vec::new();
        }
        ctx.called_from
            .filter(|seat| ctx.honey[seat.0 as usize] < 3)
            .map(|seat| Effect::GainHoney { seat })
            .into_iter()
            .collect()
    }
}
