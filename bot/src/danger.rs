//! How likely a discard is to deal into an opponent.

use engine::tile::TileKind;
use engine::view::PlayerView;

/// Threat of one opponent: 1.0 in riichi, 0.6 with three or more open melds, else 0.
pub fn threat(view: &PlayerView, opp: usize) -> f32 {
    if view.riichi[opp] {
        1.0
    } else if view.melds[opp].iter().filter(|m| m.is_open()).count() >= 3 {
        0.6
    } else {
        0.0
    }
}

/// Highest threat among the opponents.
pub fn max_threat(view: &PlayerView) -> f32 {
    (0..4)
        .filter(|&o| o != view.seat.0 as usize)
        .map(|o| threat(view, o))
        .fold(0.0, f32::max)
}

/// Copies of `kind` visible to the seat: all rivers, all melds, dora indicators, own hand.
fn seen(view: &PlayerView, kind: TileKind) -> usize {
    let tiles = view
        .rivers
        .iter()
        .flat_map(|r| r.iter().filter(|r| r.called_by.is_none()).map(|r| r.tile))
        .chain(
            view.melds
                .iter()
                .flatten()
                .flat_map(|m| m.tiles().iter().copied()),
        )
        .chain(view.dora_indicators.iter().copied())
        .chain(view.my_hand.iter().copied())
        .chain(view.my_draw);
    tiles.filter(|t| t.kind() == kind).count()
}

/// Danger of an unknown tile of this kind when the opponent's discards give no information.
fn base(view: &PlayerView, tile: TileKind) -> f32 {
    match tile.number() {
        None => match seen(view, tile) {
            3.. => 0.1,
            2 => 0.3,
            _ => 0.5,
        },
        Some(1 | 9) => 0.5,
        Some(2 | 3 | 7 | 8) => 0.7,
        Some(_) => 1.0,
    }
}

fn discarded(view: &PlayerView, opp: usize, kind: TileKind) -> bool {
    view.rivers[opp]
        .iter()
        .any(|r| r.face_down != Some(true) && r.tile.kind() == kind)
}

/// Suji against a riichi opponent: 1-3 need the tile three above discarded, 7-9 three below,
/// 4-6 both.
fn is_suji(view: &PlayerView, opp: usize, tile: TileKind) -> bool {
    let Some(n) = tile.number() else {
        return false;
    };
    let has = |m: u8| discarded(view, opp, TileKind(tile.0 + m - n));
    match n {
        1..=3 => has(n + 3),
        7..=9 => has(n - 3),
        _ => has(n - 3) && has(n + 3),
    }
}

/// Danger of discarding `tile` in 0.0..=1.0 against the most threatening opponent.
pub fn danger(view: &PlayerView, tile: TileKind) -> f32 {
    let mut worst = 0.0f32;
    for opp in (0..4).filter(|&o| o != view.seat.0 as usize) {
        let t = threat(view, opp);
        if t == 0.0 {
            continue;
        }
        let mut d = base(view, tile);
        if view.riichi[opp] {
            if discarded(view, opp, tile) {
                continue;
            }
            if is_suji(view, opp, tile) {
                d *= 0.4;
            }
        }
        worst = worst.max(t * d);
    }
    worst
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::*;
    use engine::hand::Meld;
    use engine::tile::{Seat, TileId};

    #[test]
    fn danger_ordering() {
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.riichi[1] = true;
        v.rivers[1] = pool.take("5m9p").into_iter().map(river_tile).collect();
        let genbutsu = danger(&v, k("5m"));
        let suji = danger(&v, k("2m"));
        let middle = danger(&v, k("4m"));
        assert_eq!(genbutsu, 0.0);
        assert!(
            genbutsu < suji && suji < middle,
            "{genbutsu} {suji} {middle}"
        );
        assert!(middle <= 1.0);
    }

    #[test]
    fn no_threat_no_danger() {
        let v = empty_view(0);
        assert_eq!(danger(&v, k("5m")), 0.0);
    }

    #[test]
    fn honor_danger_falls_with_visible_copies() {
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.riichi[2] = true;
        let fresh = danger(&v, k("3z"));
        v.rivers[1] = pool.take("33z").into_iter().map(river_tile).collect();
        let two = danger(&v, k("3z"));
        v.rivers[3] = pool.take("3z").into_iter().map(river_tile).collect();
        let three = danger(&v, k("3z"));
        assert!(three < two && two < fresh, "{fresh} {two} {three}");
    }

    #[test]
    fn many_open_melds_are_a_smaller_threat() {
        let mut pool = Pool::default();
        let mut v = empty_view(0);
        v.melds[2] = (1..=3u8)
            .map(|n| {
                let t = pool.take(&format!("{n}{n}{n}p"));
                Meld::Pon {
                    tiles: [t[0], t[1], t[2]],
                    called: TileId(0),
                    from: Seat(1),
                }
            })
            .collect();
        let open = danger(&v, k("5m"));
        v.riichi[2] = true;
        let riichi = danger(&v, k("5m"));
        assert!(0.0 < open && open < riichi, "{open} {riichi}");
    }
}
