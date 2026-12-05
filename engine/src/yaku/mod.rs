//! Yaku detection (09 section 6).

mod exclusion;
mod local;
mod original;
mod standard;
mod yakuman;

use crate::fu::{Group, WaitKind, WinContext, groups};
use crate::hand::{Meld, Set, Shape};
use crate::rules::Rules;
use crate::tile::TileKind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum Yaku {
    // situational
    Riichi,
    DoubleRiichi,
    Ippatsu,
    MenzenTsumo,
    Haitei,
    Houtei,
    Rinshan,
    Chankan,
    // standard
    Pinfu,
    Tanyao,
    Iipeikou,
    YakuhaiSeatWind,
    YakuhaiRoundWind,
    Haku,
    Hatsu,
    Chun,
    Chiitoitsu,
    SanshokuDoujun,
    Ittsu,
    Chanta,
    SanshokuDoukou,
    Sanankou,
    Sankantsu,
    Toitoi,
    Shousangen,
    Honroutou,
    Honitsu,
    Junchan,
    Ryanpeikou,
    Chinitsu,
    // yakuman
    Kokushi,
    Kokushi13,
    Suuankou,
    SuuankouTanki,
    Daisangen,
    Shousuushii,
    Daisuushii,
    Tsuuiisou,
    Chinroutou,
    Ryuuiisou,
    JunseiRyuuiisou,
    Chuuren,
    JunseiChuuren,
    Suukantsu,
    Tenhou,
    Chiihou,
    // local yakuman
    Renhou,
    SekijouSannen,
    Daisharin,
    Daichikurin,
    Daisuurin,
    Benikujaku,
    Hyakumangoku,
    Kinmonkyou,
    Suurenkou,
    Kokuiisou,
    Daichisei,
    // Trickcal originals
    SevenSisters,
    WorldTreeEldr,
    Bolttagu,
    CultLeaderAdvent,
}

/// Han of a yaku; `menzen` false applies the open-hand reduction.
pub fn han(y: Yaku, menzen: bool) -> u32 {
    use Yaku::*;
    let reduced = |closed: u32| if menzen { closed } else { closed - 1 };
    match y {
        Riichi | Ippatsu | MenzenTsumo | Haitei | Houtei | Rinshan | Chankan | Pinfu | Tanyao
        | Iipeikou | YakuhaiSeatWind | YakuhaiRoundWind | Haku | Hatsu | Chun => 1,
        DoubleRiichi | Chiitoitsu | SanshokuDoukou | Sanankou | Sankantsu | Toitoi | Shousangen
        | Honroutou => 2,
        SanshokuDoujun | Ittsu | Chanta => reduced(2),
        Honitsu | Junchan => reduced(3),
        Ryanpeikou => 3,
        Chinitsu => reduced(6),
        CultLeaderAdvent => reduced(6),
        Kokushi13 | SuuankouTanki | Daisuushii | JunseiChuuren | JunseiRyuuiisou | Daichisei
        | WorldTreeEldr => 26,
        _ => 13,
    }
}

/// Yaku of one shape, trying every reading of the win tile and keeping the
/// reading with the most han (first on a tie).
pub fn detect(shape: &Shape, melds: &[Meld], ctx: &WinContext, rules: &Rules) -> Vec<Yaku> {
    let mut best: Option<(u32, Vec<Yaku>)> = None;
    for wait in crate::fu::wait_kinds(shape, ctx.win_tile) {
        let found = detect_with_wait(shape, melds, ctx, rules, wait);
        let total: u32 = found.iter().map(|&y| han(y, ctx.menzen)).sum();
        if best.as_ref().is_none_or(|(b, _)| total > *b) {
            best = Some((total, found));
        }
    }
    best.map(|(_, v)| v).unwrap_or_default()
}

