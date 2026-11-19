# M7 Task 4 report: action and judgement abilities

Apostles implemented: 디아나(왕년), 우로스, 리뉴아, 아야, 티그, 모모, 베니(베니), 그윈, 림(혼돈), 스피키(메이드), 에스피, 셀리네, 프리클, 롤렛 (legality part).

## Gwyn fix
`try_intercept` iterated seats in ascending seat order, so a chi-only Gwyn could beat a pon-capable Gwyn. Rule B16 says interception follows the original call's hand requirements, and a normal pon outranks chi, so candidates are now ordered pon-capable first, ties by seat order. The test was right, the code was wrong. Ron still resolves before any interception.

## Tests (engine/src/round/bundle4_tests.rs)
Per apostle met and not-met, plus legality: an action made illegal is absent from `legal_actions` and rejected by `apply` (prickle goes through `Game::apply`; the rest through `Round::apply`, which `Game::apply` forwards to).
Added in this pass: diana call lock, rinyua blocked call, uros ron, aya other discards, espie ron, beni honey pon, gwyn without SP, roulette hidden riichi (not-met + calls and discards forbidden).

## Rule notes
- Beni(Beni) limit 2 to 3 in data/abilities.csv (user confirmed); 04 regenerated.
- Open: tie order between two Gwyn seats that both can pon (or both only chi) is ascending seat index, not distance from the discarder. Not specified by B16.

Verification: cargo test -p engine 412 passed; tools/check.py result below the commit.
tools/check.py: OK (all 11 steps).
