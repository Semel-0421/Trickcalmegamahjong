//! 제이드 — one jade per tsumo of sou 2, 3, 4, 6, 8 or hatsu, max 2.
//! Cleared at round end. A win adds that many han and spends them all. No SP to gain one.

use super::super::hooks::{Ability, AbilityCtx, Effect, Hook};

pub(super) static JADE: &dyn Ability = &Jade;

struct Jade;

impl Ability for Jade {
    fn name(&self) -> &'static str {
        "게르마늄 탐지법"
    }

    fn accrue(&self, hook: Hook, ctx: &AbilityCtx) -> Vec<Effect> {
        if hook != Hook::Draw {
            return Vec::new();
        }
        let Some(tile) = ctx.tile else {
            return Vec::new();
        };
        if is_green(tile.kind().0) {
            vec![Effect::GainStack {
                cap: 2,
                persist: false,
            }]
        } else {
            Vec::new()
        }
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        if ctx.stacks > 0 {
            vec![Effect::ScoreStacks]
        } else {
            Vec::new()
        }
    }
}

fn is_green(kind: u8) -> bool {
    matches!(kind, 19 | 20 | 21 | 23 | 25 | 32)
}
