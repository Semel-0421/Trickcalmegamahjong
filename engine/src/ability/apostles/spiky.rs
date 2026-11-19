//! 스피키 — add one SP per honor tile still in her river.
//! The gauge unit is the SP counter (0–100), not a draw's worth of charge.

use super::super::hooks::{Ability, AbilityCtx, Effect, SpDelta, UseOption};
use crate::tile::Seat;

pub(super) static SPIKY: &dyn Ability = &Spiky;

struct Spiky;

impl Ability for Spiky {
    fn name(&self) -> &'static str {
        "트릭 오어 트릿~☆"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if honor_count(ctx) == 0 {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let n = honor_count(ctx);
        if n == 0 {
            return Vec::new();
        }
        vec![Effect::ChangeSp {
            seat: ctx.seat,
            delta: SpDelta::Add(i16::from(n)),
        }]
    }
}

fn honor_count(ctx: &AbilityCtx) -> u8 {
    ctx.river
        .iter()
        .filter(|tile| tile.kind().is_honor())
        .count() as u8
}
