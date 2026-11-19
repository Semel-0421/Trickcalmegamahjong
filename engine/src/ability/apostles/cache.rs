//! 캐시 — ron on a riichi declaration tile gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static CACHE: &dyn Ability = &Cache;

struct Cache;

impl Ability for Cache {
    fn name(&self) -> &'static str {
        "점프 스케어"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if !snap.tsumo && snap.declare_tile {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