/// A shape read under one wait, with the data every detector needs.
pub(crate) struct Analysis<'a> {
    pub shape: &'a Shape,
    pub ctx: &'a WinContext,
    pub wait: WaitKind,
    /// Sets of a standard hand (melds included); empty for chiitoitsu and kokushi.
    pub groups: Vec<Group>,
    /// Every tile of the hand, melds included (a kan counts four).
    pub counts: [u8; 34],
    pub menzen: bool,
}

impl<'a> Analysis<'a> {
    fn new(shape: &'a Shape, melds: &[Meld], ctx: &'a WinContext, wait: WaitKind) -> Self {
        let mut counts = [0u8; 34];
        match shape {
            Shape::Standard { sets, pair } => {
                for set in sets {
                    match *set {
                        Set::Shuntsu(k) => (0..3).for_each(|i| counts[(k.0 + i) as usize] += 1),
                        Set::Koutsu(k) => counts[k.0 as usize] += 3,
                    }
                }
                counts[pair.0 as usize] += 2;
            }
            Shape::Chiitoi { pairs } => pairs.iter().for_each(|k| counts[k.0 as usize] += 2),
            Shape::Kokushi { pair } => {
                for k in [0u8, 8, 9, 17, 18, 26, 27, 28, 29, 30, 31, 32, 33] {
                    counts[k as usize] += 1;
                }
                counts[pair.0 as usize] += 1;
            }
        }
        for m in melds {
            for t in m.tiles() {
                counts[t.kind().0 as usize] += 1;
            }
        }
        Analysis {
            shape,
            ctx,
            wait,
            groups: groups(shape, melds, ctx, wait),
            counts,
            menzen: ctx.menzen,
        }
    }

    pub fn pair(&self) -> Option<TileKind> {
        match self.shape {
            Shape::Standard { pair, .. } => Some(*pair),
            _ => None,
        }
    }

    pub fn is_standard(&self) -> bool {
        matches!(self.shape, Shape::Standard { .. })
    }

    fn concealed_triplet(&self, group: &Group) -> bool {
        !group.shuntsu && (!group.open || self.ctx.concealed_pons & (1_u64 << group.kind.0) != 0)
    }

    pub fn is_chiitoi(&self) -> bool {
        matches!(self.shape, Shape::Chiitoi { .. })
    }

    /// Every tile of the hand satisfies `f`.
    pub fn all_tiles(&self, f: impl Fn(TileKind) -> bool) -> bool {
        self.counts
            .iter()
            .enumerate()
            .all(|(k, &c)| c == 0 || f(TileKind(k as u8)))
    }

    pub fn koutsu(&self) -> impl Iterator<Item = &Group> {
        self.groups.iter().filter(|g| !g.shuntsu)
    }

    pub fn shuntsu(&self) -> impl Iterator<Item = &Group> {
        self.groups.iter().filter(|g| g.shuntsu)
    }

    /// Number of suits (man, pin, sou) present, and whether any honor is present.
    pub fn suits_and_honors(&self) -> (usize, bool) {
        let suits = (0..3)
            .filter(|s| self.counts[s * 9..s * 9 + 9].iter().any(|&c| c > 0))
            .count();
        (suits, self.counts[27..].iter().any(|&c| c > 0))
    }
}

