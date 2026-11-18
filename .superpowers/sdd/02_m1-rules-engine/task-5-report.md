# Task 5 report
Fu calculation. File: engine/src/fu.rs (+ `pub mod fu`).
Tests (10): pinfu_tsumo_is_20, pinfu_ron_is_30, chiitoi_is_25, kokushi_is_25 (ron+tsumo), closed_ron_haku_koutsu_kanchan_is_40, open_tanyao_all_shuntsu_ron_is_30, ankan_and_double_wind_pair_is_60, rinshan_tsumo_gets_two_fu, shanpon_ron_koutsu_is_open, wait_kinds_classify.
Interfaces:
- WinContext has all fields from the plan plus the situational flags (rinshan, riichi, double_riichi, ippatsu, haitei, houtei, chankan, tenhou, chiihou, renhou); `WinContext::new(seat_wind, round_wind, win_tile, tsumo, menzen)` sets flags false. `menzen` = no open meld (ankan allowed), set by the caller.
- Added `wait_kinds(shape, win_tile) -> Vec<WaitKind>` (all readings of the win tile in a shape; Chiitoi/Kokushi -> [Tanki]) and crate-private `Group`/`groups(shape, melds, ctx, wait)` (shape sets + melds; a koutsu is open on a shanpon ron). Task 6/7 reuse them.
- fu(): open hand whose raw fu is 20 becomes 30 (except pinfu tsumo = 20). A kan of a meld counts as kan fu (open 8 / closed 16, doubled for yaochu).
