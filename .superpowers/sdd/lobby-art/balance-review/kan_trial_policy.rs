use engine::{
    action::Action,
    hand::waits,
    shanten::shanten,
    tile::{TileId, TileKind},
    view::PlayerView,
};

pub fn choose(view: &PlayerView, base: Action, latest: Option<TileId>) -> Action {
    use Action::*;
    if !matches!(base, Discard(_) | Ankan(_) | Pon(_) | Pass) {
        return base;
    }
    let fallback = if matches!(base, Ankan(_)) {
        let mut without_kan = view.clone();
        without_kan.legal_actions.retain(|a| !matches!(a, Ankan(_)));
        Some(without_kan)
    } else {
        None
    };
    let ordinary = fallback.as_ref().map_or(base, |v| {
        bot::choose(v, &bot::profile::BotProfile::standard())
    });
    if !view
        .legal_actions
        .iter()
        .any(|a| matches!(a, Ankan(_) | Kakan(_) | Daiminkan))
    {
        return ordinary;
    }
    let me = view.seat.0 as usize;
    let threatened = view.riichi.iter().enumerate().any(|(s, &r)| s != me && r);
    let melds = view.melds[me].len();
    let mut hand = [0; 34];
    for tile in view.my_hand.iter().chain(&view.my_draw) {
        hand[tile.kind().0 as usize] += 1;
    }
    let mut baseline = hand;
    if let Discard(tile) = ordinary {
        baseline[tile.kind().0 as usize] -= 1;
    }
    let before = shanten(&baseline, melds);
    for &action in &view.legal_actions {
        let (kind, used, after_melds) = match action {
            Ankan(k) => (k, 4, melds + 1),
            Kakan(t) if !threatened && matches!(ordinary, Discard(_)) => (t.kind(), 1, melds),
            Daiminkan if !threatened => {
                let Some(tile) = latest.filter(|t| t.0 < 136) else {
                    continue;
                };
                let kind = tile.kind();
                if !matches!(ordinary, Pon(tiles) if tiles[0].kind() == kind) {
                    continue;
                }
                (kind, 3, melds + 1)
            }
            _ => continue,
        };
        let i = kind.0 as usize;
        if hand[i] < used {
            continue;
        }
        let mut after = hand;
        after[i] -= used;
        let distance = shanten(&after, after_melds);
        let dora = view
            .dora_indicators
            .iter()
            .any(|t| t.kind().dora_from_indicator() == kind);
        let limit = match action {
            Ankan(_) if !threatened => 1,
            Kakan(_) if dora => 1,
            _ => 0,
        };
        if distance > before || distance > limit {
            continue;
        }
        if view.riichi[me]
            && (distance != 0 || waits(&after, after_melds) != waits(&baseline, melds))
        {
            continue;
        }
        if distance == 0 {
            let live = |counts, meld_count| {
                waits(counts, meld_count)
                    .into_iter()
                    .map(|k: TileKind| {
                        let own = hand[k.0 as usize] as usize;
                        let public = view
                            .melds
                            .iter()
                            .flatten()
                            .flat_map(|m| m.tiles())
                            .filter(|t| t.kind() == k)
                            .count()
                            + view
                                .rivers
                                .iter()
                                .flatten()
                                .filter(|r| {
                                    r.called_by.is_none()
                                        && r.face_down != Some(true)
                                        && r.tile.kind() == k
                                })
                                .count()
                            + view
                                .dora_indicators
                                .iter()
                                .filter(|t| t.kind() == k)
                                .count();
                        4usize.saturating_sub(own + public)
                    })
                    .sum::<usize>()
            };
            let after_wait = live(&after, after_melds);
            if after_wait == 0 || (before == 0 && after_wait < live(&baseline, melds)) {
                continue;
            }
        }
        return action;
    }
    ordinary
}
