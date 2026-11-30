//! Mute — while her hand is one suit, seal the leader for three of their draws.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static MUTE: &dyn Ability = &Mute;

struct Mute;

impl Ability for Mute {
    fn name(&self) -> &'static str {
        "기초적인 해킹"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !cond::one_suit(&ctx.hand, &ctx.melds) {
            return None;
        }
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        // "1위 플레이어" means an opponent: leading herself, she has no target.
        if leader == ctx.seat {
            return None;
        }
        Some(UseOption {
            targets: vec![leader],
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        if target == Some(leader) && leader != ctx.seat {
            vec![Effect::Seal {
                seat: leader,
                draws: 3,
            }]
        } else {
            Vec::new()
        }
    }
}
