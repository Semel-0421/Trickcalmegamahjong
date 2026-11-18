//! Complete lower-yaku exclusion (09 section 6.5): exactly the table, nothing else.

use super::Yaku::{self, *};

/// (higher yaku, lower yaku it removes).
pub const TABLE: &[(Yaku, Yaku)] = &[
    (Ryanpeikou, Iipeikou),
    (Junchan, Chanta),
    (Chinitsu, Honitsu),
    (DoubleRiichi, Riichi),
    (Honroutou, Chanta),
    (Suuankou, Sanankou),
    (SuuankouTanki, Sanankou),
    (Suukantsu, Sankantsu),
    (Daisangen, Shousangen),
    (Daisuushii, Shousuushii),
    (Chinroutou, Honroutou),
    (JunseiChuuren, Chuuren),
    (Kokushi13, Kokushi),
    (SekijouSannen, DoubleRiichi),
    (Daisharin, Chiitoitsu),
    (Daichikurin, Chiitoitsu),
    (Daisuurin, Chiitoitsu),
    (Daichisei, Chiitoitsu),
    (Daichisei, Tsuuiisou),
    (Hyakumangoku, Chinitsu),
    (SevenSisters, Chiitoitsu),
    (WorldTreeEldr, Ittsu),
    (WorldTreeEldr, Hatsu),
    (WorldTreeEldr, Honitsu),
    (Bolttagu, Chinitsu),
    (Bolttagu, Toitoi),
    (CultLeaderAdvent, Toitoi),
];

/// Removes every yaku that some present yaku excludes. Entries are matched
/// against the original list, so a removed yaku still removes its own lower yaku.
pub fn apply(yaku: &mut Vec<Yaku>) {
    let present = yaku.clone();
    yaku.retain(|y| {
        !TABLE
            .iter()
            .any(|(top, low)| low == y && present.contains(top))
    });
}
