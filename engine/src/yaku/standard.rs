//! Standard yaku (09 section 6.1) apart from the situational flags.

use super::{Analysis, Yaku};
use crate::fu::{Group, WaitKind};
use crate::hand::Shape;
use crate::tile::TileKind;

fn is_yakuhai_pair(an: &Analysis, k: TileKind) -> bool {
    (31..=33).contains(&k.0) || k == an.ctx.seat_wind || k == an.ctx.round_wind
}

fn group_has_yaochu(g: &Group) -> bool {
    if g.shuntsu {
        matches!(g.kind.number(), Some(1 | 7))
    } else {
        g.kind.is_yaochu()
    }
}

pub(super) fn detect(an: &Analysis, out: &mut Vec<Yaku>) {
    let ctx = an.ctx;
    if an.is_chiitoi() {
        out.push(Yaku::Chiitoitsu);
    }
    if an.all_tiles(|k| !k.is_yaochu()) {
        out.push(Yaku::Tanyao);
    }
    if let Some(pair) = an.pair() {
        if an.menzen
            && an.groups.len() == 4
            && an.groups.iter().all(|g| g.shuntsu)
            && !is_yakuhai_pair(an, pair)
            && an.wait == WaitKind::Ryanmen
        {
            out.push(Yaku::Pinfu);
        }
        if an.menzen {
            let mut lows: Vec<u8> = an.shuntsu().filter(|g| !g.open).map(|g| g.kind.0).collect();
            lows.sort_unstable();
            let mut pairs = 0;
            let mut i = 0;
            while i < lows.len() {
                let run = lows[i..].iter().take_while(|&&l| l == lows[i]).count();
                pairs += run / 2;
                i += run;
            }
            match pairs {
                0 => {}
                1 => out.push(Yaku::Iipeikou),
                _ => out.push(Yaku::Ryanpeikou),
            }
        }
        for g in an.koutsu() {
            match g.kind.0 {
                31 => out.push(Yaku::Haku),
                32 => out.push(Yaku::Hatsu),
                33 => out.push(Yaku::Chun),
                27..=30 => {
                    if g.kind == ctx.seat_wind {
                        out.push(Yaku::YakuhaiSeatWind);
                    }
                    if g.kind == ctx.round_wind {
                        out.push(Yaku::YakuhaiRoundWind);
                    }
                }
                _ => {}
            }
        }
        if (1..=7u8).any(|n| (0..3u8).all(|s| an.shuntsu().any(|g| g.kind.0 == s * 9 + n - 1))) {
            out.push(Yaku::SanshokuDoujun);
        }
        if (0..3u8).any(|s| {
            [0u8, 3, 6]
                .iter()
                .all(|&o| an.shuntsu().any(|g| g.kind.0 == s * 9 + o))
        }) {
            out.push(Yaku::Ittsu);
        }
        if an.groups.iter().all(group_has_yaochu)
            && pair.is_yaochu()
            && an.shuntsu().next().is_some()
        {
            let honor =
                pair.is_honor() || an.groups.iter().any(|g| !g.shuntsu && g.kind.is_honor());
            out.push(if honor { Yaku::Chanta } else { Yaku::Junchan });
        }
        if (0..9u8).any(|n| (0..3u8).all(|s| an.koutsu().any(|g| g.kind.0 == s * 9 + n))) {
            out.push(Yaku::SanshokuDoukou);
        }
        if an.koutsu().filter(|g| an.concealed_triplet(g)).count() >= 3 {
            out.push(Yaku::Sanankou);
        }
        if an.groups.iter().filter(|g| g.kan).count() >= 3 {
            out.push(Yaku::Sankantsu);
        }
        if an.groups.iter().all(|g| !g.shuntsu) {
            out.push(Yaku::Toitoi);
        }
        let dragons = an
            .koutsu()
            .filter(|g| (31..=33).contains(&g.kind.0))
            .count();
        if dragons == 2 && (31..=33).contains(&pair.0) {
            out.push(Yaku::Shousangen);
        }
    }
    // tile conditions, valid for every shape
    let (suits, honor) = an.suits_and_honors();
    let terminal = an
        .counts
        .iter()
        .enumerate()
        .any(|(k, &c)| c > 0 && TileKind(k as u8).is_terminal());
    // kokushi is its own form: it never counts honroutou
    if !matches!(an.shape, Shape::Kokushi { .. })
        && an.all_tiles(|k| k.is_yaochu())
        && honor
        && terminal
    {
        out.push(Yaku::Honroutou);
    }
    if suits == 1 {
        out.push(if honor { Yaku::Honitsu } else { Yaku::Chinitsu });
    }
}
