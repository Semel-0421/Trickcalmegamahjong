//! 벨벳 — ron from a seat who declared riichi after hers gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static VELVET: &dyn Ability = &Velvet;

struct Velvet;

impl Ability for Velvet {
    fn name(&self) -> &'static str {
        "그냥 다 덤벼!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.chase {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
