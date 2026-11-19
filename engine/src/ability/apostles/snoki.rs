//! 스노키 — +3 han when she is menzen and every opponent has called.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static SNOKI: &dyn Ability = &Snoki;

struct Snoki;

impl Ability for Snoki {
    fn name(&self) -> &'static str {
        "구역 점거"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let all = (0..4u8)
            .filter(|s| *s != ctx.seat.0)
            .all(|s| ctx.open_of[s as usize] > 0);
        if snap.menzen && all {
            vec![Effect::AddHan(3)]
        } else {
            Vec::new()
        }
    }
}
