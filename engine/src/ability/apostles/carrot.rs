//! 캬롯 — with two bodies, halve every opponent's SP.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, SpDelta, UseOption};
use crate::tile::Seat;

pub(super) static CARROT: &dyn Ability = &Carrot;

struct Carrot;

impl Ability for Carrot {
    fn name(&self) -> &'static str {
        "수액 펌프 발사!"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::body_count(&ctx.hand, &ctx.melds) < 2 {
            return None;
        }
        let hits = (0..4).any(|i| i != ctx.seat.0 as usize && ctx.sp_of[i] > 0 && !ctx.immune[i]);
        if !hits {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        (0..4)
            .filter(|i| *i != ctx.seat.0 as usize)
            .map(|i| Effect::ChangeSp {
                seat: Seat(i as u8),
                delta: SpDelta::Half,
            })
            .collect()
    }
}
