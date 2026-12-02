//! 라이카 — while her hand has 8+ tiles of the same suit, seal one opponent for 3 of their draws.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static RAIKA: &dyn Ability = &Raika;

struct Raika;

impl Ability for Raika {
    fn name(&self) -> &'static str {
        "원격 충전!!"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::max_suit_count(&ctx.hand, &ctx.melds) < 8 {
            return None;
        }
        let targets = (0..4).map(Seat).filter(|seat| *seat != ctx.seat).collect();
        Some(UseOption {
            targets,
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        match target {
            Some(seat) if seat != ctx.seat => vec![Effect::Seal { seat, draws: 3 }],
            _ => Vec::new(),
        }
    }
}
