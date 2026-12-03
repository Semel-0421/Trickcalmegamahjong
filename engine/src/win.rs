//! Win evaluation: yaku + dora + fu over every reading, best reading wins.

use crate::fu::{WinContext, fu, groups, wait_kinds};
use crate::hand::{Counts, Meld, decompose};
use crate::points::{base_points, honba_han};
use crate::rules::Rules;
use crate::tile::{TileId, TileKind};
use crate::yaku::{Yaku, detect_with_wait, han as yaku_han};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct WinResult {
    /// Each yaku with its han (open-hand reduction applied).
    pub yaku: Vec<(Yaku, u32)>,
    pub dora: u32,
    pub red: u32,
    pub ura: u32,
    pub honba_han: u32,
    /// yaku + dora + red + ura + honba_han
    pub han: u32,
    pub fu: u32,
    /// `fu x 2^(han+2)`
    #[serde(deserialize_with = "crate::points::deserialize_points")]
    pub base: i128,
    /// Winning wait of the chosen reading. Omitted from the protocol.
    #[serde(skip)]
    #[cfg_attr(feature = "typescript", ts(skip))]
    pub wait: Option<crate::fu::WaitKind>,
    #[serde(skip)]
    #[cfg_attr(feature = "typescript", ts(skip))]
    pub kotsu: u8,
    #[serde(skip)]
    #[cfg_attr(feature = "typescript", ts(skip))]
    pub shuntsu: u8,
    /// `(kind, shuntsu, kan)` of the chosen reading, melds included.
    #[serde(skip)]
    #[cfg_attr(feature = "typescript", ts(skip))]
    pub bodies: Vec<(TileKind, bool, bool)>,
}

impl PartialEq for WinResult {
    fn eq(&self, other: &Self) -> bool {
        self.yaku == other.yaku
            && self.dora == other.dora
            && self.red == other.red
            && self.ura == other.ura
            && self.honba_han == other.honba_han
            && self.han == other.han
            && self.fu == other.fu
            && self.base == other.base
    }
}

impl Eq for WinResult {}

