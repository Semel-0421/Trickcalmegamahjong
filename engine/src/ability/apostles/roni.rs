//! Roni — with two or more bodies, seal the leader for three of their draws.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static RONI: &dyn Ability = &Roni;

struct Roni;

impl Ability for Roni {
    fn name(&self) -> &'static str {
        "수사 종결"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if cond::body_count(&ctx.hand, &ctx.melds) < 2 {
            return None;
        }
        Some(UseOption {
            targets: vec![cond::leader(ctx.scores, ctx.first_dealer)],
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let leader = cond::leader(ctx.scores, ctx.first_dealer);
        if target == Some(leader) {
            vec![Effect::Seal {
                seat: leader,
                draws: 3,
            }]
        } else {
            Vec::new()
        }
    }
}
