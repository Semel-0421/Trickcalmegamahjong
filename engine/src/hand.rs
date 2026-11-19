//! Hand decomposition and waits.

use crate::tile::{Seat, TileId, TileKind};
use serde::{Deserialize, Serialize};

/// Tile counts per kind.
pub type Counts = [u8; 34];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Meld {
    /// `tiles` are sorted by id; `called` is the tile taken from `from`.
    Chi {
        tiles: [TileId; 3],
        called: TileId,
        from: Seat,
    },
    Pon {
        tiles: [TileId; 3],
        called: TileId,
        from: Seat,
    },
    Daiminkan {
        tiles: [TileId; 4],
        called: TileId,
        from: Seat,
    },
    /// An upgraded pon: `tiles` holds all four; `called`/`from` describe the original pon call.
    Kakan {
        tiles: [TileId; 4],
        called: TileId,
        from: Seat,
    },
    Ankan {
        tiles: [TileId; 4],
    },
}

impl Meld {
    pub fn tiles(&self) -> &[TileId] {
        match self {
            Meld::Chi { tiles, .. } | Meld::Pon { tiles, .. } => tiles,
            Meld::Daiminkan { tiles, .. } | Meld::Kakan { tiles, .. } | Meld::Ankan { tiles } => {
                tiles
            }
        }
    }

    /// Kind of the meld; for a chi, the lowest tile kind.
    pub fn kind(&self) -> TileKind {
        self.tiles()
            .iter()
            .map(|t| t.kind())
            .min()
            .expect("a meld has tiles")
    }

    /// Open melds break menzen; only an ankan is closed.
    pub fn is_open(&self) -> bool {
        !matches!(self, Meld::Ankan { .. })
    }

    pub fn is_kan(&self) -> bool {
        matches!(
            self,
            Meld::Daiminkan { .. } | Meld::Kakan { .. } | Meld::Ankan { .. }
        )
    }

