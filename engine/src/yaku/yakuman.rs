//! Yakuman (09 section 6.2).

use super::{Analysis, Yaku};
use crate::fu::WaitKind;
use crate::hand::Shape;

pub(super) fn detect(an: &Analysis, out: &mut Vec<Yaku>) {
    let ctx = an.ctx;
    if let Shape::Kokushi { pair } = an.shape {
        out.push(if *pair == ctx.win_tile {
            Yaku::Kokushi13
        } else {
            Yaku::Kokushi
        });
    }
    if an.is_standard() {
        if (an.menzen || an.ctx.concealed_pons != 0)
            && an.groups.len() == 4
            && an.groups.iter().all(|g| an.concealed_triplet(g))
        {
            out.push(if an.wait == WaitKind::Tanki {
                Yaku::SuuankouTanki
            } else {
                Yaku::Suuankou
            });
        }
        let has = |k: u8| an.koutsu().any(|g| g.kind.0 == k);
        if has(31) && has(32) && has(33) {
            out.push(Yaku::Daisangen);
        }
        let winds = (27..=30).filter(|&k| has(k)).count();
        let pair_wind = an.pair().is_some_and(|p| (27..=30).contains(&p.0));
        if winds == 4 {
            out.push(Yaku::Daisuushii);
        } else if winds == 3 && pair_wind {
            out.push(Yaku::Shousuushii);
        }
        if an.groups.iter().filter(|g| g.kan).count() == 4 {
            out.push(Yaku::Suukantsu);
        }
    }
    if an.all_tiles(|k| k.is_honor()) {
        out.push(Yaku::Tsuuiisou);
    }
    if an.all_tiles(|k| k.is_terminal()) {
        out.push(Yaku::Chinroutou);
    }
    if an.all_tiles(|k| matches!(k.0, 19..=21 | 23 | 25 | 32)) {
        out.push(if an.counts[32] == 0 {
            Yaku::JunseiRyuuiisou
        } else {
            Yaku::Ryuuiisou
        });
    }
    chuuren(an, out);
    if ctx.tenhou {
        out.push(Yaku::Tenhou);
    }
    if ctx.chiihou {
        out.push(Yaku::Chiihou);
    }
}

fn chuuren(an: &Analysis, out: &mut Vec<Yaku>) {
    let (suits, honor) = an.suits_and_honors();
    let total: u32 = an.counts.iter().map(|&c| c as u32).sum();
    if !an.menzen || suits != 1 || honor || total != 14 {
        return;
    }
    let Some(start) = (0..3)
        .map(|s| s * 9)
        .find(|&s| an.counts[s..s + 9].iter().any(|&c| c > 0))
    else {
        return;
    };
    let mut c = [0u8; 9];
    c.copy_from_slice(&an.counts[start..start + 9]);
    if !(c[0] >= 3 && c[8] >= 3 && c[1..8].iter().all(|&n| n >= 1)) {
        return;
    }
    let w = an.ctx.win_tile.0 as usize;
    let junsei = (start..start + 9).contains(&w) && {
        c[w - start] -= 1;
        c == [3, 1, 1, 1, 1, 1, 1, 1, 3]
    };
    out.push(if junsei {
        Yaku::JunseiChuuren
    } else {
        Yaku::Chuuren
    });
}
