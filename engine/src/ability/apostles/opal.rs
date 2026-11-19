//! 오팔 — show everyone how many dora one opponent holds (B23). Dora here follow A12: melds
//! and red fives count, ura and ability dora do not.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static OPAL: &dyn Ability = &Opal;

struct Opal;

impl Ability for Opal {
    fn name(&self) -> &'static str {
        "오팔 파우더"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        Some(UseOption {
            targets: (0..4u8).map(Seat).filter(|s| *s != ctx.seat).collect(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        target
            .map(|target| Effect::RevealDoraCount { target })
            .into_iter()
            .collect()
    }
}
