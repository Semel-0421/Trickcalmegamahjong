//! The wall: 122 live tiles, a 14-tile dead wall, dora indicators.

use crate::tile::TileId;
use rand::seq::SliceRandom;
use rand_chacha::ChaCha20Rng;
use sha2::{Digest, Sha256};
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
    pub fn shuffled(rng: &mut ChaCha20Rng) -> Wall {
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

    /// All 136 tiles in draw order (live wall, then rinshan, indicators, ura) as kind
    /// notation, two characters per tile, red fives as `0` (e.g. `"1m0p5s..."`).
    pub fn notation(&self) -> String {
        let mut out = String::with_capacity(272);
        let all = self
            .live
            .iter()
            .chain(self.rinshan.iter())
            .chain(self.indicators.iter())
            .chain(self.ura.iter());
        for tile in all {
            let kind = tile.kind().0;
            let (suit, base) = match kind {
                0..=8 => ('m', 0),
                9..=17 => ('p', 9),
                18..=26 => ('s', 18),
                _ => ('z', 27),
            };
            let digit = if tile.is_red() { 0 } else { kind - base + 1 };
            out.push(char::from(b'0' + digit));
            out.push(suit);
        }
        out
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

    /// The next `n` live tiles, without removing them. Short when the wall is shorter.
    pub(crate) fn peek_front(&self, n: usize) -> Vec<TileId> {
        self.live.iter().copied().take(n).collect()
    }

    /// Remove the live tile at `index` (0 is the next draw).
    pub(crate) fn take_at(&mut self, index: usize) -> Option<TileId> {
        self.live.remove(index)
    }

    /// The last live tile, the one a dead-wall move sends away.
    pub(crate) fn live_back(&self) -> Option<TileId> {
        self.live.back().copied()
    }

    /// Move one live tile onto the rinshan side of the dead wall.
    pub(crate) fn move_to_dead(&mut self, id: TileId) -> bool {
        let Some(pos) = self.live.iter().position(|t| *t == id) else {
            return false;
        };
        let tile = self.live.remove(pos).expect("the tile was just found");
        self.rinshan.push_back(tile);
        true
    }

    /// Exchange only rinshan tiles, leaving every indicator and both wall sizes intact.
    pub(crate) fn exchange_front_with_rinshan(&mut self, count: usize) {
        for (live, dead) in self
            .live
            .iter_mut()
            .zip(self.rinshan.iter_mut())
            .take(count)
        {
            std::mem::swap(live, dead);
        }
    }

    /// Nearest live tile strictly after the front whose kind is one of `wins`.
    pub(crate) fn nearest_ahead(&self, wins: &[crate::tile::TileKind]) -> Option<usize> {
        self.live
            .iter()
            .enumerate()
            .skip(1)
            .find(|(_, t)| wins.contains(&t.kind()))
            .map(|(i, _)| i)
    }

    /// Exchange the front live tile with `index`. Returns the tile now at the front.
    pub(crate) fn swap_with_front(&mut self, index: usize) -> Option<TileId> {
        if index == 0 || index >= self.live.len() {
            return None;
        }
        self.live.swap(index, 0);
        Some(self.live[0])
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

    /// Test helper: pin the first dora indicator and its ura indicator.
    #[cfg(test)]
    pub(crate) fn set_indicators(&mut self, dora: TileId, ura: TileId) {
        self.indicators[0] = dora;
        self.ura[0] = ura;
    }

    pub fn dora_indicators(&self) -> &[TileId] {
        &self.indicators[..self.revealed]
    }

    /// Ura indicators, one per revealed dora indicator.
    pub fn ura_indicators(&self) -> Vec<TileId> {
        self.ura[..self.revealed].to_vec()
    }
}

/// `SHA-256(salt || notation bytes)`: published at round start, opened after the round.
pub fn wall_commitment(salt: &[u8; 16], wall: &Wall) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(salt);
    hasher.update(wall.notation().as_bytes());
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{GameSeed, STREAM_WALL, round_rng};

    fn wall(seed: u64) -> Wall {
        Wall::shuffled(&mut round_rng(&GameSeed::from(seed), STREAM_WALL, 0))
    }

    #[test]
    fn notation_is_272_chars() {
        let n = wall(1).notation();
        assert_eq!(n.len(), 272);
        assert_eq!(n.matches('0').count(), 3, "three red fives");
    }

    #[test]
    fn commitment_known_vector() {
        let w = wall(1);
        let hex = |h: [u8; 32]| h.iter().map(|b| format!("{b:02x}")).collect::<String>();
        let c = wall_commitment(&[0; 16], &w);
        assert_eq!(
            hex(c),
            "782308cb677f51ab5eb077db692c089522440967f9f18c33b338ee1fa46f5306"
        );
        let mut salt = [0u8; 16];
        salt[15] = 1;
        assert_ne!(wall_commitment(&salt, &w), c);
    }

    #[test]
    fn different_round_index_different_wall() {
        let seed = GameSeed::from(1);
        let a = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 0)).notation();
        let b = Wall::shuffled(&mut round_rng(&seed, STREAM_WALL, 1)).notation();
        let c = Wall::shuffled(&mut round_rng(&seed, "ability", 0)).notation();
        assert_ne!(a, b);
        assert_ne!(a, c);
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
