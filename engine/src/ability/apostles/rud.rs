//! 루드 — a dora triplet or kan (a red five counts) gains +2 han.

use super::super::hooks::{Ability, AbilityCtx, Effect};

pub(super) static RUD: &dyn Ability = &Rud;

struct Rud;

impl Ability for Rud {
    fn name(&self) -> &'static str {
        "임팩트 프레스"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        let hit = snap.bodies.iter().any(|b| {
            !b.shuntsu
                && (ctx.dora_kinds.contains(&b.kind)
                    || snap.tiles.iter().any(|t| t.is_red() && t.kind() == b.kind))
        });
        if hit {
            vec![Effect::AddHan(2)]
        } else {
            Vec::new()
        }
    }
}
