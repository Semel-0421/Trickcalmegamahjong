//! 죠안 — at the start of her turn, when two suits hold a body with the same number, the
//! third suit's matching tile among the next three live tiles becomes her next draw (B1, B8).
//! A kotsu matches by its number; a shuntsu matches by its first number and any of its three
//! numbers in the third suit.

use super::super::cond;
use super::super::hooks::{Ability, AbilityCtx, Effect};
use crate::hand::Meld;
use crate::tile::TileId;

pub(super) static JOAN: &dyn Ability = &Joan;

struct Joan;

impl Ability for Joan {
    fn name(&self) -> &'static str {
        "제가 목도한 것을"
    }

    fn on_draw(&self, ctx: &AbilityCtx) -> Vec<Effect> {
        let wanted = wanted_kinds(ctx);
        let found = ctx
            .wall_front
            .iter()
            .take(3)
            .copied()
            .find(|tile| wanted[tile.kind().0 as usize]);
        match found {
            Some(tile) => vec![Effect::ReserveDraw {
                draw_index: 3,
                tile,
            }],
            None => Vec::new(),
        }
    }
}

pub(in crate::ability) fn wanted_kinds(ctx: &AbilityCtx) -> [bool; 34] {
    let counts = cond::counts_of(&ctx.hand);
    let mut kotsu = [[false; 9]; 3];
    let mut shuntsu = [[false; 7]; 3];
    for suit in 0..3 {
        for n in 0..9 {
            kotsu[suit][n] = counts[suit * 9 + n] >= 3;
        }
        for n in 0..7 {
            shuntsu[suit][n] = (0..3).all(|d| counts[suit * 9 + n + d] > 0);
        }
    }
    for meld in &ctx.melds {
        let kind = meld.tiles()[0].kind();
        let (Some(suit), Some(number)) = (kind.suit(), kind.number()) else {
            continue;
        };
        let (suit, n) = (suit as usize, usize::from(number) - 1);
        match meld {
            Meld::Chi { tiles, .. } => {
                let low = tiles.iter().map(|t: &TileId| t.kind().0).min().unwrap_or(0);
                shuntsu[suit][usize::from(low) % 9] = true;
            }
            _ => kotsu[suit][n] = true,
        }
    }
    let mut out = [false; 34];
    for n in 0..9 {
        if let Some(third) = third_suit((0..3).filter(|&s| kotsu[s][n]).collect()) {
            out[third * 9 + n] = true;
        }
    }
    for n in 0..7 {
        if let Some(third) = third_suit((0..3).filter(|&s| shuntsu[s][n]).collect()) {
            for d in 0..3 {
                out[third * 9 + n + d] = true;
            }
        }
    }
    out
}

/// Exactly two suits hold the body: the suit that does not.
fn third_suit(suits: Vec<usize>) -> Option<usize> {
    (suits.len() == 2).then(|| 3 - suits[0] - suits[1])
}
