use super::super::{
    cond,
    hooks::{Ability, AbilityCtx, Effect, UseOption},
};
use crate::tile::Seat;

pub(super) static PRICKLE: &dyn Ability = &Prickle;

struct Prickle;

impl Ability for Prickle {
    fn name(&self) -> &'static str {
        "조여오는 경비병"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !cond::menzen_can_discard_tenpai(&ctx.hand, &ctx.melds) {
            return None;
        }
        let targets: Vec<_> = (0..4)
            .map(Seat)
            .filter(|seat| *seat != ctx.seat && !ctx.immune[seat.0 as usize])
            .collect();
        (!targets.is_empty()).then_some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        target
            .map(|seat| Effect::ForbidCalls { seat, draws: 3 })
            .into_iter()
            .collect()
    }
}
