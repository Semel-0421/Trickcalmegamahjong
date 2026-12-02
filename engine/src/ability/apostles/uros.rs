use super::super::hooks::{Ability, AbilityCtx, CallKind, Effect, Hook, UseOption};
use crate::tile::Seat;

pub(super) static UROS: &dyn Ability = &Uros;

struct Uros;

impl Ability for Uros {
    fn name(&self) -> &'static str {
        "압도"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if matches!(hook, Hook::Call) && ctx.call.is_some_and(CallKind::claims_discard) {
            vec![Effect::GainStack {
                cap: 2,
                persist: false,
            }]
        } else {
            Vec::new()
        }
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.stacks >= 2
            && ctx
                .immune
                .iter()
                .enumerate()
                .any(|(seat, immune)| seat != ctx.seat.0 as usize && !immune))
        .then_some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::ProtectDiscards { draws: 3 }, Effect::AddHan(2)]
    }
}
