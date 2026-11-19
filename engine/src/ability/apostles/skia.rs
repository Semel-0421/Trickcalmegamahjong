//! 스키아 — with two bodies, knot one opponent. Their next ability use pays
//! its cost and does nothing (A9). The knot stays until that use.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static SKIA: &dyn Ability = &Skia;

struct Skia;

impl Ability for Skia {
    fn name(&self) -> &'static str {
        "고대 사제의 기도"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::body_count(&ctx.hand, &ctx.melds) < 2 {
            return None;
        }
        let targets: Vec<Seat> = (0..4)
            .filter(|i| *i != ctx.seat.0 as usize && !ctx.immune[*i])
            .map(|i| Seat(i as u8))
            .collect();
        if targets.is_empty() {
            return None;
        }
        Some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) if seat != ctx.seat => vec![Effect::NullifyNext { seat }],
            _ => Vec::new(),
        }
    }
}
