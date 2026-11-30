//! Roni — with two or more bodies, seal the leader for three of their draws.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static RONI: &dyn Ability = &Roni;

struct Roni;

/// "이번 국 내내": longer than any round's draws (balance 2026-12-01, was 3).
const SEAL_DRAWS: u8 = 30;

impl Ability for Roni {
    fn name(&self) -> &'static str {
        "수사 종결"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::body_count(&ctx.hand, &ctx.melds) < 2 {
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
                draws: SEAL_DRAWS,
            }]
        } else {
            Vec::new()
        }
    }
}
