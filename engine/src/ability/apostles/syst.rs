//! 시스트 — each hand dora takes 500,000 from every other seat.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::tile::Seat;

pub(super) static SYST: &dyn Ability = &Syst;

struct Syst;

const PER_DORA: i64 = 500_000;

impl Ability for Syst {
    fn name(&self) -> &'static str {
        "플렉스 건"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let n = cond::hand_dora(&snap.tiles, &ctx.dora_kinds);
        if n == 0 {
            return Vec::new();
        }
        let points = i64::from(n) * PER_DORA;
        (0..4u8)
            .filter(|&s| s != ctx.seat.0)
            .map(|s| Effect::FixedTransfer {
                from: Seat(s),
                points,
            })
            .collect()
    }
}