/// `closed` holds the concealed tiles including the winning tile
/// (`14 - 3 x melds.len()` tiles); `closed_ids` are the same tiles as ids (for red fives).
/// `None` when no reading has a yaku.
#[allow(clippy::too_many_arguments)]
pub fn evaluate(
    closed: &Counts,
    closed_ids: &[TileId],
    melds: &[Meld],
    ctx: &WinContext,
    dora_kinds: &[TileKind],
    ura_kinds: &[TileKind],
    honba: u32,
    rules: &Rules,
) -> Option<WinResult> {
    let win_kind = ctx.win_tile.0 as usize;
    if closed[win_kind] == 0 {
        return None;
    }
    let mut all = *closed;
    let mut red = closed_ids.iter().filter(|t| t.is_red()).count() as u32;
    for m in melds {
        for t in m.tiles() {
            all[t.kind().0 as usize] += 1;
            red += t.is_red() as u32;
        }
    }
    let count = |kinds: &[TileKind]| kinds.iter().map(|k| all[k.0 as usize] as u32).sum::<u32>();
    let dora = count(dora_kinds);
    let ura = if ctx.riichi || ctx.double_riichi {
        count(ura_kinds)
    } else {
        0
    };
    let honba_han = honba_han(honba);

    let mut best: Option<WinResult> = None;
    for shape in decompose(closed, melds.len()) {
        for wait in wait_kinds(&shape, ctx.win_tile) {
            let found = detect_with_wait(&shape, melds, ctx, rules, wait);
            if found.is_empty() {
                continue;
            }
            let yaku: Vec<(Yaku, u32)> = found
                .iter()
                .map(|&y| (y, yaku_han(y, ctx.menzen)))
                .collect();
            let yaku_total: u32 = yaku.iter().map(|(_, h)| h).sum();
            let han = yaku_total + dora + red + ura + honba_han;
            let fu = fu(&shape, melds, ctx, wait, found.contains(&Yaku::Pinfu));
            let base = base_points(fu, han);
            let better = best.as_ref().is_none_or(|b| (base, han) > (b.base, b.han));
            if better {
                let bodies: Vec<(TileKind, bool, bool)> = groups(&shape, melds, ctx, wait)
                    .iter()
                    .map(|g| (g.kind, g.shuntsu, g.kan))
                    .collect();
                let kotsu = bodies.iter().filter(|b| !b.1).count() as u8;
                let shuntsu = bodies.iter().filter(|b| b.1).count() as u8;
                best = Some(WinResult {
                    yaku,
                    dora,
                    red,
                    ura,
                    honba_han,
                    han,
                    fu,
                    base,
                    wait: Some(wait),
                    kotsu,
                    shuntsu,
                    bodies,
                });
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::counts_from_notation;
    use crate::points::{Payment, win_payment};
    use crate::tile::Seat;

    fn ids(closed: &str) -> Vec<TileId> {
        // offset 1 so no red five is picked up by accident
        let c = counts_from_notation(closed);
        let mut out = Vec::new();
        for (k, &n) in c.iter().enumerate() {
            for i in 0..n {
                out.push(TileId(k as u8 * 4 + 1 + i));
            }
        }
        out
    }

    fn ctx(win: &str, tsumo: bool, menzen: bool) -> WinContext {
        let w = counts_from_notation(win)
            .iter()
            .position(|&c| c > 0)
            .expect("one tile") as u8;
        WinContext::new(TileKind(28), TileKind(27), TileKind(w), tsumo, menzen)
    }

    fn kind(s: &str) -> TileKind {
        TileKind(
            counts_from_notation(s)
                .iter()
                .position(|&c| c > 0)
                .expect("one tile") as u8,
        )
    }

    fn eval(
        closed: &str,
        melds: &[Meld],
        c: &WinContext,
        dora: &[TileKind],
        ura: &[TileKind],
        honba: u32,
    ) -> Option<WinResult> {
        evaluate(
            &counts_from_notation(closed),
            &ids(closed),
            melds,
            c,
            dora,
            ura,
            honba,
            &Rules::default(),
        )
    }

    /// Open tanyao: chi 234p, closed 567m 222s 678p 44p, kanchan 7p: 1 han 30 fu.
    fn tanyao_30fu() -> (&'static str, [Meld; 1], WinContext) {
        let chi = Meld::Chi {
            tiles: [TileId(40), TileId(44), TileId(48)],
            called: TileId(44),
            from: Seat(3),
        };
        ("567m222s678p44p", [chi], ctx("7p", false, false))
    }

    fn ron_amount(base: i128) -> i128 {
        match win_payment(base, false, false, Some(Seat(1))) {
            Payment::Ron { amount, .. } => amount,
            _ => unreachable!(),
        }
    }

    #[test]
    fn no_yaku_returns_none() {
        // open, no yaku (456p 789s 234s 99p + chi 123m), 3 dora
        let chi = Meld::Chi {
            tiles: [TileId(0), TileId(4), TileId(8)],
            called: TileId(0),
            from: Seat(3),
        };
        let c = ctx("4p", false, false);
        let dora = [kind("9p"), kind("9p"), kind("4s")];
        assert!(eval("456p789s234s99p", &[chi], &c, &dora, &[], 0).is_none());
    }

    #[test]
    fn dora_does_not_enable_win() {
        // closed ron, no yaku: 222m 345p 789s 456s 99p, kanchan-ish win on 4p -> no pinfu (koutsu)
        let c = ctx("4p", false, true);
        let dora = [kind("2m"), kind("9p")];
        assert!(eval("222m345p789s456s99p", &[], &c, &dora, &[], 0).is_none());
        // same hand with riichi has a yaku and counts the dora
        let mut r = c;
        r.riichi = true;
        let w = eval("222m345p789s456s99p", &[], &r, &dora, &[], 0).expect("riichi hand");
        assert_eq!(w.dora, 3 + 2);
        assert_eq!(w.han, 1 + 5);
    }

    #[test]
    fn honba_adds_han() {
        let (closed, melds, c) = tanyao_30fu();
        let w = eval(closed, &melds, &c, &[], &[], 0).expect("tanyao");
        assert_eq!((w.han, w.fu), (1, 30));
        let w = eval(closed, &melds, &c, &[], &[], 2).expect("tanyao");
        assert_eq!((w.honba_han, w.han, w.fu), (2, 3, 30));
        assert_eq!(ron_amount(w.base), 3_900);
    }

    #[test]
    fn honba_cap() {
        let (closed, melds, c) = tanyao_30fu();
        let w = eval(closed, &melds, &c, &[], &[], 5).expect("tanyao");
        assert_eq!((w.honba_han, w.han), (3, 4));
        assert_eq!(ron_amount(w.base), 7_700);
    }

    #[test]
    fn yakuman_plus_dora() {
        // kokushi (3z win, pair 7z) + 2 dora (the two 7z) = 15
        let c = ctx("3z", false, true);
        let w = eval("19m19p19s12345677z", &[], &c, &[kind("7z")], &[], 0).expect("kokushi");
        assert_eq!(w.yaku, vec![(Yaku::Kokushi, 13)]);
        assert_eq!((w.dora, w.han, w.fu), (2, 15, 25));
        assert_eq!(w.base, 25 * (1i128 << 17));
    }

    #[test]
    fn daisangen_stacks_its_yakuhai() {
        // 09 6.5 only removes shousangen: Haku + Hatsu + Chun count on top of 13
        let c = ctx("1m", false, true);
        let w = eval("555z666z777z123m99p", &[], &c, &[], &[], 0).expect("daisangen");
        let names: Vec<Yaku> = w.yaku.iter().map(|(y, _)| *y).collect();
        for y in [Yaku::Daisangen, Yaku::Haku, Yaku::Hatsu, Yaku::Chun] {
            assert!(names.contains(&y), "{y:?}");
        }
        assert!(!names.contains(&Yaku::Shousangen));
        // 13 + 3 yakuhai + chanta 2 + sanankou 2
        assert_eq!(w.han, 13 + 3 + 2 + 2);
    }

    #[test]
    fn best_reading_chosen() {
        // chiitoi reading: 25 fu, daisharin 13 + tanyao 1 + chinitsu 6 = 20 han
        // standard reading: + ryanpeikou 3 + pinfu 1 = 24 han, 30 fu
        let c = ctx("8p", false, true);
        let w = eval("22334455667788p", &[], &c, &[], &[], 0).expect("daisharin");
        assert_eq!((w.han, w.fu), (24, 30));
        let chiitoi_base = 25 * (1i128 << (20 + 2));
        assert!(w.base > chiitoi_base);
        let names: Vec<Yaku> = w.yaku.iter().map(|(y, _)| *y).collect();
        assert!(names.contains(&Yaku::Ryanpeikou) && names.contains(&Yaku::Pinfu));
    }

    #[test]
    fn red_ura_and_meld_dora() {
        // riichi closed hand with the red 5p (id 52) and ura on 9p
        let closed = "123m456p789s234s99p";
        let mut ids = ids(closed);
        let five_p = ids.iter().position(|t| t.kind() == kind("5p")).unwrap();
        ids[five_p] = TileId(52);
        let mut c = ctx("4p", false, true);
        c.riichi = true;
        let w = evaluate(
            &counts_from_notation(closed),
            &ids,
            &[],
            &c,
            &[],
            &[kind("9p")],
            0,
            &Rules::default(),
        )
        .expect("riichi pinfu");
        assert_eq!((w.red, w.ura), (1, 2));
        assert_eq!(w.han, 1 + 1 + 1 + 2);
        // without riichi there is no ura
        c.riichi = false;
        c.tsumo = true;
        let w = evaluate(
            &counts_from_notation(closed),
            &ids,
            &[],
            &c,
            &[],
            &[kind("9p")],
            0,
            &Rules::default(),
        )
        .expect("tsumo pinfu");
        assert_eq!(w.ura, 0);
        // dora in a meld counts (pon of haku, haku is the dora)
        let pon = Meld::Pon {
            tiles: [TileId(124), TileId(125), TileId(126)],
            called: TileId(124),
            from: Seat(1),
        };
        let c = ctx("4p", false, false);
        let w = eval("456p789s234s99p", &[pon], &c, &[kind("5z")], &[], 0).expect("haku");
        assert_eq!((w.dora, w.han), (3, 1 + 3));
    }
}
