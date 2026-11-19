//! 비비 — the seat across scores no dora this hand. She also looks at the next dead-wall
//! indicator slot and may swap it with the dora indicator (B9). The swap is her choice: a free
//! `UseAbility` with `SWAP_CHOICE` on that first turn. Bots swap when it gives more dora.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::Seat;

pub(super) static VIVI: &dyn Ability = &Vivi;

struct Vivi;

impl Ability for Vivi {
    fn name(&self) -> &'static str {
        "퀵실버랜스"
    }

    fn on_hand_start(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let mut effects = vec![Effect::DisableDora {
            seat: Seat((ctx.seat.0 + 2) % 4),
        }];
        // She may look at the next dead-wall slot and swap it with the dora indicator. That is
        // her choice now (a free action this turn), not an automatic swap.
        if ctx.next_indicator.is_some() && !ctx.indicators.is_empty() {
            effects.push(Effect::OfferSwap);
        }
        effects
    }
}
