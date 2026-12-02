//! 시저 — while her hand has 8+ tiles of the same suit, take half of one opponent's SP.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static CAESAR: &dyn Ability = &Caesar;

struct Caesar;

impl Ability for Caesar {
    fn name(&self) -> &'static str {
        "가지치기"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::max_suit_count(&ctx.hand, &ctx.melds) < 8 {
            return None;
        }
        let targets: Vec<Seat> = (0..4)
            .filter(|i| *i != ctx.seat.0 as usize && ctx.sp_of[*i] >= 2 && !ctx.immune[*i])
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
            Some(seat) if seat != ctx.seat && ctx.sp_of[seat.0 as usize] >= 2 => {
                vec![Effect::TransferSp { from: seat }]
            }
            _ => Vec::new(),
        }
    }
}
