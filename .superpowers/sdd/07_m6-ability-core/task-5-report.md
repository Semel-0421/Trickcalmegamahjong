# Task 5 report: representative abilities B

## Result

- Apostles: 라이카, 레테, 요미, 이드, 에피카. Each returns typed effects; the round applies them.
- `python tools/check.py`: OK
- No push. `client/src/scene/` was not edited. Face-down discards keep `RiverTile.tile` as `TileId` so the 3D table still typechecks. Other seats see `face_down: true` and tile id 255 (`FACE_DOWN_TILE`, not a real tile). The real id is not in their view or filtered events until the discard is ronned or called.

## What each ability does

- **라이카** (`원격 충전!!`, active, limit 1). Offered on her turn when every suited tile in the closed hand is the same suit (honors may sit with it). `UseAbility { target }` seals that opponent for 3 of their own draws. A mixed hand is not offered. SP below 100 is not offered.
- **레테** (`기습 플래시 팡`, active, limit 2). Choices are the indices of her uncalled river tiles. Erasing one removes that tile from the river, so discard-furiten for that kind clears when no other copy remains. Erasing a different tile leaves the furiten tile in place. An empty river is not offered. SP below 100 is not offered. After one use, `uses_left` is 1.
- **요미** (`보름달(가칭)`, on riichi, limit 2). The riichi spends SP and stores hide-discards plus a 3-tile wall choice. The declaring discard stays face up (riichi is not accepted yet). Later tsumogiri discards are face down to the other seats. Her next normal draw is a pick: `UseAbility { choice }` takes that index, and the other peeked tiles stay in order. The choice does not spend SP again. SP not full: the riichi still happens, the draw is ordinary, and the discard stays visible.
- **이드** (`너와 나의 우주`, before her draw, limit 1). When the live wall has 1..=8 tiles and she is the haitei drawer already (`remaining % 4 == 1`) or becomes it by sending the back tile to the dead wall (`remaining % 4 == 2`), haitei and houtei on her win count as 4. The example moves the back tile: wall `9s 6z`, she draws `9s` as haitei. Closed haku tanki, 40 fu. Han is haku 1 + haitei 4 + menzen tsumo 1 + honba 1 = 7. Base 20,480. Dealer tsumo, each child pays 41,000 (40,960 rounded up). A prior draw is recorded so the hand is not also tenhou. Nine tiles left, or SP 0, does not move the wall and does not replace the yaku. SP 0 still gains 10 from the draw.
- **에피카** (`교주에게 바칩니다`, on her call, limit 1). Her own call, when it is the third open call of the round, stores three boosted draws. On each of those draws the ability stream (`round_rng(seed, "ability", round_index)`, one `0..3` roll) swaps the next live tile with the nearest tile strictly ahead whose kind is one of her waits, when the roll is 0 and such a tile exists. The swap is `Event::WallSwapped` in the server log and is dropped by `Game::events_for`. The same seed repeats the same swap. With the boost absent the front tile is drawn unchanged. A call that is not the third, or SP not full, stores nothing.

## Protocol

- `RiverTile.face_down` and `Event::Discarded.face_down` are optional (`Some(true)` only while face down) so existing literals and the ability-off fixtures still match.
- `PlayerView.wall_choice` is optional and set only for the seat who is picking.
- `Event::WallSwapped` is new and is removed for every seat in `events_for`.

## Conservative edges

- 라이카 looks at the closed hand only. Honors-only is not one suit. Open melds of another suit are ignored.
- 레테 does not clear temporary furiten or riichi furiten. Those are not "this tile's record". A called tile is not offered.
- 요미's pick is the next normal draw, not a rinshan draw. A call of a face-down tile reveals it, because the meld shows the tile. The sentinel id 255 is what other seats receive; it is not `Option<TileId>`, so a client that ignores `face_down` would show a non-tile rather than the real discard.
- 이드 does not fire when removing one tile would give haitei to someone else (`remaining % 4` is 0 or 3). Houtei at 4 han applies on her win, not on an opponent who rons her discard. The draw she prepared still grants +10 SP after the gauge is spent.
- 에피카 rolls once per boosted draw even when she has no wait, and does not swap when the only winning tile is already at the front. The boost is a stored effect, so a later seal does not cancel draws that were already granted.
