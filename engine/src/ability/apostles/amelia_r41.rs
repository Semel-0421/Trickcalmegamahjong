//! 아멜리아(R41) — while menzen and one discard from tenpai, clear her seal
//! and any han already taken off her wins. A seal still blocks the button (B20),
//! so she cannot clear a seal that is in force.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect, UseOption};
use crate::tile::Seat;

pub(super) static AMELIA_R41: &dyn Ability = &AmeliaR41;

struct AmeliaR41;

impl Ability for AmeliaR41 {
    fn name(&self) -> &'static str {
        "초고출력 전자포"
    }

    fn active_option(&self, ctx: &AbilityCtx) -> Option<UseOption> {
        if !cond::menzen_can_discard_tenpai(&ctx.hand, &ctx.melds) {
            return None;
        }
        Some(UseOption {
            targets: Vec::new(),
            choices: Vec::new(),
        })
    }

    fn on_use(&self, ctx: &AbilityCtx, _target: Option<Seat>, _choice: Option<u8>) -> Vec<Effect> {
        let mut effects = vec![Effect::ArmScore { mark: None }];
        if ctx.sealed_draws > 0 || ctx.han_down > 0 {
            effects.insert(0, Effect::ClearDebuffs);
        }
        effects
    }

    /// Balance 2026-11-30: usable without a debuff, and a win this round gains +1 han.
    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.snap.is_some() {
            vec![Effect::AddHan(1)]
        } else {
            Vec::new()
        }
    }
}
