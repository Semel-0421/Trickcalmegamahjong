use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect};

pub(super) static TIG: &dyn Ability = &Tig;

struct Tig;

impl Ability for Tig {
    fn name(&self) -> &'static str {
        "오버드라이브"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.call.is_some_and(CallKind::claims_discard)
            && ctx.melds.iter().filter(|meld| meld.is_open()).count() == 2
        {
            vec![Effect::AllowChiFromAny]
        } else {
            Vec::new()
        }
    }
}
