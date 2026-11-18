//! The wall: 122 live tiles, a 14-tile dead wall, dora indicators.

use crate::tile::TileId;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha8Rng;
use std::collections::VecDeque;

pub const LIVE_WALL_SIZE: usize = 122;
pub const DEAD_WALL_SIZE: usize = 14;
pub const MAX_INDICATORS: usize = 5;

/// Dead wall = 4 rinshan tiles + 5 dora indicators + 5 ura indicators.
/// Drawing a rinshan tile moves the last live tile into the rinshan group,
/// so the dead wall stays 14 tiles and the live wall shrinks by one.
#[derive(Clone, Debug)]
pub struct Wall {
    live: VecDeque<TileId>,
    rinshan: VecDeque<TileId>,
    indicators: [TileId; MAX_INDICATORS],
    ura: [TileId; MAX_INDICATORS],
    revealed: usize,
}

impl Wall {
    pub fn shuffled(rng: &mut ChaCha8Rng) -> Wall {
        let mut tiles: Vec<TileId> = (0..136u8).map(TileId).collect();
        tiles.shuffle(rng);
        let live: VecDeque<TileId> = tiles[..LIVE_WALL_SIZE].iter().copied().collect();
        let dead = &tiles[LIVE_WALL_SIZE..];
        Wall {
            live,
            rinshan: dead[0..4].iter().copied().collect(),
            indicators: [dead[4], dead[5], dead[6], dead[7], dead[8]],
            ura: [dead[9], dead[10], dead[11], dead[12], dead[13]],
            revealed: 1,
        }
    }

    pub fn draw(&mut self) -> Option<TileId> {
        self.live.pop_front()
    }

    /// Draw a rinshan tile; the last live tile moves into the dead wall.
    /// Callers cap kans at 4 per round, so the rinshan group is never empty.
    pub fn draw_rinshan(&mut self) -> TileId {
        let tile = self
            .rinshan
            .pop_front()
            .expect("rinshan group is replenished on every draw");
        if let Some(moved) = self.live.pop_back() {
            self.rinshan.push_back(moved);
        }
        tile
    }

    /// Live tiles left to draw.
    pub fn remaining(&self) -> usize {
        self.live.len()
    }

    /// Dead wall size (stays 14 while the live wall is non-empty).
    pub fn dead_len(&self) -> usize {
        self.rinshan.len() + 2 * MAX_INDICATORS
    }

    /// Reveal the next kan dora; no-op after the fifth indicator.
    pub fn reveal_kan_dora(&mut self) {
        if self.revealed < MAX_INDICATORS {
            self.revealed += 1;
        }
    }

    /// Test helper: replace the live wall with a chosen draw order.
    #[cfg(test)]
    pub(crate) fn set_live(&mut self, tiles: Vec<TileId>) {
        self.live = tiles.into_iter().collect();
    }

    /// Test helper: replace the rinshan group with chosen tiles.
    #[cfg(test)]
    pub(crate) fn set_rinshan(&mut self, tiles: Vec<TileId>) {
        self.rinshan = tiles.into_iter().collect();
    }

    pub fn dora_indicators(&self) -> &[TileId] {
        &self.indicators[..self.revealed]
    }

    /// Ura indicators, one per revealed dora indicator.
    pub fn ura_indicators(&self) -> Vec<TileId> {
        self.ura[..self.revealed].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn wall(seed: u64) -> Wall {
        Wall::shuffled(&mut ChaCha8Rng::seed_from_u64(seed))
    }

    #[test]
    fn same_seed_same_wall() {
        let (mut a, mut b) = (wall(7), wall(7));
        assert_eq!(a.dora_indicators(), b.dora_indicators());
        while let Some(t) = a.draw() {
            assert_eq!(Some(t), b.draw());
        }
        assert_eq!(b.remaining(), 0);
        let (mut c, mut d) = (wall(8), wall(7));
        assert!(!(0..20).all(|_| c.draw() == d.draw()));
    }

    #[test]
    fn rinshan_shortens_live_wall() {
        let mut w = wall(1);
        assert_eq!(w.remaining(), 122);
        assert_eq!(w.dead_len(), 14);
        w.draw_rinshan();
        assert_eq!(w.remaining(), 121);
        assert_eq!(w.dead_len(), 14);
    }

    #[test]
    fn max_five_indicators() {
        let mut w = wall(2);
        assert_eq!(w.dora_indicators().len(), 1);
        for _ in 0..10 {
            w.reveal_kan_dora();
        }
        assert_eq!(w.dora_indicators().len(), 5);
        assert_eq!(w.ura_indicators().len(), 5);
    }

    #[test]
    fn wall_holds_all_136_tiles_once() {
        let mut w = wall(3);
        let mut seen = std::collections::HashSet::new();
        while let Some(t) = w.draw() {
            assert!(seen.insert(t));
        }
        for _ in 0..4 {
            assert!(seen.insert(w.draw_rinshan()));
        }
        for _ in 0..4 {
            w.reveal_kan_dora();
        }
        for t in w.dora_indicators() {
            assert!(seen.insert(*t));
        }
        for t in w.ura_indicators() {
            assert!(seen.insert(t));
        }
        assert_eq!(seen.len(), 136);
    }
}