/// Yaku for one wait reading (pinfu and suuankou depend on the wait).
pub fn detect_with_wait(
    shape: &Shape,
    melds: &[Meld],
    ctx: &WinContext,
    rules: &Rules,
    wait: WaitKind,
) -> Vec<Yaku> {
    let an = Analysis::new(shape, melds, ctx, wait);
    let mut out = Vec::new();
    for (on, y) in [
        (ctx.riichi, Yaku::Riichi),
        (ctx.double_riichi, Yaku::DoubleRiichi),
        (ctx.ippatsu, Yaku::Ippatsu),
        (ctx.tsumo && ctx.menzen, Yaku::MenzenTsumo),
        (ctx.haitei, Yaku::Haitei),
        (ctx.houtei, Yaku::Houtei),
        (ctx.rinshan, Yaku::Rinshan),
        (ctx.chankan, Yaku::Chankan),
    ] {
        if on {
            out.push(y);
        }
    }
    standard::detect(&an, &mut out);
    yakuman::detect(&an, &mut out);
    local::detect(&an, &rules.local_yakuman, &mut out);
    original::detect(&an, &mut out);
    exclusion::apply(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hand::{counts_from_notation, decompose};
    use crate::rules::LocalYakumanSet;
    use crate::tile::{Seat, TileId, TileKind};
    use Yaku::*;

    /// Seat wind South, round wind East.
    fn ctx(win: &str, tsumo: bool, menzen: bool) -> WinContext {
        let w = counts_from_notation(win)
            .iter()
            .position(|&c| c > 0)
            .expect("one tile") as u8;
        WinContext::new(TileKind(28), TileKind(27), TileKind(w), tsumo, menzen)
    }

    fn ron(win: &str) -> WinContext {
        ctx(win, false, true)
    }

    fn ankan(k: u8) -> Meld {
        let b = k * 4;
        Meld::Ankan {
            tiles: [TileId(b), TileId(b + 1), TileId(b + 2), TileId(b + 3)],
        }
    }

    fn daiminkan(k: u8) -> Meld {
        let b = k * 4;
        Meld::Daiminkan {
            tiles: [TileId(b), TileId(b + 1), TileId(b + 2), TileId(b + 3)],
            called: TileId(b),
            from: Seat(1),
        }
    }

    fn pon(k: u8) -> Meld {
        let b = k * 4;
        Meld::Pon {
            tiles: [TileId(b), TileId(b + 1), TileId(b + 2)],
            called: TileId(b),
            from: Seat(1),
        }
    }

    fn read_with(closed: &str, melds: &[Meld], c: &WinContext, rules: &Rules) -> Vec<Vec<Yaku>> {
        let shapes = decompose(&counts_from_notation(closed), melds.len());
        assert!(!shapes.is_empty(), "{closed} is not a complete hand");
        shapes.iter().map(|s| detect(s, melds, c, rules)).collect()
    }

    fn read(closed: &str, melds: &[Meld], c: &WinContext) -> Vec<Vec<Yaku>> {
        read_with(closed, melds, c, &Rules::default())
    }

    fn any(rs: &[Vec<Yaku>], y: Yaku) -> bool {
        rs.iter().any(|r| r.contains(&y))
    }

    fn only(rs: &[Vec<Yaku>]) -> &Vec<Yaku> {
        assert_eq!(rs.len(), 1, "expected one reading");
        &rs[0]
    }

    const PINFU_HAND: &str = "123m456p789s234s55p";

    // ---- situational ----

    #[test]
    fn situational_flags() {
        let mut c = ron("4p");
        c.riichi = true;
        c.ippatsu = true;
        c.haitei = true;
        c.houtei = true;
        c.rinshan = true;
        c.chankan = true;
        let r = read(PINFU_HAND, &[], &c);
        for y in [Riichi, Ippatsu, Haitei, Houtei, Rinshan, Chankan] {
            assert!(any(&r, y), "{y:?}");
        }
        assert!(!any(&r, MenzenTsumo));
        let t = ctx("4p", true, true);
        assert!(any(&read(PINFU_HAND, &[], &t), MenzenTsumo));
        let open_tsumo = ctx("4p", true, false);
        assert!(!any(
            &read("456p789s234s55p", &[pon(0)], &open_tsumo),
            MenzenTsumo
        ));
    }

    #[test]
    fn double_riichi_excludes_riichi() {
        let mut c = ron("4p");
        c.riichi = true;
        c.double_riichi = true;
        let r = read(PINFU_HAND, &[], &c);
        assert!(any(&r, DoubleRiichi));
        assert!(!any(&r, Riichi));
    }

    #[test]
    fn tenhou_chiihou_renhou_flags() {
        let mut c = ctx("4p", true, true);
        c.tenhou = true;
        assert!(any(&read(PINFU_HAND, &[], &c), Tenhou));
        let mut c = ctx("4p", true, true);
        c.chiihou = true;
        assert!(any(&read(PINFU_HAND, &[], &c), Chiihou));
        let mut c = ron("4p");
        c.renhou = true;
        assert!(any(&read(PINFU_HAND, &[], &c), Renhou));
        let off = Rules {
            local_yakuman: LocalYakumanSet {
                renhou: false,
                ..LocalYakumanSet::default()
            },
            ..Rules::default()
        };
        assert!(!any(&read_with(PINFU_HAND, &[], &c, &off), Renhou));
    }

    // ---- standard yaku ----

    #[test]
    fn pinfu_needs_ryanmen_and_plain_pair() {
        assert!(any(&read(PINFU_HAND, &[], &ron("4p")), Pinfu));
        // 5p: kanchan or tanki only
        assert!(!any(&read(PINFU_HAND, &[], &ron("5p")), Pinfu));
        // yakuhai pair (seat wind South)
        assert!(!any(&read("123m456p789s234s22z", &[], &ron("4p")), Pinfu));
        // open hand
        assert!(!any(
            &read("456p789s234s55p", &[pon(0)], &ctx("4p", false, false)),
            Pinfu
        ));
    }

    #[test]
    fn tanyao_and_iipeikou() {
        let r = read("234m456p678s345s55p", &[], &ron("4p"));
        assert!(any(&r, Tanyao));
        assert!(!any(&read(PINFU_HAND, &[], &ron("4p")), Tanyao));
        let r = read("112233m456p789s55p", &[], &ron("4p"));
        assert!(any(&r, Iipeikou));
        assert!(!any(&r, Ryanpeikou));
        // not closed: no iipeikou
        let r = read("123m456p789s55p", &[pon(0)], &ctx("4p", false, false));
        assert!(!any(&r, Iipeikou));
    }

    #[test]
    fn ryanpeikou_excludes_iipeikou() {
        let r = read("112233m445566p88s", &[], &ron("1m"));
        assert!(any(&r, Ryanpeikou));
        assert!(!any(&r, Iipeikou));
        assert!(any(&r, Chiitoitsu));
    }

    #[test]
    fn yakuhai_each_kind() {
        // seat South, round East
        let r = read("123m456p789s222z55p", &[], &ron("1m"));
        assert!(any(&r, YakuhaiSeatWind) && !any(&r, YakuhaiRoundWind));
        let r = read("123m456p789s111z55p", &[], &ron("1m"));
        assert!(any(&r, YakuhaiRoundWind) && !any(&r, YakuhaiSeatWind));
        let r = read("123m456p789s333z55p", &[], &ron("1m"));
        assert!(!any(&r, YakuhaiRoundWind) && !any(&r, YakuhaiSeatWind));
        assert!(any(&read("123m456p789s555z55p", &[], &ron("1m")), Haku));
        assert!(any(&read("123m456p789s666z55p", &[], &ron("1m")), Hatsu));
        assert!(any(&read("123m456p789s777z55p", &[], &ron("1m")), Chun));
        // double wind: seat East in East round counts twice
        let mut c = ron("1m");
        c.seat_wind = TileKind(27);
        let r = read("123m456p789s111z55p", &[], &c);
        assert!(any(&r, YakuhaiRoundWind) && any(&r, YakuhaiSeatWind));
        // a pair gives nothing
        assert!(!any(&read("123m456p789s234s55z", &[], &ron("1m")), Haku));
    }

    #[test]
    fn chiitoitsu() {
        let r = read("1133m2244p5577s11z", &[], &ron("1z"));
        let r = only(&r);
        assert!(r.contains(&Chiitoitsu));
        assert!(!r.contains(&Tanyao));
    }

    #[test]
    fn sanshoku_doujun_ittsu_and_open_han() {
        let r = read("123m123p123s456m99p", &[], &ron("9p"));
        assert!(any(&r, SanshokuDoujun));
        assert!(any(&read("123m456m789m234p55s", &[], &ron("5s")), Ittsu));
        assert_eq!(han(SanshokuDoujun, true), 2);
        assert_eq!(han(SanshokuDoujun, false), 1);
        assert_eq!(han(Ittsu, false), 1);
        assert_eq!(han(Chanta, false), 1);
        assert_eq!(han(Honitsu, false), 2);
        assert_eq!(han(Junchan, false), 2);
        assert_eq!(han(Chinitsu, false), 5);
    }

    #[test]
    fn chanta_junchan_honroutou() {
        let r = read("123m789p123s111z22z", &[], &ron("1m"));
        assert!(any(&r, Chanta) && !any(&r, Junchan));
        let r = read("123m789m123p789s99p", &[], &ron("1m"));
        assert!(any(&r, Junchan) && !any(&r, Chanta));
        let r = read("111m999p111s999s11z", &[], &ron("1m"));
        assert!(any(&r, Honroutou) && any(&r, Toitoi));
        assert!(!any(&r, Chanta));
    }

    #[test]
    fn triplet_yaku() {
        let r = read("222m222p222s456p99s", &[], &ron("4p"));
        assert!(any(&r, SanshokuDoukou));
        // sanankou: ron on a koutsu that is not the winning one
        let r = read("222m333p444s99s456p", &[], &ron("4p"));
        assert!(any(&r, Sanankou));
        // shanpon ron opens that koutsu: only two closed koutsu
        let r = read("222m333p444s99s456p", &[], &ron("4s"));
        assert!(!any(&r, Sanankou));
        let r = read("222m333p444s99s456p", &[], &ctx("4s", true, true));
        assert!(any(&r, Sanankou));
        let r = read("222m555p888s111z99m", &[], &ron("9m"));
        assert!(any(&r, Toitoi));
        let kans = [ankan(0), ankan(11), ankan(22)];
        let r = read("456p22s", &kans, &ron("4p"));
        assert!(any(&r, Sankantsu) && !any(&r, Suukantsu));
    }

    #[test]
    fn shousangen_keeps_yakuhai() {
        let r = read("555z666z77z123m456p", &[], &ron("1m"));
        assert!(any(&r, Shousangen));
        assert!(any(&r, Haku));
        assert!(any(&r, Hatsu));
        assert!(!any(&r, Chun));
    }

    #[test]
    fn honitsu_and_chinitsu() {
        let r = read("123m456m789m111z22z", &[], &ron("1m"));
        assert!(any(&r, Honitsu) && !any(&r, Chinitsu));
        let r = read("123m456m789m111m99m", &[], &ron("1m"));
        assert!(any(&r, Chinitsu) && !any(&r, Honitsu));
    }

    #[test]
    fn chinitsu_excludes_honitsu() {
        let mut v = vec![Honitsu, Chinitsu];
        exclusion::apply(&mut v);
        assert_eq!(v, vec![Chinitsu]);
    }

    // ---- yakuman ----

    #[test]
    fn kokushi_and_13_wait() {
        let r = read("19m19p19s12345677z", &[], &ron("3z"));
        assert!(any(&r, Kokushi) && !any(&r, Kokushi13));
        let r = read("19m19p19s12345677z", &[], &ron("7z"));
        assert!(any(&r, Kokushi13) && !any(&r, Kokushi));
        assert_eq!(han(Kokushi, true), 13);
        assert_eq!(han(Kokushi13, true), 26);
    }

    #[test]
    fn suuankou_tanki_26() {
        let t = |w| ctx(w, true, true);
        let r = read("111m222p333s444z55m", &[], &t("1m"));
        assert!(any(&r, Suuankou) && !any(&r, SuuankouTanki) && !any(&r, Sanankou));
        let r = read("111m222p333s444z55m", &[], &t("5m"));
        assert!(any(&r, SuuankouTanki) && !any(&r, Suuankou));
        assert_eq!(han(SuuankouTanki, true), 26);
        // ron on the shanpon koutsu is not suuankou
        let r = read("111m222p333s444z55m", &[], &ron("1m"));
        assert!(!any(&r, Suuankou) && !any(&r, SuuankouTanki));
        // ron tanki still counts
        let r = read("111m222p333s444z55m", &[], &ron("5m"));
        assert!(any(&r, SuuankouTanki));
    }

    #[test]
    fn dragons_and_winds() {
        let r = read("555z666z777z123m99p", &[], &ron("1m"));
        assert!(any(&r, Daisangen) && !any(&r, Shousangen));
        let r = read("111z222z333z44z123m", &[], &ron("1m"));
        assert!(any(&r, Shousuushii) && !any(&r, Daisuushii));
        let r = read("111z222z333z444z55m", &[], &ron("5m"));
        assert!(any(&r, Daisuushii) && !any(&r, Shousuushii));
    }

    #[test]
    fn daisuushii_26() {
        assert_eq!(han(Daisuushii, false), 26);
        assert_eq!(han(Daisuushii, true), 26);
    }

    #[test]
    fn color_yakuman() {
        let r = read("111z222z555z666z77z", &[], &ron("7z"));
        assert!(any(&r, Tsuuiisou));
        let r = read("111m999m111p999p11s", &[], &ron("1s"));
        assert!(any(&r, Chinroutou) && !any(&r, Honroutou));
        let r = read("234s234s666s888s66z", &[], &ron("2s"));
        assert!(any(&r, Ryuuiisou));
        assert!(!any(&read(PINFU_HAND, &[], &ron("4p")), Ryuuiisou));
    }

    #[test]
    fn pure_all_green_replaces_regular_yakuman_with_double() {
        let with_hatsu = read("234s234s666s888s66z", &[], &ron("2s"));
        assert!(any(&with_hatsu, Ryuuiisou) && !any(&with_hatsu, JunseiRyuuiisou));

        let pure = read("234s234s666s888s22s", &[], &ron("2s"));
        assert!(any(&pure, JunseiRyuuiisou) && !any(&pure, Ryuuiisou));
        let open = read("234s234s888s22s", &[pon(23)], &ctx("2s", false, false));
        assert!(any(&open, JunseiRyuuiisou) && !any(&open, Ryuuiisou));
        assert_eq!(han(JunseiRyuuiisou, false), 26);
        assert_eq!(han(Ryuuiisou, false), 13);

        let contains_red_suit = read("234s234s666s888s55s", &[], &ron("2s"));
        assert!(!any(&contains_red_suit, JunseiRyuuiisou) && !any(&contains_red_suit, Ryuuiisou));
    }

    #[test]
    fn chuuren_and_junsei() {
        let r = read("11123455678999m", &[], &ron("1m"));
        assert!(any(&r, Chuuren) && !any(&r, JunseiChuuren));
        let r = read("11123455678999m", &[], &ron("5m"));
        assert!(any(&r, JunseiChuuren) && !any(&r, Chuuren));
    }

    #[test]
    fn junsei_chuuren_26() {
        assert_eq!(han(JunseiChuuren, true), 26);
        assert_eq!(han(Chuuren, true), 13);
    }

    #[test]
    fn suukantsu_and_tenhou_chiihou() {
        let kans = [ankan(0), ankan(11), daiminkan(22), daiminkan(33)];
        let r = read("99s", &kans, &ron("9s"));
        assert!(any(&r, Suukantsu) && !any(&r, Sankantsu));
        let mut c = ctx("4p", true, true);
        c.tenhou = true;
        c.chiihou = true;
        let r = read(PINFU_HAND, &[], &c);
        assert!(any(&r, Tenhou) && any(&r, Chiihou));
    }

    // ---- local yakuman ----

    #[test]
    fn daisharin_keeps_tanyao_and_chinitsu() {
        let r = read("22334455667788p", &[], &ron("8p"));
        let chiitoi = r
            .iter()
            .find(|v| v.contains(&Daisharin) && !v.contains(&Ryanpeikou))
            .expect("chiitoi reading");
        assert!(chiitoi.contains(&Tanyao) && chiitoi.contains(&Chinitsu));
        assert!(!chiitoi.contains(&Chiitoitsu));
        let standard = r
            .iter()
            .find(|v| v.contains(&Ryanpeikou))
            .expect("standard reading");
        assert!(standard.contains(&Daisharin));
        assert!(standard.contains(&Tanyao) && standard.contains(&Chinitsu));
    }

    #[test]
    fn daichikurin_and_daisuurin() {
        assert!(any(&read("22334455667788s", &[], &ron("8s")), Daichikurin));
        assert!(any(&read("22334455667788m", &[], &ron("8m")), Daisuurin));
        assert!(!any(&read("22334455667788m", &[], &ron("8m")), Daisharin));
    }

    #[test]
    fn local_off_not_detected() {
        let rules = Rules {
            local_yakuman: LocalYakumanSet {
                daisharin: false,
                ..LocalYakumanSet::default()
            },
            ..Rules::default()
        };
        let r = read_with("22334455667788p", &[], &ron("8p"), &rules);
        assert!(!any(&r, Daisharin));
        assert!(any(&r, Chinitsu));
        let on = read("22334455667788p", &[], &ron("8p"));
        assert!(any(&on, Daisharin));
    }

    #[test]
    fn daichisei_is_26_and_excludes_tsuuiisou_chiitoitsu() {
        let r = read("11223344556677z", &[], &ron("7z"));
        let r = only(&r);
        assert!(r.contains(&Daichisei));
        assert!(!r.contains(&Tsuuiisou) && !r.contains(&Chiitoitsu));
        assert_eq!(han(Daichisei, true), 26);
    }

    #[test]
    fn sekijou_sannen() {
        let mut c = ron("4p");
        c.riichi = true;
        c.double_riichi = true;
        c.houtei = true;
        let r = read(PINFU_HAND, &[], &c);
        assert!(any(&r, SekijouSannen) && any(&r, Houtei));
        assert!(!any(&r, DoubleRiichi) && !any(&r, Riichi));
        // double riichi without the last-tile win is not sekijou sannen
        c.houtei = false;
        assert!(!any(&read(PINFU_HAND, &[], &c), SekijouSannen));
    }

    #[test]
    fn benikujaku() {
        assert!(any(
            &read("111s555s777s999s77z", &[], &ron("1s")),
            Benikujaku
        ));
        assert!(any(
            &read("111s555s999s77z", &[pon(24)], &ctx("1s", false, false)),
            Benikujaku
        ));
        assert!(!any(
            &read("111s555s777s999s88s", &[], &ron("1s")),
            Benikujaku
        ));
    }

    #[test]
    fn hyakumangoku_needs_sum_100() {
        let r = read("999888777666m55m", &[], &ron("5m"));
        assert!(any(&r, Hyakumangoku) && !any(&r, Chinitsu));
        let r = read("999888777456m66m", &[], &ron("6m"));
        assert!(!any(&r, Hyakumangoku));
        assert!(any(&r, Chinitsu));
    }

    #[test]
    fn kinmonkyou_and_suurenkou() {
        let r = read("123m345m567m789m99p", &[], &ron("9p"));
        assert!(any(&r, Kinmonkyou));
        // not when open
        let r = read("345m567m789m99p", &[pon(0)], &ctx("9p", false, false));
        assert!(!any(&r, Kinmonkyou));
        let r = read("111m222m333m444m99p", &[], &ron("9p"));
        assert!(any(&r, Suurenkou));
        let r = read("222m333m444m99p", &[pon(0)], &ctx("9p", false, false));
        assert!(any(&r, Suurenkou));
        let r = read("111m222m333m555m99p", &[], &ron("9p"));
        assert!(!any(&r, Suurenkou));
    }

    #[test]
    fn kokuiisou() {
        let r = read("222p444p888p111z22z", &[], &ron("2z"));
        assert!(any(&r, Kokuiisou));
        let r = read("222p444p666p111z22z", &[], &ron("2z"));
        assert!(!any(&r, Kokuiisou));
    }

    // ---- Trickcal originals ----

    #[test]
    fn seven_sisters() {
        let r = read("11m22p33s44m55p66s77m", &[], &ron("7m"));
        let r = only(&r);
        assert!(r.contains(&SevenSisters) && !r.contains(&Chiitoitsu));
        let r = read("11m22p33s44m55p66s88m", &[], &ron("8m"));
        assert!(!any(&r, SevenSisters) && any(&r, Chiitoitsu));
    }

    #[test]
    fn world_tree_eldr() {
        let r = read("123s456s789s666z99s", &[], &ron("9s"));
        assert!(any(&r, WorldTreeEldr));
        assert!(!any(&r, Ittsu) && !any(&r, Hatsu) && !any(&r, Honitsu));
        let r = read("123s456s789s99s", &[pon(32)], &ctx("9s", false, false));
        assert!(any(&r, WorldTreeEldr));
        assert!(!any(&r, Ittsu) && !any(&r, Hatsu) && !any(&r, Honitsu));
        assert_eq!(han(WorldTreeEldr, false), 26);
    }

    #[test]
    fn bolttagu() {
        let r = read("111p222p333p444p99p", &[], &ron("9p"));
        let b = r.iter().find(|v| v.contains(&Bolttagu)).expect("bolttagu");
        assert!(!b.contains(&Chinitsu) && !b.contains(&Toitoi));
        let r = read("222p333p444p99p", &[pon(9)], &ctx("9p", false, false));
        assert!(any(&r, Bolttagu));
        assert_eq!(han(Bolttagu, false), 13);
    }

    #[test]
    fn cult_leader_advent() {
        let r = read("111m222p333s777z66z", &[], &ron("1m"));
        assert!(any(&r, CultLeaderAdvent));
        assert!(any(&r, Chun));
        assert!(!any(&r, Toitoi));
        assert_eq!(han(CultLeaderAdvent, true), 6);
        assert_eq!(han(CultLeaderAdvent, false), 5);
        let r = read("111m222p333s66z", &[pon(33)], &ctx("1m", false, false));
        assert!(any(&r, CultLeaderAdvent) && any(&r, Chun));
    }

    #[test]
    fn exclusion_table_is_exact() {
        let table: &[(Yaku, Yaku)] = &[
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
        for &(top, low) in table {
            let mut v = vec![low, top];
            exclusion::apply(&mut v);
            assert_eq!(v, vec![top], "{top:?} should remove {low:?}");
        }
        // combinations that are not in the table stay
        let mut v = vec![Daisharin, Tanyao, Chinitsu, Ryanpeikou];
        exclusion::apply(&mut v);
        assert_eq!(v, vec![Daisharin, Tanyao, Chinitsu, Ryanpeikou]);
        let mut v = vec![Shousangen, Haku, Hatsu];
        exclusion::apply(&mut v);
        assert_eq!(v.len(), 3);
        // sekijou removes double riichi, and double riichi's own entry still removes riichi
        let mut v = vec![SekijouSannen, DoubleRiichi, Riichi];
        exclusion::apply(&mut v);
        assert_eq!(v, vec![SekijouSannen]);
    }
}
