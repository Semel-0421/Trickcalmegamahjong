//! 슈로 — copy one other seat's ability for this round, one use, not shared
//! with the owner. 패산 and 확률 are excluded (B21). The copy does not refill
//! SP: the copy action already spent the gauge, and the written limit is the
//! separate one use.

use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use super::super::registry::copyable;
use crate::tile::Seat;

pub(super) static SHURO: &dyn Ability = &Shuro;

struct Shuro;

impl Ability for Shuro {
    fn name(&self) -> &'static str {
        "종이 한 장 차이"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        let targets: Vec<Seat> = (0..4)
            .filter(|i| legal(ctx, *i))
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
            Some(seat) if legal(ctx, seat.0 as usize) => vec![Effect::CopyAbility { from: seat }],
            _ => Vec::new(),
        }
    }
}

fn legal(ctx: &AbilityCtx, index: usize) -> bool {
    if index == ctx.seat.0 as usize || ctx.immune[index] {
        return false;
    }
    ctx.apostles[index].as_deref().is_some_and(copyable)
}
