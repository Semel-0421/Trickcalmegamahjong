//! 클로에 — completed-body stacks persist. With seven or more she may use the ability: for
//! seven of her draws, tiles that continue her bodies and taatsu come likelier (B7).

use super::super::hooks::{Ability, AbilityCtx, Effect, OddsGoal, UseOption};
use crate::tile::Seat;

pub(super) static CHLOE: &dyn Ability = &Chloe;

struct Chloe;

impl Ability for Chloe {
    fn name(&self) -> &'static str {
        "쁘띠 세바스티안"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        (ctx.stacks >= 7 && ctx.wall_remaining > 0).then_some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, _ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        vec![Effect::Odds {
            goal: OddsGoal::Continue,
            draws: 7,
            drawer: None,
        }]
    }
}
