# Task 4 report
Aotenjou points. File: engine/src/points.rs (+ `pub mod points`).
Tests (6): child_ron_30fu_table (1,8,10,12,13,14,15,16 han exact values), dealer_ron_1han_30fu, tsumo_payments (child tsumo 500/300, dealer tsumo 500 each), honba_han_caps_at_three, round_up_100_works, huge_han_saturates_without_panic.
Signatures as in the plan. Notes:
- base_points: i128 math, saturates at i64::MAX (20 fu from han 57; any han+2 > 90 short-circuits). No panics.
- round_up_100 and the x2/x4/x6 multiplications saturate near i64::MAX (result then not a multiple of 100); irrelevant in play.
- Payment::Tsumo for a dealer winner: dealer_pays is set equal to child_pays (all three payers pay that amount). Plan only said "500 each".
- Ron with from == None (caller bug) is attributed to Seat(0) instead of panicking.
- Payment derives Clone, Copy, Debug, PartialEq, Eq only (no serde; plan did not ask).
