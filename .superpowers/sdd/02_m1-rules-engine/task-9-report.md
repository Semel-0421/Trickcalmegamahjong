# Task 9 report
Calls and kans. Files: engine/src/round.rs, engine/src/round/tests.rs, wall.rs (cfg(test) `set_rinshan`).
Tests (15 new; all failed before the implementation): pon_beats_chi, chi_only_from_kamicha, kuikae_same_kind_refused, kuikae_suji_refused, call_without_legal_discard_not_offered, kan_reveals_dora_immediately, rinshan_win_flag, fifth_kan_refused, four_kans_by_two_players_continue, chankan_on_kakan, kokushi_cannot_rob_ankan, riichi_ankan_wait_change_refused + extras pao_recorded_on_third_dragon_call, ippatsu_lost_after_pon (end-to-end ippatsu with a real call).
Interfaces: no deviations. Calls are answered with `Action::{Chi, Pon, Daiminkan}` (Chi/Pon arrays are normalised by id; red and plain copies of a kind are both offered). Pon/daiminkan beat chi; ron beats all; atamahane applies to chankan too.
Decisions (please confirm, 09 does not spell these out; I followed the M-League baseline):
1. No kan (ankan, kakan, daiminkan) when the live wall is empty, and no chi/pon/daiminkan on the last discard (only ron: houtei). Ankan/kakan on the haitei draw is therefore refused.
2. A kakan is announced with `Called{Kakan}`; the kan dora and rinshan draw happen only after nobody robs it (a robbed kakan reveals no dora). Ankan cannot be robbed by anyone (09 section 3), so kokushi is a special case of that.
3. Riichi ankan: the kind must be the drawn tile and the wait set before (13 tiles) must equal the wait set after.
4. Kuikae suji: called tile at one end of the sequence forbids the far-side tile three away (if on the board); a middle call forbids only the called kind.
5. Pao liabilities are tracked by the round (`Event::Win.pao: Vec<(PaoYaku, Seat)>`): the pon/daiminkan that makes the 3rd dragon group or 4th wind group, and a daiminkan that is the 4th kan of a seat. Settlement (Task 10) checks that the matching yakuman is in the WinResult.
6. Riichi seats are never offered chi/pon/daiminkan.
Open questions: item 1 (houtei calls) is the only rule I assumed rather than read.
