//! 비비 — the seat across scores no dora this hand. She also looks at the next dead-wall
//! indicator slot and swaps it with the dora indicator when it gives her more dora (B9).

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::{Seat, TileId};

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
        if let (Some(next), Some(current)) = (ctx.next_indicator, ctx.indicators.first()) {
            let held = |indicator: TileId| {
                let dora = indicator.kind().dora_from_indicator();
                ctx.hand
                    .iter()
                    .chain(ctx.melds.iter().flat_map(|m| m.tiles()))
                    .filter(|t| t.kind() == dora)
                    .count()
            };
            if held(next) > held(*current) {
                effects.push(Effect::SwapIndicator);
            }
        }
        effects
    }
}