    /// Seat the called tile came from. An ankan has none.
    pub fn called_from(&self) -> Option<Seat> {
        match self {
            Meld::Chi { from, .. }
            | Meld::Pon { from, .. }
            | Meld::Daiminkan { from, .. }
            | Meld::Kakan { from, .. } => Some(*from),
            Meld::Ankan { .. } => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Set {
    /// Run, identified by its lowest kind.
    Shuntsu(TileKind),
    Koutsu(TileKind),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Standard { sets: Vec<Set>, pair: TileKind },
    Chiitoi { pairs: [TileKind; 7] },
    Kokushi { pair: TileKind },
}

const KOKUSHI_KINDS: [u8; 13] = [0, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33];

/// All complete readings of the closed part (`14 - 3 * meld_count` tiles).
pub fn decompose(closed: &Counts, meld_count: usize) -> Vec<Shape> {
    let total: usize = closed.iter().map(|&c| c as usize).sum();
    if meld_count > 4 || total != 14 - 3 * meld_count {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut work = *closed;
    for p in 0..34usize {
        if work[p] >= 2 {
            work[p] -= 2;
            let mut sets = Vec::new();
            standard_sets(&mut work, &mut sets, TileKind(p as u8), &mut out);
            work[p] += 2;
        }
    }
    if meld_count == 0 {
        if closed.iter().all(|&c| c == 0 || c == 2)
            && closed.iter().filter(|&&c| c == 2).count() == 7
        {
            let mut pairs = [TileKind(0); 7];
            let mut n = 0;
            for (k, &c) in closed.iter().enumerate() {
                if c == 2 {
                    pairs[n] = TileKind(k as u8);
                    n += 1;
                }
            }
            out.push(Shape::Chiitoi { pairs });
        }
        if let Some(pair) = kokushi_pair(closed) {
            out.push(Shape::Kokushi { pair });
        }
    }
    out
}

fn kokushi_pair(c: &Counts) -> Option<TileKind> {
    if c.iter()
        .enumerate()
        .any(|(k, &n)| n > 0 && !KOKUSHI_KINDS.contains(&(k as u8)))
    {
        return None;
    }
    let mut pair = None;
    for &k in &KOKUSHI_KINDS {
        match c[k as usize] {
            1 => {}
            2 if pair.is_none() => pair = Some(TileKind(k)),
            _ => return None,
        }
    }
    pair
}

/// Recursively take the lowest remaining tile as a koutsu or shuntsu.
fn standard_sets(c: &mut Counts, sets: &mut Vec<Set>, pair: TileKind, out: &mut Vec<Shape>) {
    let Some(i) = c.iter().position(|&n| n > 0) else {
        out.push(Shape::Standard {
            sets: sets.clone(),
            pair,
        });
        return;
    };
    if c[i] >= 3 {
        c[i] -= 3;
        sets.push(Set::Koutsu(TileKind(i as u8)));
        standard_sets(c, sets, pair, out);
        sets.pop();
        c[i] += 3;
    }
    let kind = TileKind(i as u8);
    if kind.number().is_some_and(|n| n <= 7) && c[i + 1] > 0 && c[i + 2] > 0 {
        c[i] -= 1;
        c[i + 1] -= 1;
        c[i + 2] -= 1;
        sets.push(Set::Shuntsu(kind));
        standard_sets(c, sets, pair, out);
        sets.pop();
        c[i] += 1;
        c[i + 1] += 1;
        c[i + 2] += 1;
    }
}

/// Kinds that complete the 13-side hand (`13 - 3 * meld_count` closed tiles).
///
/// A kind counts even if the closed part already holds all four copies (the
/// reading then needs a fifth tile); `is_pure_karaten` handles that case.
pub fn waits(closed: &Counts, meld_count: usize) -> Vec<TileKind> {
    let mut work = *closed;
    let mut out = Vec::new();
    for k in 0..34usize {
        work[k] += 1;
        if !decompose(&work, meld_count).is_empty() {
            out.push(TileKind(k as u8));
        }
        work[k] -= 1;
    }
    out
}

/// True when every wait has all four copies in the player's own closed hand and melds.
/// An empty wait list is not karaten (that hand is plain noten).
pub fn is_pure_karaten(closed: &Counts, melds: &[Meld], waits: &[TileKind]) -> bool {
    if waits.is_empty() {
        return false;
    }
    let mut held = *closed;
    for m in melds {
        for t in m.tiles() {
            held[t.kind().0 as usize] += 1;
        }
    }
    waits.iter().all(|w| held[w.0 as usize] >= 4)
}

/// Build counts from notation such as `"1112345678999m"` or `"11z"` (z = honors 1-7).
/// Digits apply to the following suit letter; multiple groups may be concatenated.
pub fn counts_from_notation(s: &str) -> Counts {
    let mut c = [0u8; 34];
    let mut digits: Vec<u8> = Vec::new();
    for ch in s.chars() {
        if let Some(d) = ch.to_digit(10) {
            digits.push(d as u8);
        } else {
            let base = match ch {
                'm' => 0,
                'p' => 9,
                's' => 18,
                'z' => 27,
                _ => panic!("bad notation char {ch}"),
            };
            for d in digits.drain(..) {
                c[(base + d - 1) as usize] += 1;
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(s: &str) -> Counts {
        counts_from_notation(s)
    }

    #[test]
    fn nine_gates_waits_on_all_nine_man() {
        let w = waits(&n("1112345678999m"), 0);
        assert_eq!(w, (0..9).map(TileKind).collect::<Vec<_>>());
    }

    #[test]
    fn chiitoi_and_ryanpeikou_both_listed() {
        let shapes = decompose(&n("22334455667788p"), 0);
        assert!(shapes.iter().any(|s| matches!(s, Shape::Chiitoi { .. })));
        assert!(shapes.iter().any(|s| matches!(s, Shape::Standard { .. })));
        // 345p 345p 678p 678p leaves 22p as the pair.
        let expected = Shape::Standard {
            sets: vec![
                Set::Shuntsu(TileKind(11)),
                Set::Shuntsu(TileKind(11)),
                Set::Shuntsu(TileKind(14)),
                Set::Shuntsu(TileKind(14)),
            ],
            pair: TileKind(10),
        };
        assert!(shapes.contains(&expected));
    }

    #[test]
    fn kokushi_13_wait() {
        let w = waits(&n("19m19p19s1234567z"), 0);
        assert_eq!(w.len(), 13);
        let shapes = decompose(&n("19m19p19s12345677z"), 0);
        assert_eq!(shapes, vec![Shape::Kokushi { pair: TileKind(33) }]);
    }

    #[test]
    fn no_waits_for_noten() {
        assert!(waits(&n("13579m2468p1357s"), 0).is_empty());
    }

    #[test]
    fn karaten_1111m_tanki() {
        // Hand holds all four 2m; the only wait is 2m.
        let closed = n("2222m456p789p111s");
        let w = waits(&closed, 0);
        assert_eq!(w, vec![TileKind(1)]);
        assert!(is_pure_karaten(&closed, &[], &w));
        // A tanki wait on a tile the hand does not hold is not karaten.
        let closed = n("222m456p789p111s9s");
        let w = waits(&closed, 0);
        assert!(!is_pure_karaten(&closed, &[], &w));
    }

    #[test]
    fn open_hand_decomposes_with_melds() {
        // One meld: closed part has 11 tiles.
        let shapes = decompose(&n("123m456p789s1155z"), 1);
        assert!(shapes.is_empty()); // 13 tiles: wrong size
        let shapes = decompose(&n("123m456p789s11z"), 1);
        assert_eq!(shapes.len(), 1);
        assert_eq!(waits(&n("123m456p79s11z"), 1), vec![TileKind(25)]);
    }

    #[test]
    fn meld_helpers() {
        let chi = Meld::Chi {
            tiles: [TileId(0), TileId(4), TileId(8)],
            called: TileId(4),
            from: Seat(3),
        };
        assert_eq!(chi.kind(), TileKind(0));
        assert!(chi.is_open() && !chi.is_kan());
        let ankan = Meld::Ankan {
            tiles: [TileId(0), TileId(1), TileId(2), TileId(3)],
        };
        assert!(!ankan.is_open() && ankan.is_kan());
    }
}
