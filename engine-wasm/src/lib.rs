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
}
