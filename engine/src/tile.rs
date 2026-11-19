//! Tile identities, kinds, seats and dora math.

use serde::{Deserialize, Serialize};

/// A physical tile, 0..136. Four copies per kind; ids 16, 52, 88 are the red fives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct TileId(pub u8);

/// A tile kind, 0..34: 0-8 man, 9-17 pin, 18-26 sou, 27-30 E S W N, 31-33 haku hatsu chun.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct TileKind(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Suit {
    Man,
    Pin,
    Sou,
}

/// A seat, 0..4. Seat 0 is the first dealer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct Seat(pub u8);

pub const RED_FIVE_IDS: [u8; 3] = [16, 52, 88];

/// First id of the disguise range: `DISGUISE_BASE + kind` is how 바롱's disguised river tile
/// is shown to the other seats. Real tiles are 0..136, so it never equals a real tile id.
pub const DISGUISE_BASE: u8 = 136;

impl TileId {
    /// The id other seats see for a river tile disguised as `kind` (바롱).
    pub fn disguised_as(kind: TileKind) -> TileId {
        TileId(DISGUISE_BASE + kind.0)
    }

    pub fn kind(self) -> TileKind {
        if (DISGUISE_BASE..DISGUISE_BASE + 34).contains(&self.0) {
            return TileKind(self.0 - DISGUISE_BASE);
        }
        TileKind(self.0 / 4)
    }

    pub fn is_red(self) -> bool {
        RED_FIVE_IDS.contains(&self.0)
    }
}

impl TileKind {
    pub fn suit(self) -> Option<Suit> {
        match self.0 {
            0..=8 => Some(Suit::Man),
            9..=17 => Some(Suit::Pin),
            18..=26 => Some(Suit::Sou),
            _ => None,
        }
    }

    /// Rank 1..=9 for suited tiles, `None` for honors.
    pub fn number(self) -> Option<u8> {
        if self.0 < 27 {
            Some(self.0 % 9 + 1)
        } else {
            None
        }
    }

    /// 1 or 9 of a suit (honors are not terminals).
    pub fn is_terminal(self) -> bool {
        matches!(self.number(), Some(1 | 9))
    }

    pub fn is_honor(self) -> bool {
        (27..34).contains(&self.0)
    }

    pub fn is_yaochu(self) -> bool {
        self.is_terminal() || self.is_honor()
    }

    /// The dora kind for this indicator (9 wraps to 1, N to E, chun to haku).
    pub fn dora_from_indicator(self) -> TileKind {
        let k = self.0;
        let next = match k {
            0..=26 => {
                if k % 9 == 8 {
                    k - 8
                } else {
                    k + 1
                }
            }
            27..=30 => 27 + (k - 27 + 1) % 4,
            _ => 31 + (k - 31 + 1) % 3,
        };
        TileKind(next)
    }
}

impl Seat {
    pub fn next(self) -> Seat {
        Seat((self.0 + 1) % 4)
    }

    /// Counter-clockwise distance from `from` to `self`: 0 = same seat,
    /// 1 = shimocha (next to act after `from`), 2 = toimen, 3 = kamicha.
    pub fn relative(self, from: Seat) -> u8 {
        (self.0 + 4 - from.0) % 4
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dora_wraps() {
        assert_eq!(TileKind(8).dora_from_indicator(), TileKind(0)); // 9m -> 1m
        assert_eq!(TileKind(30).dora_from_indicator(), TileKind(27)); // N -> E
        assert_eq!(TileKind(33).dora_from_indicator(), TileKind(31)); // chun -> haku
        assert_eq!(TileKind(29).dora_from_indicator(), TileKind(30)); // W -> N
        assert_eq!(TileKind(17).dora_from_indicator(), TileKind(9)); // 9p -> 1p
        assert_eq!(TileKind(0).dora_from_indicator(), TileKind(1));
    }

    #[test]
    fn red_ids() {
        let reds: Vec<TileId> = (0..136).map(TileId).filter(|t| t.is_red()).collect();
        assert_eq!(reds.len(), 3);
        let kinds: Vec<u8> = reds.iter().map(|t| t.kind().0).collect();
        assert_eq!(kinds, vec![4, 13, 22]);
    }

    #[test]
    fn kind_helpers() {
        assert_eq!(TileKind(4).number(), Some(5));
        assert_eq!(TileKind(9).suit(), Some(Suit::Pin));
        assert!(TileKind(26).is_terminal());
        assert!(!TileKind(27).is_terminal());
        assert!(TileKind(27).is_honor() && TileKind(27).is_yaochu());
        assert!(!TileKind(1).is_yaochu());
    }

    #[test]
    fn seat_math() {
        assert_eq!(Seat(3).next(), Seat(0));
        assert_eq!(Seat(1).relative(Seat(0)), 1);
        assert_eq!(Seat(0).relative(Seat(1)), 3);
    }
}
