//! 이드 — when 8 or fewer live tiles remain, take the haitei draw and score haitei/houtei as 4.

use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::yaku::Yaku;

pub(super) static IDE: &dyn Ability = &Ide;

struct Ide;

impl Ability for Ide {
    fn name(&self) -> &'static str {
        "너와 나의 우주"
    }

    fn before_draw(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let left = ctx.wall_remaining;
        if left == 0 || left > 8 {
            return Vec::new();
        }
        // The seat about to draw takes the last tile when `left % 4 == 1`.
        // Sending the back tile to the dead wall does that when `left % 4 == 2`.
        let move_tile = if left % 4 == 2 { ctx.live_back } else { None };
        if left % 4 != 1 && move_tile.is_none() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        if let Some(tile) = move_tile {
            effects.push(Effect::MoveTileToDeadWall(tile));
        }
        effects.push(Effect::ReplaceYakuHan(Yaku::Haitei, 4));
        effects.push(Effect::ReplaceYakuHan(Yaku::Houtei, 4));
        effects
    }
}
