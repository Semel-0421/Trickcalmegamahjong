//! Komi (swimsuit) — a pon seals the discarder for three of their draws.

use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect};

pub(super) static KOMI_SWIMSUIT: &dyn Ability = &KomiSwimsuit;

struct KomiSwimsuit;

impl Ability for KomiSwimsuit {
    fn name(&self) -> &'static str {
        "풀장 후보지라구"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.call == Some(CallKind::Pon)
            && let Some(seat) = ctx.called_from
        {
            vec![Effect::Seal { seat, draws: 3 }]
        } else {
            Vec::new()
        }
    }
}
