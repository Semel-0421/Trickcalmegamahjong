//! 포셔 — a riichi pays only 100,000 of the deposit (balance 2026-11-30). A short score can still declare (B18).

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static POSHER: &dyn Ability = &Posher;

struct Posher;

/// What her riichi still pays into the deposit pool.
const COST: i128 = 100_000;

impl Ability for Posher {
    fn name(&self) -> &'static str {
        "감자 고구마!"
    }

    fn on_riichi(&self, _ctx: &AbilityCtx) -> Vec<Effect> {
        vec![Effect::RiichiDepositRefund {
            refund: crate::rules::consts::RIICHI_DEPOSIT - COST,
        }]
    }
}
