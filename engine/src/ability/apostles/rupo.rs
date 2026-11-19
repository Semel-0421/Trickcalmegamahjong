//! 루포 — a tanyao win gains +1 han per yaku.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static RUPO: &dyn Ability = &Rupo;

struct Rupo;

impl Ability for Rupo {
    fn name(&self) -> &'static str {
        "오의 여우회전!"
    }

    fn on_score(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let Some(snap) = &ctx.snap else {
            return Vec::new();
        };
        if cond::has_yaku(&snap.yaku, Yaku::Tanyao) {
            vec![Effect::AddHan(snap.yaku.len() as u32)]
        } else {
            Vec::new()
        }
    }
}
