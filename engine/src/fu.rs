//! Fu calculation (09 section 7) and the win context shared with yaku detection.

use crate::hand::{Meld, Set, Shape};
use crate::tile::TileKind;

/// Everything about the winning situation that yaku and fu depend on.
/// The situational flags are filled in by the round (Task 8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WinContext {
    pub seat_wind: TileKind,
    pub round_wind: TileKind,
    pub tsumo: bool,
    /// No open meld (ankan keeps the hand closed).
    pub menzen: bool,
    pub win_tile: TileKind,
    pub rinshan: bool,
    pub riichi: bool,
    pub double_riichi: bool,
    pub ippatsu: bool,
    pub haitei: bool,
    pub houtei: bool,
    pub chankan: bool,
    pub tenhou: bool,
    pub chiihou: bool,
    pub renhou: bool,
    pub(crate) concealed_pons: u64,
}

impl WinContext {
    /// A context with every situational flag off.
    pub fn new(
        seat_wind: TileKind,
        round_wind: TileKind,
        win_tile: TileKind,
        tsumo: bool,
        menzen: bool,
    ) -> WinContext {
        WinContext {
            seat_wind,
            round_wind,
            tsumo,
            menzen,
            win_tile,
            rinshan: false,
            riichi: false,
            double_riichi: false,
            ippatsu: false,
            haitei: false,
            houtei: false,
            chankan: false,
            tenhou: false,
            chiihou: false,
            renhou: false,
            concealed_pons: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitKind {
    Ryanmen,
    Kanchan,
    Penchan,
    Tanki,
    Shanpon,
}

/// One set of a standard hand, melds included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Group {
    /// Lowest kind for a shuntsu, the tile kind for a koutsu or kan.
    pub kind: TileKind,
    pub shuntsu: bool,
    /// Open for fu and for sanankou/suuankou (a shanpon ron makes the koutsu open).
    pub open: bool,
    pub kan: bool,
}

/// Sets of the closed shape plus melds as groups, for the given wait reading.
pub(crate) fn groups(
    shape: &Shape,
    melds: &[Meld],
    ctx: &WinContext,
    wait: WaitKind,
) -> Vec<Group> {
    let mut out = Vec::new();
    if let Shape::Standard { sets, .. } = shape {
        for set in sets {
            out.push(match *set {
                Set::Shuntsu(kind) => Group {
                    kind,
                    shuntsu: true,
                    open: false,
                    kan: false,
                },
                Set::Koutsu(kind) => Group {
                    kind,
                    shuntsu: false,
                    open: !ctx.tsumo && wait == WaitKind::Shanpon && kind == ctx.win_tile,
                    kan: false,
                },
            });
        }
    }
    for m in melds {
        out.push(Group {
            kind: m.kind(),
            shuntsu: matches!(m, Meld::Chi { .. }),
            open: m.is_open(),
            kan: m.is_kan(),
        });
    }
    out
}

/// Every way the win tile can complete this shape.
pub fn wait_kinds(shape: &Shape, win_tile: TileKind) -> Vec<WaitKind> {
    let Shape::Standard { sets, pair } = shape else {
        return vec![WaitKind::Tanki];
    };
    let mut out = Vec::new();
    let mut push = |w: WaitKind| {
        if !out.contains(&w) {
            out.push(w);
        }
    };
    if *pair == win_tile {
        push(WaitKind::Tanki);
    }
    for set in sets {
        match *set {
            Set::Koutsu(k) if k == win_tile => push(WaitKind::Shanpon),
            Set::Shuntsu(low) if (low.0..low.0 + 3).contains(&win_tile.0) => {
                let low_num = low.number().unwrap_or(0);
                push(if win_tile.0 == low.0 + 1 {
                    WaitKind::Kanchan
                } else if (win_tile.0 == low.0 && low_num == 7)
                    || (win_tile.0 == low.0 + 2 && low_num == 1)
                {
                    WaitKind::Penchan
                } else {
                    WaitKind::Ryanmen
                });
            }
            _ => {}
        }
    }
    out
}

fn round_up_10(x: u32) -> u32 {
    x.div_ceil(10) * 10
}

/// Fu for one shape under one wait reading. `is_pinfu` is decided by the caller.
pub fn fu(shape: &Shape, melds: &[Meld], ctx: &WinContext, wait: WaitKind, is_pinfu: bool) -> u32 {
    let pair = match shape {
        Shape::Chiitoi { .. } | Shape::Kokushi { .. } => return 25,
        Shape::Standard { pair, .. } => *pair,
    };
    let mut total = 20;
    if ctx.menzen && !ctx.tsumo {
        total += 10;
    }
    if ctx.tsumo && !is_pinfu {
        total += 2;
    }
    for g in groups(shape, melds, ctx, wait) {
        if g.shuntsu {
            continue;
        }
        let base = match (g.kan, g.open) {
            (false, true) => 2,
            (false, false) => 4,
            (true, true) => 8,
            (true, false) => 16,
        };
        total += if g.kind.is_yaochu() { base * 2 } else { base };
    }
    if (31..=33).contains(&pair.0) {
        total += 2;
    }
    if pair == ctx.seat_wind {
        total += 2;
    }
    if pair == ctx.round_wind {
        total += 2;
    }
    if matches!(
        wait,
        WaitKind::Kanchan | WaitKind::Penchan | WaitKind::Tanki
    ) {
        total += 2;
    }
    if total == 20 && !(is_pinfu && ctx.tsumo) {
        return 30; // open hand with no fu: counted as 30
    }
    round_up_10(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::{counts_from_notation, decompose};
    use crate::tile::{Seat, TileId};

    fn ctx(win: &str, tsumo: bool, menzen: bool) -> WinContext {
        let w = counts_from_notation(win)
            .iter()
            .position(|&c| c > 0)
            .expect("one tile") as u8;
        WinContext::new(TileKind(27), TileKind(27), TileKind(w), tsumo, menzen)
    }

    fn shape_of(closed: &str, melds: usize) -> Shape {
        let shapes = decompose(&counts_from_notation(closed), melds);
        assert_eq!(shapes.len(), 1, "expected a unique reading of {closed}");
        shapes.into_iter().next().unwrap()
    }

    fn pon(first_id: u8) -> Meld {
        Meld::Pon {
            tiles: [TileId(first_id), TileId(first_id + 1), TileId(first_id + 2)],
            called: TileId(first_id),
            from: Seat(1),
        }
    }

    #[test]
    fn pinfu_tsumo_is_20() {
        let s = shape_of("123m456p789s234s55p", 0);
        let c = ctx("4p", true, true);
        assert_eq!(fu(&s, &[], &c, WaitKind::Ryanmen, true), 20);
    }

    #[test]
    fn pinfu_ron_is_30() {
        let s = shape_of("123m456p789s234s55p", 0);
        let c = ctx("4p", false, true);
        assert_eq!(fu(&s, &[], &c, WaitKind::Ryanmen, true), 30);
    }

    #[test]
    fn chiitoi_is_25() {
        let s = shape_of("1133m2244p5577s11z", 0);
        assert!(matches!(s, Shape::Chiitoi { .. }));
        let c = ctx("1z", false, true);
        assert_eq!(fu(&s, &[], &c, WaitKind::Tanki, false), 25);
        let c = ctx("1z", true, true);
        assert_eq!(fu(&s, &[], &c, WaitKind::Tanki, false), 25);
    }

    #[test]
    fn kokushi_is_25() {
        let s = shape_of("19m19p19s12345677z", 0);
        assert!(matches!(s, Shape::Kokushi { .. }));
        for tsumo in [false, true] {
            let c = ctx("7z", tsumo, true);
            assert_eq!(fu(&s, &[], &c, WaitKind::Tanki, false), 25);
        }
    }

    #[test]
    fn closed_ron_haku_koutsu_kanchan_is_40() {
        // 20 + 10 (closed ron) + 8 (closed haku koutsu) + 2 (kanchan)
        let s = shape_of("555z123m789s456p88m", 0);
        let c = ctx("5p", false, true);
        assert_eq!(fu(&s, &[], &c, WaitKind::Kanchan, false), 40);
    }

    #[test]
    fn open_tanyao_all_shuntsu_ron_is_30() {
        let chi = Meld::Chi {
            tiles: [TileId(4), TileId(8), TileId(12)],
            called: TileId(4),
            from: Seat(3),
        };
        let s = shape_of("456p678s345s22p", 1);
        let c = ctx("4p", false, false);
        assert_eq!(fu(&s, &[chi], &c, WaitKind::Ryanmen, false), 30);
    }

    #[test]
    fn ankan_and_double_wind_pair_is_60() {
        // 20 + 2 (tsumo) + 32 (closed yaochu kan) + 4 (double wind pair) = 58 -> 60
        let ankan = Meld::Ankan {
            tiles: [TileId(0), TileId(1), TileId(2), TileId(3)],
        };
        let s = shape_of("456p789s234s11z", 1);
        let c = ctx("4p", true, true);
        assert_eq!(fu(&s, &[ankan], &c, WaitKind::Ryanmen, false), 60);
    }

    #[test]
    fn rinshan_tsumo_gets_two_fu() {
        // open: pon haku (4) + pon 9m (4) + pon 2m (2): ron 20+10 = 30, tsumo 32 -> 40
        let melds = [pon(124), pon(32), pon(4)];
        let s = shape_of("456p22s", 3);
        let ron = ctx("4p", false, false);
        assert_eq!(fu(&s, &melds, &ron, WaitKind::Ryanmen, false), 30);
        let mut rinshan = ctx("4p", true, false);
        rinshan.rinshan = true;
        assert_eq!(fu(&s, &melds, &rinshan, WaitKind::Ryanmen, false), 40);
    }

    #[test]
    fn shanpon_ron_koutsu_is_open() {
        let s = shape_of("555z123m789s456p88m", 0);
        let ron = ctx("5z", false, true);
        // 20 + 10 + 4 (open yaochu koutsu) + 0
        assert_eq!(fu(&s, &[], &ron, WaitKind::Shanpon, false), 40);
        let tsumo = ctx("5z", true, true);
        // 20 + 2 + 8
        assert_eq!(fu(&s, &[], &tsumo, WaitKind::Shanpon, false), 30);
    }

    #[test]
    fn wait_kinds_classify() {
        let s = shape_of("123m456p789s234s55p", 0);
        assert_eq!(wait_kinds(&s, TileKind(2)), vec![WaitKind::Penchan]);
        assert_eq!(wait_kinds(&s, TileKind(1)), vec![WaitKind::Kanchan]);
        assert_eq!(wait_kinds(&s, TileKind(12)), vec![WaitKind::Ryanmen]);
        assert_eq!(
            wait_kinds(&s, TileKind(13)),
            vec![WaitKind::Tanki, WaitKind::Kanchan]
        );
        assert_eq!(wait_kinds(&s, TileKind(26)), vec![WaitKind::Ryanmen]);
        assert_eq!(wait_kinds(&s, TileKind(24)), vec![WaitKind::Penchan]);
    }
}
