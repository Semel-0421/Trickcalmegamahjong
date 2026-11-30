//! The wall: 122 live tiles, a 14-tile dead wall, dora indicators.

use crate::tile::{TileId, TileKind};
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
    /// Tiles an ability parked in the dead wall (이드). They are out of play: no draw, no
    /// indicator and no exchange ever uses them.
    parked: Vec<TileId>,
}

impl Wall {
    pub fn shuffled(rng: &mut ChaCha20Rng) -> Wall {
        Self::with_front(rng, &[])
    }

    /// A shuffled wall whose first live tiles have the given kinds, in order (dev/test
    /// rigging). Each kind takes the lowest unused copy; the rest stays shuffled.
    /// Panics when a kind is requested more than four times.
    pub fn with_front(rng: &mut ChaCha20Rng, front: &[TileKind]) -> Wall {
        let mut pool: Vec<TileId> = (0..136u8).map(TileId).collect();
        let mut tiles: Vec<TileId> = front
            .iter()
            .map(|kind| {
                let at = pool
                    .iter()
                    .position(|t| t.kind() == *kind)
                    .expect("at most four copies of a kind");
                pool.remove(at)
            })
            .collect();
        pool.shuffle(rng);
        tiles.extend(pool);
        let live: VecDeque<TileId> = tiles[..LIVE_WALL_SIZE].iter().copied().collect();
        let dead = &tiles[LIVE_WALL_SIZE..];
        Wall {
            live,
            rinshan: dead[0..4].iter().copied().collect(),
            indicators: [dead[4], dead[5], dead[6], dead[7], dead[8]],
            ura: [dead[9], dead[10], dead[11], dead[12], dead[13]],
            revealed: 1,
            parked: Vec::new(),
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
        self.parked.push(tile);
        true
    }

    /// Exchange only rinshan tiles, leaving every indicator and both wall sizes intact.
    pub(crate) fn exchange_front_with_rinshan(&mut self, count: usize) {
        let parked = &self.parked;
        for (live, dead) in self
            .live
            .iter_mut()
            .zip(self.rinshan.iter_mut().filter(|t| !parked.contains(t)))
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

    /// Pull the live tile at `index` to the front; the tiles before it slide back one place
    /// (B8). Returns the tile now at the front.
    pub(crate) fn pull_to_front(&mut self, index: usize) -> Option<TileId> {
        if index == 0 || index >= self.live.len() {
            return None;
        }
        let tile = self.live.remove(index)?;
        self.live.push_front(tile);
        Some(tile)
    }

    /// Move the next live tile to the very end (the haitei position). No-op under 2 tiles.
    pub(crate) fn cycle_front(&mut self) -> bool {
        if self.live.len() < 2 {
            return false;
        }
        let tile = self.live.pop_front().expect("checked non-empty");
        self.live.push_back(tile);
        true
    }

    /// Put `tile` (a live tile) at live position `draw_index`, sliding the tiles in between.
    /// Used to reserve a specific draw. `None` when the tile is not live or the move is empty.
    pub(crate) fn reserve_draw(&mut self, draw_index: usize, tile: TileId) -> Option<usize> {
        let from = self.live.iter().position(|t| *t == tile)?;
        if draw_index >= self.live.len() || from == draw_index {
            return None;
        }
        let t = self.live.remove(from)?;
        self.live.insert(draw_index, t);
        Some(from)
    }

    /// Live position of `tile`, if it is still in the live wall.
    pub(crate) fn position(&self, tile: TileId) -> Option<usize> {
        self.live.iter().position(|t| *t == tile)
    }

    /// Insert an outside tile into the live wall at `index` (clamped to the end).
    pub(crate) fn insert_at(&mut self, index: usize, tile: TileId) {
        self.live.insert(index.min(self.live.len()), tile);
    }

    /// Rinshan tiles, front first. Only these may be exchanged with the live wall.
    pub(crate) fn rinshan_tiles(&self) -> Vec<TileId> {
        self.rinshan
            .iter()
            .copied()
            .filter(|t| !self.parked.contains(t))
            .collect()
    }

    /// Swap the live tile at `index` with the first rinshan tile of `suit`. The dora and ura
    /// slots are never touched. Returns the tile now at `index`.
    pub(crate) fn swap_live_with_dead_suit(
        &mut self,
        index: usize,
        suit: crate::tile::Suit,
    ) -> Option<TileId> {
        let slot = self
            .rinshan
            .iter()
            .position(|t| t.kind().suit() == Some(suit) && !self.parked.contains(t))?;
        let live = self.live.get_mut(index)?;
        std::mem::swap(live, &mut self.rinshan[slot]);
        Some(*live)
    }

    /// The indicator slot after the revealed ones (B9). `None` once all five are out.
    pub(crate) fn next_indicator(&self) -> Option<TileId> {
        self.indicators.get(self.revealed).copied()
    }

    /// Swap the revealed indicator at `slot` with the next unrevealed indicator slot.
    pub(crate) fn swap_indicator_with_next(&mut self, slot: usize) -> bool {
        if slot >= self.revealed || self.revealed >= MAX_INDICATORS {
            return false;
        }
        self.indicators.swap(slot, self.revealed);
        true
    }

    /// Reveal the next indicator slot now (B9). Returns its index, `None` when none is left.
    pub(crate) fn reveal_extra_indicator(&mut self) -> Option<usize> {
        if self.revealed >= MAX_INDICATORS {
            return None;
        }
        self.revealed += 1;
        Some(self.revealed - 1)
    }

    /// Every tile in the wall, live first. For invariant checks.
    #[cfg(test)]
    pub(crate) fn all_tiles(&self) -> Vec<TileId> {
        self.live
            .iter()
            .chain(self.rinshan.iter())
            .chain(self.indicators.iter())
            .chain(self.ura.iter())
            .copied()
            .collect()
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

    /// Test helper: pin an indicator slot.
    #[cfg(test)]
    pub(crate) fn set_indicator(&mut self, slot: usize, tile: TileId) {
        self.indicators[slot] = tile;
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

    use crate::tile::{Suit, TileKind};
    use rand::RngExt;
    use rand::SeedableRng;

    /// Every tile exactly once across the wall and the tiles taken out of it.
    fn check(w: &Wall, outside: &[TileId], label: &str) {
        let mut all = w.all_tiles();
        assert_eq!(w.dead_len(), 14, "{label}: dead wall size");
        assert_eq!(
            w.remaining() + 14 + outside.len(),
            136,
            "{label}: tile count"
        );
        all.extend(outside.iter().copied());
        let set: std::collections::HashSet<_> = all.iter().copied().collect();
        assert_eq!(all.len(), 136, "{label}: lost or extra tile");
        assert_eq!(set.len(), 136, "{label}: duplicated tile");
        assert_eq!(
            w.live_back(),
            w.all_tiles().get(w.remaining().wrapping_sub(1)).copied()
        );
        assert_eq!(
            w.notation().len() / 2,
            w.remaining() + 14,
            "{label}: notation"
        );
    }

    #[test]
    fn random_wall_effects_keep_the_wall_consistent() {
        for seed in 0..60u64 {
            let mut w = wall(seed);
            let mut rng = ChaCha20Rng::seed_from_u64(seed ^ 0x5eed);
            let mut outside: Vec<TileId> = Vec::new();
            check(&w, &outside, "start");
            for step in 0..300 {
                let n = w.remaining().max(1);
                match rng.random_range(0..12u8) {
                    0 => outside.extend(w.draw()),
                    1 if outside.len() < 20 && w.remaining() > 8 => outside.push(w.draw_rinshan()),
                    2 => {
                        w.pull_to_front(rng.random_range(0..n));
                    }
                    3 => {
                        if !outside.is_empty() {
                            let t = outside.swap_remove(rng.random_range(0..outside.len()));
                            w.insert_at(rng.random_range(0..4), t);
                        }
                    }
                    4 => {
                        w.cycle_front();
                    }
                    5 if w.remaining() > 0 => {
                        let t = w.all_tiles()[rng.random_range(0..w.remaining())];
                        w.reserve_draw(rng.random_range(0..n), t);
                    }
                    6 => {
                        let suit = [Suit::Man, Suit::Pin, Suit::Sou][rng.random_range(0..3)];
                        w.swap_live_with_dead_suit(rng.random_range(0..4), suit);
                    }
                    7 => {
                        w.swap_indicator_with_next(rng.random_range(0..5));
                    }
                    8 => {
                        w.reveal_extra_indicator();
                    }
                    9 => {
                        w.reveal_kan_dora();
                    }
                    10 => {
                        let idx = w.nearest_ahead(&[TileKind(rng.random_range(0..34))]);
                        if let Some(idx) = idx {
                            w.swap_with_front(idx);
                        }
                    }
                    _ => w.exchange_front_with_rinshan(rng.random_range(0..5)),
                }
                check(&w, &outside, &format!("seed {seed} step {step}"));
                if w.remaining() == 0 {
                    break;
                }
            }
        }
    }

    #[test]
    fn wall_operations_move_exactly_what_they_say() {
        let mut w = wall(5);
        let before: Vec<_> = w.peek_front(5);
        assert_eq!(w.pull_to_front(3), Some(before[3]));
        assert_eq!(
            w.peek_front(4),
            vec![before[3], before[0], before[1], before[2]]
        );
        assert!(w.cycle_front());
        assert_eq!(w.live_back(), Some(before[3]));
        let t = w.peek_front(3)[2];
        assert_eq!(w.reserve_draw(0, t), Some(2));
        assert_eq!(w.peek_front(1)[0], t);
        assert_eq!(w.reserve_draw(0, t), None, "already there: no change");
        assert_eq!(w.pull_to_front(0), None);
        assert_eq!(w.pull_to_front(500), None);
    }

    #[test]
    fn untouched_wall_is_the_base_wall() {
        let a = wall(11);
        let mut b = wall(11);
        b.pull_to_front(0);
        b.reserve_draw(0, TileId(200));
        assert_eq!(a.notation(), b.notation());
    }
}
