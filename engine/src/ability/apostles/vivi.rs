//! 비비 — the seat across scores no dora this hand. The wall swap is a later task.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::Seat;

pub(super) static VIVI: &dyn Ability = &Vivi;

struct Vivi;

impl Ability for Vivi {
    fn name(&self) -> &'static str {
        "퀵실버랜스"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::DisableDora {
            seat: Seat((ctx.seat.0 + 2) % 4),
        }]
    }
}
