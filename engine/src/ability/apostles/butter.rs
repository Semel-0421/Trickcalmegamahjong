//! Butter — open yaku that lose han are scored at their closed value, and an open win
//! gains +1 han (balance 2026-11-30).

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static BUTTER: &dyn Ability = &Butter;

struct Butter;

impl Ability for Butter {
    fn name(&self) -> &'static str {
        "새쭁! 쓔튜라이크!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if snap.menzen {
            return Vec::new();
        }
        let mut effects = Vec::new();
        for (yaku, han) in &snap.yaku {
            if let Some(closed) = cond::closed_han(*yaku)
                && *han < closed
            {
                effects.push(Effect::ReplaceYakuHan(*yaku, closed));
            }
        }
        effects.push(Effect::AddHan(1));
        effects
    }
}
