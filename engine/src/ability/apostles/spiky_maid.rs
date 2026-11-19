use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static SPIKY_MAID: &dyn Ability = &SpikyMaid;

struct SpikyMaid;

impl Ability for SpikyMaid {
    fn name(&self) -> &'static str {
        "터보 클린 모드으으!"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (!ctx.river.is_empty()).then_some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::CleanRiver]
    }
}
