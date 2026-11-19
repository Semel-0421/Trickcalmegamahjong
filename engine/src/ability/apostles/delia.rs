//! Delia — calling while someone is in riichi seals the earliest riichi until their next draw.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static DELIA: &dyn Ability = &Delia;

struct Delia;

impl Ability for Delia {
    fn name(&self) -> &'static str {
        "도와줘 친구들아!"
    }

    fn on_call(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if let Some(seat) = ctx.first_riichi {
            vec![Effect::Seal { seat, draws: 1 }]
        } else {
            Vec::new()
        }
    }
}
