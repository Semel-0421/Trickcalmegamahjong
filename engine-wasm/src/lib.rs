use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn engine_version() -> String {
    engine::version().to_string()
}

/// Wait kinds (0..34) of a concealed hand given as tile ids (0..136), with `meld_count` open
/// melds. Empty when the hand is not tenpai. Used for the tenpai hint on the client.
#[wasm_bindgen]
pub fn hand_waits(tiles: &[u8], meld_count: usize) -> Vec<u8> {
    let mut counts = [0u8; 34];
    for &tile in tiles {
        if let Some(slot) = counts.get_mut((tile / 4) as usize) {
            *slot += 1;
        }
    }
    if tiles.len() + 3 * meld_count != 13 {
        return Vec::new();
    }
    engine::hand::waits(&counts, meld_count)
        .into_iter()
        .map(|kind| kind.0)
        .collect()
}

/// Shanten of the concealed tiles after a discard. Invalid hand sizes or tile ids return None.
#[wasm_bindgen]
pub fn hand_shanten(tiles: &[u8], meld_count: usize) -> Option<i8> {
    if meld_count > 4 || tiles.len() + 3 * meld_count != 13 {
        return None;
    }
    let mut seen = [false; engine::tile::DISGUISE_BASE as usize];
    let mut counts = [0; 34];
    for &tile in tiles {
        let used = seen.get_mut(tile as usize)?;
        if std::mem::replace(used, true) {
            return None;
        }
        counts[(tile / 4) as usize] += 1;
    }
    Some(engine::shanten::shanten(&counts, meld_count))
}

/// Best yaku reading if `win_kind` completes the hand (tile ids + open melds as JSON, the
/// protocol `Meld` shape). Returns JSON `{"yaku":[["Tanyao",1],...],"han":n}`, or `null` when
/// no reading has a yaku. Dora are not counted. Winds are tile kinds (27..30).
#[wasm_bindgen]
#[allow(clippy::too_many_arguments)]
pub fn win_preview(
    tiles: &[u8],
    melds_json: &str,
    win_kind: u8,
    seat_wind: u8,
    round_wind: u8,
    riichi: bool,
    tsumo: bool,
) -> String {
    use engine::fu::WinContext;
    use engine::hand::{Meld, decompose};
    use engine::rules::Rules;
    use engine::tile::TileKind;
    use engine::yaku::{detect, han};

    let melds: Vec<Meld> = serde_json::from_str(melds_json).unwrap_or_default();
    let mut counts = [0u8; 34];
    for &tile in tiles {
        if let Some(slot) = counts.get_mut((tile / 4) as usize) {
            *slot += 1;
        }
    }
    if let Some(slot) = counts.get_mut(win_kind as usize) {
        *slot += 1;
    } else {
        return "null".into();
    }
    let menzen = melds.iter().all(|m| matches!(m, Meld::Ankan { .. }));
    let mut ctx = WinContext::new(
        TileKind(seat_wind),
        TileKind(round_wind),
        TileKind(win_kind),
        tsumo,
        menzen,
    );
    ctx.riichi = riichi;
    let rules = Rules::default();
    let mut best: Option<(u32, Vec<(String, u32)>)> = None;
    for shape in decompose(&counts, melds.len()) {
        let found = detect(&shape, &melds, &ctx, &rules);
        let list: Vec<(String, u32)> = found
            .iter()
            .map(|&y| {
                let name = serde_json::to_string(&y).unwrap_or_default();
                (name.trim_matches('"').to_string(), han(y, menzen))
            })
            .collect();
        let total = list.iter().map(|(_, h)| h).sum();
        if !list.is_empty() && best.as_ref().is_none_or(|(b, _)| total > *b) {
            best = Some((total, list));
        }
    }
    match best {
        Some((total, list)) => serde_json::json!({ "yaku": list, "han": total }).to_string(),
        None => "null".into(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_matches_engine() {
        assert_eq!(crate::engine_version(), engine::version());
    }

    #[test]
    fn waits_for_a_simple_tenpai() {
        // 123m 456m 789m 123p 5p -> waits on 5p (kind 13).
        let ids: Vec<u8> = [0u8, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13]
            .iter()
            .map(|kind| kind * 4)
            .collect();
        assert_eq!(crate::hand_waits(&ids, 0), vec![13]);
        assert!(crate::hand_waits(&ids[..12], 0).is_empty());
    }

    #[test]
    fn shanten_matches_post_discard_shapes_and_rejects_invalid_hands() {
        let tenpai = [0, 4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 52];
        let scattered = [0, 12, 24, 40, 52, 64, 80, 92, 104, 108, 112, 116, 120];
        assert_eq!(crate::hand_shanten(&tenpai, 0), Some(0));
        assert_eq!(crate::hand_shanten(&scattered, 0), Some(6));
        assert_eq!(crate::hand_shanten(&tenpai[3..], 1), Some(0));
        assert_eq!(crate::hand_shanten(&tenpai[..12], 0), None);
        assert_eq!(crate::hand_shanten(&tenpai, usize::MAX), None);
        assert_eq!(crate::hand_shanten(&[0; 13], 0), None);
        assert_eq!(crate::hand_shanten(&[u8::MAX], 4), None);
    }

    #[test]
    fn preview_names_yaku_and_han() {
        // 234m 456m 678p 234s 55s, waiting on 5s... use tanyao hand: win on 5s (kind 22).
        let kinds = [1u8, 2, 3, 3, 4, 5, 14, 15, 16, 19, 20, 21, 22];
        let ids: Vec<u8> = kinds
            .iter()
            .enumerate()
            .map(|(i, k)| k * 4 + (i % 2) as u8)
            .collect();
        let out = crate::win_preview(&ids, "[]", 22, 27, 27, true, false);
        assert!(out.contains("Tanyao"), "{out}");
        assert!(out.contains("Riichi"), "{out}");
        assert_eq!(
            crate::win_preview(&ids, "[]", 0, 27, 27, false, false),
            "null"
        );
    }
}
