use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect, Hook, UseOption};
use crate::tile::Seat;

pub(super) static DIANA_OLD: &dyn Ability = &DianaOld;

struct DianaOld;

impl Ability for DianaOld {
    fn name(&self) -> &'static str {
        "부순다"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if matches!(hook, Hook::Call) && ctx.call.is_some_and(CallKind::claims_discard) {
            vec![Effect::GainStack {
                cap: 5,
                persist: false,
            }]
        } else {
            Vec::new()
        }
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.stacks > 0 && ctx.wall_remaining > 0).then_some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::DianaExchange(ctx.stacks)]
    }
}
