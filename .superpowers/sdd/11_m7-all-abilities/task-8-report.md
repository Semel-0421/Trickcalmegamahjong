# M7 Task 8 report: random-all mode and 2,000-game run

## Changes
- `sim --apostles random-all` (`ApostleMode::RandomAll`): each seat a uniformly random row of `data/abilities.csv` (splitmix64 of seed and seat, deterministic). Personality comes from the CSV; the two 공명 apostles (우로스, 비비(신성)) get a random concrete personality of the five.
- `SimReport.apostle_stats` (per apostle: games, hands, uses, wins, han_added, placement points, rank sum), merged in seed order (thread-count independent; test `random_all_is_deterministic_and_covers_many_apostles`).
- Test `registry::every_row_tests::every_csv_row_has_an_implementation` (137 rows, all implemented). It did not exist before.

## Run
- Command: `cargo build --release -p sim` then `sim.exe --games 2000 --seed 1 --length hanchan --apostles random-all --json D:/cargo-target/m7-run.json`
- Seeds 1..=2000, 4 seats x 2000 = 8,000 seat-games, all 137 apostles appeared (42 to 89 games each).
- Duration: 26.2 s (multi-threaded, release).
- Result: completed 2000/2000. Panics 0, point-conservation errors 0, stuck games 0. No engine/bot fix was needed.
- 22,482 hands; win 93.2% (tsumo 25.4%, ron 67.8%), draw 6.8%; 25 yakuman, max 21 han (seed 1832). Wall uniformity p = 0.724.

## Column definitions (per-apostle table)
- 게임: seat-games with this apostle. 발동: `AbilityUsed` events by the seat (copy uses count for the copier). Reactive abilities do not emit `AbilityUsed`, so 발동 = 0 does not mean the ability never works (24 apostles show 0).
- 평균 추가 판: for each win by this apostle, `result.han - (yaku + dora + red + ura + honba)`, i.e. ability bonuses minus payment-side reductions, averaged per win. Dora-type abilities (extra dora) are already inside `dora`, so they are not counted here.
- 화료율: wins / hands of the games it played. 평균 순위점수: `(score-25,000,000)/500,000 + uma`. Scoring is uncapped (aotenjou), so a single huge hand swings these means by several points; with about 58 games per apostle the placement column is noisy. Use it as a screen for M8, not as a verdict.

## Balance outliers (placement points)
- Top 5: 바나 +36.84, 시스트 +20.19, 카렌 +10.84, 포셔 +10.30, 쥬비 +9.66.
- Bottom 5: 피라 -18.32, 델리아 -12.82, 리온 -10.82, 다야(퓨어샤인) -9.61, 우로스 -8.91.
- Most average han added: 제이드 +1.49, 로네(시장) +0.83, 피라 +0.68, 벨리타 +0.67, 다야 +0.50. (피라 is both high in han and last in placement: her cost side is likely the cause.)

## Per-apostle table (sorted by average placement points)
| 사도 | 게임 | 발동 | 발동/게임 | 평균 추가 판 (승리당) | 화료율 (국당) | 평균 순위점수 | 평균 순위 |
|---|---|---|---|---|---|---|---|
| 바나 | 53 | 3 | 0.06 | +0.00 | 22.3% | +36.84 | 2.36 |
| 시스트 | 62 | 79 | 1.27 | -0.01 | 24.0% | +20.19 | 1.77 |
| 카렌 | 42 | 8 | 0.19 | +0.00 | 26.9% | +10.84 | 2.10 |
| 포셔 | 55 | 104 | 1.89 | -0.03 | 27.1% | +10.30 | 2.11 |
| 쥬비 | 58 | 0 | 0.00 | -0.03 | 24.2% | +9.66 | 2.21 |
| 앨리스 | 55 | 110 | 2.00 | +0.04 | 24.5% | +7.45 | 2.16 |
| 에슈르(마도) | 63 | 7 | 0.11 | -0.02 | 25.1% | +6.35 | 2.24 |
| 모모 | 65 | 104 | 1.60 | -0.01 | 23.7% | +6.32 | 2.38 |
| 두두 | 66 | 63 | 0.95 | -0.02 | 25.6% | +6.10 | 2.23 |
| 란 | 54 | 107 | 1.98 | -0.01 | 25.2% | +5.67 | 2.28 |
| 셰럼 | 57 | 13 | 0.23 | +0.13 | 23.7% | +5.65 | 2.25 |
| 셰이디 | 52 | 51 | 0.98 | +0.00 | 25.3% | +5.43 | 2.27 |
| 미로 | 62 | 0 | 0.00 | -0.02 | 23.7% | +5.42 | 2.55 |
| 셀리네 | 62 | 3 | 0.05 | -0.01 | 23.8% | +5.40 | 2.26 |
| 코미(수영복) | 56 | 88 | 1.57 | -0.01 | 24.0% | +5.37 | 2.27 |
| 클로에 | 59 | 59 | 1.00 | -0.05 | 23.6% | +5.28 | 2.53 |
| 아야 | 68 | 129 | 1.90 | -0.03 | 26.4% | +5.07 | 2.24 |
| 파트라 | 56 | 9 | 0.16 | +0.10 | 24.6% | +4.96 | 2.29 |
| 페스타 | 61 | 119 | 1.95 | +0.19 | 23.5% | +4.67 | 2.34 |
| 아라그니아 | 57 | 29 | 0.51 | -0.01 | 22.2% | +4.57 | 2.37 |
| 알레트 | 51 | 43 | 0.84 | -0.04 | 23.3% | +4.14 | 2.35 |
| 루포 | 57 | 12 | 0.21 | +0.17 | 23.7% | +3.97 | 2.33 |
| 스패럿 | 54 | 111 | 2.06 | +0.06 | 25.1% | +3.91 | 2.41 |
| 스노키 | 66 | 1 | 0.02 | +0.02 | 20.6% | +3.80 | 2.61 |
| 스피키(메이드) | 57 | 5 | 0.09 | -0.02 | 23.1% | +3.74 | 2.39 |
| 오팔 | 50 | 100 | 2.00 | +0.00 | 23.8% | +3.70 | 2.34 |
| 이드 | 48 | 25 | 0.52 | -0.02 | 25.0% | +3.67 | 2.35 |
| 슈팡 | 58 | 40 | 0.69 | -0.06 | 22.1% | +3.62 | 2.36 |
| 리스티 | 58 | 116 | 2.00 | -0.01 | 24.0% | +3.56 | 2.34 |
| 마에스트로 2호 | 71 | 13 | 0.18 | +0.11 | 25.7% | +3.51 | 2.34 |
| 마리 | 52 | 15 | 0.29 | +0.02 | 22.4% | +3.23 | 2.35 |
| 메죵 | 44 | 13 | 0.30 | +0.26 | 20.2% | +3.00 | 2.34 |
| 우이(기억) | 55 | 418 | 7.60 | -0.05 | 25.2% | +2.75 | 2.40 |
| 로네 | 54 | 40 | 0.74 | -0.02 | 22.5% | +2.64 | 2.35 |
| 그윈 | 62 | 0 | 0.00 | -0.01 | 25.3% | +2.48 | 2.40 |
| 다야 | 57 | 48 | 0.84 | +0.50 | 23.4% | +2.45 | 2.39 |
| 프리클 | 57 | 53 | 0.93 | -0.01 | 23.0% | +2.32 | 2.40 |
| 벨라 | 55 | 55 | 1.00 | -0.05 | 25.7% | +2.28 | 2.40 |
| 밍스 | 53 | 0 | 0.00 | -0.01 | 25.2% | +2.25 | 2.40 |
| 가비아 | 64 | 1 | 0.02 | -0.01 | 25.6% | +2.22 | 2.41 |
| 이프리트 | 52 | 0 | 0.00 | -0.01 | 25.4% | +2.13 | 2.33 |
| 키디언 | 50 | 112 | 2.24 | +0.17 | 22.2% | +2.11 | 2.36 |
| 타이다 | 55 | 17 | 0.31 | +0.20 | 25.2% | +1.87 | 2.42 |
| 리코타 | 65 | 25 | 0.38 | +0.30 | 22.4% | +1.82 | 2.42 |
| 니콜 | 60 | 1 | 0.02 | +0.01 | 23.6% | +1.73 | 2.42 |
| 레비 | 69 | 0 | 0.00 | -0.03 | 22.9% | +1.71 | 2.39 |
| 레테 | 58 | 12 | 0.21 | -0.03 | 23.5% | +1.64 | 2.43 |
| 바리에 | 65 | 60 | 0.92 | +0.31 | 25.4% | +1.57 | 2.45 |
| 쵸피 | 65 | 2 | 0.03 | +0.02 | 23.0% | +1.48 | 2.45 |
| 마카샤 | 55 | 124 | 2.25 | +0.41 | 20.7% | +1.25 | 2.47 |
| 에슈르 | 61 | 4 | 0.07 | +0.02 | 24.0% | +1.23 | 2.38 |
| 아사나 | 54 | 0 | 0.00 | +0.00 | 24.3% | +0.96 | 2.46 |
| 칸나 | 49 | 49 | 1.00 | +0.00 | 24.4% | +0.86 | 2.45 |
| 아이시아 | 61 | 35 | 0.57 | +0.20 | 24.3% | +0.77 | 2.48 |
| 뮤트 | 52 | 0 | 0.00 | -0.02 | 21.9% | +0.72 | 2.46 |
| 멜루나 | 55 | 0 | 0.00 | +0.00 | 20.9% | +0.61 | 2.49 |
| 루드 | 51 | 6 | 0.12 | +0.08 | 22.4% | +0.59 | 2.45 |
| 디아나 | 70 | 6 | 0.09 | +0.03 | 22.6% | +0.52 | 2.49 |
| 바롱 | 70 | 138 | 1.97 | -0.02 | 21.7% | +0.38 | 2.46 |
| 코페 | 75 | 0 | 0.00 | -0.02 | 20.7% | +0.36 | 2.48 |
| 아르코 | 54 | 0 | 0.00 | +0.00 | 24.2% | +0.34 | 2.50 |
| 샤샤 | 64 | 35 | 0.55 | -0.02 | 23.3% | +0.32 | 2.48 |
| 레이지 | 54 | 30 | 0.56 | +0.44 | 22.1% | +0.21 | 2.50 |
| 폴랑 | 60 | 1 | 0.02 | +0.00 | 25.0% | +0.20 | 2.50 |
| 로네(시장) | 54 | 90 | 1.67 | +0.83 | 24.0% | +0.16 | 2.50 |
| 하이디 | 50 | 1 | 0.02 | +0.02 | 22.6% | +0.12 | 2.50 |
| 리뉴아 | 65 | 64 | 0.98 | -0.02 | 25.0% | +0.08 | 2.49 |
| 라이카 | 69 | 1 | 0.01 | +0.00 | 22.8% | +0.05 | 2.49 |
| 베루 | 69 | 36 | 0.52 | +0.36 | 26.5% | -0.04 | 2.17 |
| 버터 | 67 | 0 | 0.00 | -0.02 | 26.7% | -0.06 | 2.52 |
| 에스피 | 59 | 118 | 2.00 | -0.01 | 21.7% | -0.13 | 2.53 |
| 네티 | 55 | 34 | 0.62 | +0.31 | 23.2% | -0.14 | 2.53 |
| 림(혼돈) | 56 | 6 | 0.11 | -0.01 | 22.3% | -0.16 | 2.52 |
| 사리 | 55 | 0 | 0.00 | -0.03 | 23.2% | -0.28 | 2.49 |
| 베니 | 62 | 3 | 0.05 | -0.02 | 23.2% | -0.32 | 2.50 |
| 림 | 59 | 27 | 0.46 | +0.22 | 21.9% | -0.34 | 2.49 |
| 아멜리아 | 61 | 0 | 0.00 | -0.01 | 23.1% | -0.34 | 2.51 |
| 셰이디(역전) | 48 | 70 | 1.46 | -0.05 | 24.0% | -0.56 | 2.52 |
| 아일라 | 54 | 54 | 1.00 | -0.02 | 25.0% | -0.63 | 2.56 |
| 헤일리(멀쩡) | 59 | 46 | 0.78 | +0.32 | 26.7% | -0.99 | 2.53 |
| 베니(베니) | 76 | 148 | 1.95 | -0.02 | 22.9% | -1.20 | 2.55 |
| 벨벳 | 78 | 5 | 0.06 | +0.04 | 23.1% | -1.30 | 2.59 |
| 블랑셰 | 71 | 0 | 0.00 | -0.04 | 25.3% | -1.42 | 2.56 |
| 이드(재활) | 52 | 42 | 0.81 | -0.01 | 22.8% | -1.51 | 2.56 |
| 마요(멋짐) | 55 | 4 | 0.07 | +0.02 | 20.8% | -1.65 | 2.56 |
| 마요 | 65 | 30 | 0.46 | -0.01 | 22.3% | -1.71 | 2.54 |
| 키샤 | 54 | 53 | 0.98 | -0.01 | 23.5% | -1.73 | 2.59 |
| 스피키 | 58 | 91 | 1.57 | +0.00 | 22.4% | -1.78 | 2.67 |
| 요미 | 53 | 97 | 1.83 | +0.00 | 22.8% | -1.81 | 2.55 |
| 엘레나 | 60 | 3 | 0.05 | -0.02 | 22.1% | -1.82 | 2.58 |
| 비비 | 64 | 64 | 1.00 | -0.02 | 24.9% | -1.86 | 2.58 |
| 비비(신성) | 45 | 44 | 0.98 | -0.02 | 23.4% | -1.99 | 2.58 |
| 에르핀 | 73 | 83 | 1.14 | +0.11 | 26.7% | -2.00 | 2.59 |
| 실피르 | 47 | 46 | 0.98 | +0.43 | 25.6% | -2.07 | 2.60 |
| 나이아 | 64 | 0 | 0.00 | -0.01 | 21.1% | -2.14 | 2.50 |
| 네르(빡침) | 73 | 90 | 1.23 | +0.03 | 22.0% | -2.24 | 2.55 |
| 시온 더 다크불릿 | 62 | 688 | 11.10 | -0.01 | 21.3% | -2.34 | 2.65 |
| 유미미 | 55 | 6 | 0.11 | +0.07 | 21.4% | -2.35 | 2.58 |
| 실비아 | 50 | 100 | 2.00 | +0.00 | 20.9% | -2.40 | 2.60 |
| 아멜리아(R41) | 52 | 0 | 0.00 | +0.00 | 22.4% | -2.45 | 2.58 |
| 티그(영웅) | 59 | 7 | 0.12 | +0.01 | 23.2% | -2.53 | 2.59 |
| 제이드 | 54 | 103 | 1.91 | +1.49 | 22.8% | -2.55 | 2.76 |
| 오르 | 54 | 16 | 0.30 | -0.01 | 21.7% | -2.58 | 2.59 |
| 디아나(왕년) | 54 | 48 | 0.89 | +0.10 | 22.5% | -2.60 | 2.61 |
| 우이 | 57 | 66 | 1.16 | -0.03 | 21.1% | -2.63 | 2.60 |
| 벨리타 | 56 | 49 | 0.88 | +0.67 | 24.2% | -2.64 | 2.61 |
| 시저 | 54 | 0 | 0.00 | -0.02 | 21.3% | -2.68 | 2.61 |
| 힐데 | 57 | 24 | 0.42 | +0.00 | 24.3% | -2.77 | 2.56 |
| 레비(졸업) | 54 | 29 | 0.54 | +0.41 | 23.6% | -3.18 | 2.63 |
| 큐이 | 52 | 16 | 0.31 | +0.24 | 23.5% | -3.52 | 2.63 |
| 아네트 | 76 | 0 | 0.00 | -0.04 | 24.0% | -3.82 | 2.66 |
| 캐시 | 52 | 8 | 0.15 | +0.09 | 22.6% | -3.85 | 2.65 |
| 스키아 | 55 | 110 | 2.00 | -0.01 | 23.1% | -3.98 | 2.67 |
| 슈로 | 60 | 51 | 0.85 | -0.01 | 25.9% | -3.99 | 2.68 |
| 에르핀(왕도) | 53 | 53 | 1.00 | +0.00 | 23.3% | -4.00 | 2.60 |
| 피코라 | 59 | 6 | 0.10 | +0.08 | 22.2% | -4.51 | 2.68 |
| 빅우드 | 50 | 0 | 0.00 | -0.01 | 23.7% | -4.62 | 2.58 |
| 실라 | 58 | 0 | 0.00 | -0.01 | 20.7% | -4.62 | 2.69 |
| 로니 | 55 | 53 | 0.96 | +0.00 | 21.5% | -5.03 | 2.69 |
| 잉클 | 68 | 0 | 0.00 | -0.01 | 23.0% | -5.36 | 2.74 |
| 죠안 | 61 | 65 | 1.07 | +0.00 | 21.1% | -5.48 | 2.74 |
| 오로라 | 51 | 0 | 0.00 | -0.03 | 22.8% | -5.65 | 2.76 |
| 네르 | 49 | 49 | 1.00 | -0.05 | 22.5% | -5.86 | 2.59 |
| 에피카 | 59 | 6 | 0.10 | -0.01 | 21.7% | -5.93 | 2.69 |
| 칸타 | 53 | 2 | 0.04 | +0.02 | 21.9% | -5.98 | 2.75 |
| 코미 | 89 | 10 | 0.11 | +0.01 | 22.8% | -6.18 | 2.78 |
| 롤렛 | 50 | 1 | 0.02 | -0.01 | 24.2% | -6.58 | 2.42 |
| 마고 | 71 | 16 | 0.23 | +0.08 | 22.6% | -6.68 | 2.68 |
| 캬롯 | 62 | 56 | 0.90 | +0.00 | 22.5% | -7.50 | 2.81 |
| 리츠 | 63 | 16 | 0.25 | +0.13 | 20.6% | -7.82 | 2.83 |
| 헤일리 | 60 | 0 | 0.00 | -0.04 | 22.7% | -7.87 | 2.80 |
| 티그 | 59 | 6 | 0.10 | -0.02 | 22.0% | -8.89 | 2.88 |
| 우로스 | 57 | 1 | 0.02 | +0.00 | 21.3% | -8.91 | 2.56 |
| 다야(퓨어샤인) | 52 | 104 | 2.00 | +0.00 | 19.5% | -9.61 | 2.92 |
| 리온 | 56 | 5 | 0.09 | +0.05 | 19.8% | -10.82 | 2.96 |
| 델리아 | 52 | 20 | 0.38 | -0.03 | 23.3% | -12.82 | 2.65 |
| 피라 | 60 | 47 | 0.78 | +0.68 | 22.3% | -18.32 | 2.65 |

## Test coverage of the 137 apostles
Method: a test counts for an apostle when its name starts with the apostle's module stem or its body contains the quoted apostle name. Tests whose name contains not_met/cannot/without/never/etc. are classed as not-met, the rest as met. This is a name heuristic; the table lists the actual tests so it can be checked by eye.

Summary: 66 apostles have both a met-class and a not-met-class test; 59 show only met-class tests; 12 only not-met-class; 0 have no test. **The plan's `<name>_condition_met` / `_not_met` pair exists by name for only about 20 apostles** (Task 1 bundle 1). Many others are covered by one combined or table-driven test (for example `leader_elsewhere`) that may check both sides but is not named so. I did not write the missing tests: that is test authoring, not a Task 8 simulation step. Needs a planner decision (see open questions).

| 사도 | met 테스트 | not-met 테스트 | 상태 |
|---|---|---|---|
| 클로에 | `meta_137_and_same_as_before`, `parses_137_abilities` | `bundle3_body_completion_accrues_only_the_increase`, `chloe_below_seven_stacks_cannot_use_and_spends_nothing`, `chloe_with_seven_stacks_boosts_seven_draws_and_keeps_the_stacks`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 죠안 | `joan_pulls_the_third_suit_tile_from_the_next_three_to_her_next_draw` | `joan_does_not_fire_when_the_tile_is_not_in_the_next_three`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `uros_without_a_stage_rise_has_no_cycle` | OK |
| 네르(빡침) | `bundle3_ner_records_the_dealer_in_winner_until_the_next_first_draw`, `ner_angry_first_draw_after_a_deal_in_boosts_five_pair_draws` | `chloe_below_seven_stacks_cannot_use_and_spends_nothing`, `ner_angry_without_a_previous_deal_in_does_nothing`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 에르핀(왕도) | `erpin_royal_ittsu_win_gains_two_han_other_wins_do_not` | `erpin_royal_five_kinds_does_not_fire`, `erpin_royal_six_kinds_of_a_suit_boosts_the_missing_ittsu_numbers`, `ner_angry_without_a_previous_deal_in_does_nothing`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 에피카 | `bundle3_shuro_copy_has_an_independent_use`, `epica_third_call_boosts_three_draws_from_the_ability_stream` | `ide_too_many_tiles_or_sp_short_does_not_move`, `untouched_base_wall_is_unchanged_without_a_firing_ability` | OK |
| 란 | `ran_and_sparat_marks_are_public`, `ran_ron_from_the_mark_gains_one_han_per_open_call` | `joan_does_not_fire_when_the_tile_is_not_in_the_next_three`, `ran_brands_the_lowest_ranked_opponent_and_a_call_from_them_offers_a_choice`, `ran_ties_go_to_the_seat_further_from_the_first_dealer_and_never_the_owner`, `random_play_with_view_abilities_keeps_views_leak_free`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 디아나(왕년) | `bundle4_diana_blocks_own_calls_after_use_and_rejects_them` | `bundle4_diana_applies_five_han_but_swaps_only_four_dead_wall_tiles` | OK |
| 티그(영웅) | `boosted_target_draw_swaps_toward_the_sources_waits_and_the_window_counts_source_draws`, `tig_hero_ron_from_the_marked_seat_gains_two_or_four_han`, `tig_hero_second_call_from_the_same_seat_boosts_that_seats_draws` | `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `tig_hero_calls_from_two_different_seats_do_not_fire` | OK |
| 우로스 | `bundle4_uros_protects_discards_until_the_third_later_own_draw`, `bundle4_uros_removes_ron_from_legal_actions_and_rejects_it` | `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `sion_without_a_bullet_or_a_river_tile_cannot_use_and_spends_nothing`, `uros_stage_rise_offers_a_free_cycle_of_the_wall_front`, `uros_without_a_stage_rise_has_no_cycle` | OK |
| 이드 | `ide_makes_haitei_her_draw_at_four_han`, `ide_stored_tsumo_follows_the_payment_ratio`, `ide_stores_the_deal_in_and_collects_it_from_the_next_payer` | `ide_parked_tile_never_returns_to_play`, `ide_too_many_tiles_or_sp_short_does_not_move` | OK |
| 리뉴아 | `bundle4_rinyua_blocks_calls_on_the_declaration_tile`, `choice_phases_always_get_a_legal_bot_answer`, `pick_phase_answers`, `ran_ron_from_the_mark_gains_one_han_per_open_call`, `rinyua_asks_which_winning_tile_becomes_the_ippatsu_draw`, `rinyua_riichi_designates_the_ippatsu_draw_and_makes_ippatsu_four_han` | `bundle4_rinyua_rejects_the_blocked_call`, `random_play_with_view_abilities_keeps_views_leak_free`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `rinyua_without_a_winning_tile_ahead_reserves_nothing_and_without_riichi_does_not_fire` | OK |
| 우이 | `tig_hero_ron_from_the_marked_seat_gains_two_or_four_han`, `ui_nine_tiles_of_a_suit_boosts_the_suit_and_one_opponents_honors` | `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `ui_with_fewer_than_nine_tiles_of_a_suit_does_nothing` | OK |
| 우이(기억) | `bundle3_ui_memory_picks_dominant_suit_including_called_melds`, `ui_memory_pond_adds_han_on_a_one_suit_win_only`, `ui_memory_swaps_the_next_draw_for_a_dead_wall_tile_of_her_suit` | `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `ui_memory_without_a_candidate_cannot_be_used_and_spends_nothing`, `ui_with_fewer_than_nine_tiles_of_a_suit_does_nothing` | OK |
| 시온 더 다크불릿 | `sion_loads_a_chosen_river_tile_as_her_next_draw`, `ui_memory_pond_adds_han_on_a_one_suit_win_only` | `bundle3_sion_retains_awarded_bullets_without_repeating_a_threshold`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 벨라 | `bella_condition_met_trades_a_river_tile_and_ends_her_turn`, `bella_nullified_use_spends_and_leaves_the_turn_open`, `bella_placed_tile_counts_for_the_opponents_furiten_only`, `choice_phases_always_get_a_legal_bot_answer`, `reconnect_gets_the_same_filtered_view_and_old_json_still_loads` | `bella_cannot_take_face_down_tiles_or_from_an_immune_seat`, `bella_condition_not_met_offers_nothing_and_costs_nothing`, `bella_exchanges_only_for_a_better_hand`, `bella_riichi_hand_can_only_give_the_drawn_tile`, `random_play_with_view_abilities_keeps_views_leak_free`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile` | OK |
| 비비 | `choice_phases_always_get_a_legal_bot_answer`, `vivi_swaps_the_dora_indicator_when_the_hidden_slot_gives_more_dora` | `random_play_with_view_abilities_keeps_views_leak_free`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `rinyua_without_a_winning_tile_ahead_reserves_nothing_and_without_riichi_does_not_fire`, `vivi_another_seat_keeps_dora`, `vivi_keeps_the_indicator_when_the_hidden_slot_is_no_better`, `vivi_swap_is_offered_with_a_private_look_and_withdrawn_by_playing_on`, `vivi_swaps_only_when_the_hidden_slot_gives_more_dora`, `vivi_toimen_scores_no_dora` | OK |
| 실비아 | `sylvia_counts_the_silver_dora_twice_for_herself_only`, `sylvia_reveals_the_next_indicator_slot_for_everyone` | `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `sylvia_with_no_slot_left_does_nothing_and_spends_nothing`, `vivi_holy_without_full_sp_does_nothing` | OK |
| 아야 | `bundle4_aya_rejects_discarding_any_other_tile` | `bundle4_aya_forces_only_the_frozen_draw_to_be_discarded` | OK |
| 요미 | `pick_phase_answers`, `yomi_picks_one_of_three_and_hides_the_discard_until_ron` | `rete_sp_not_full_or_empty_river_not_offered`, `yomi_middle_choice_keeps_the_other_two_in_order`, `yomi_sp_not_full_no_choice_and_discards_stay_visible` | OK |
| 비비(신성) | `bundle3_skia_marks_an_eligible_opponent`, `prompts_name_the_choice_for_wall_picks_and_exchanges`, `vivi_holy_riichi_gives_immunity_and_three_two_tile_choices` | `bundle3_carrot_halves_sp_but_skips_immune_seats`, `bundle3_vivi_holy_riichi_keeps_debuffs_that_landed_earlier`, `random_play_with_wall_abilities_never_loses_or_duplicates_a_tile`, `vivi_holy_without_full_sp_does_nothing`, `vivi_keeps_the_indicator_when_the_hidden_slot_is_no_better` | OK |
| 네르 | `ner_other_kotsu_win_gains_one`, `ner_own_kotsu_win_gains_two` | `ner_non_kotsu_win_gains_nothing` | OK |
| 리코타 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 로니 | `roni_condition_met` | `roni_condition_not_met` | OK |
| 마요 | `mayo_one_payer_pays_an_extra_han` | `mayo_fewer_than_three_sequences_does_not_fire` | OK |
| 마요(멋짐) | `bundle3_mayo_cool_collects_one_boast_per_other_ability_use` | - | not-met 누락(이름 기준) |
| 샤샤 | `shasha_reduces_the_leaders_win` | `shasha_without_a_triplet_is_not_offered` | OK |
| 에슈르 | `eshur_four_triplets_add_three`, `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 에슈르(마도) | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 스키아 | `bundle3_skia_marks_an_eligible_opponent` | `bundle3_caesar_transfers_only_an_eligible_opponents_sp`, `bundle3_carrot_halves_sp_but_skips_immune_seats`, `bundle3_nullified_carrot_pays_and_does_not_change_sp` | OK |
| 슈팡 | `activation_kind_examples`, `shupang_two_shuntsu_reduces_payment_with_honba`, `simultaneous_dealer_first`, `sp_fills_after_10_draws` | `shupang_fewer_than_two_shuntsu_no_reduction`, `shupang_sp_not_full_no_reduction` | OK |
| 캬롯 | `bundle3_mayo_cool_collects_one_boast_per_other_ability_use`, `bundle3_shuro_copy_has_an_independent_use`, `bundle3_skia_marks_an_eligible_opponent` | `bundle3_caesar_transfers_only_an_eligible_opponents_sp`, `bundle3_carrot_halves_sp_but_skips_immune_seats`, `bundle3_nullified_carrot_pays_and_does_not_change_sp` | OK |
| 폴랑 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 칸타 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 마리 | `marie_condition_met` | `marie_condition_not_met` | OK |
| 파트라 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 큐이 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 카렌 | `karen_last_place_pays_half` | `karen_not_last_pays_in_full` | OK |
| 에르핀 | `erpin_condition_met` | `erpin_condition_not_met` | OK |
| 티그 | - | `bundle4_tig_can_chi_from_other_seats_only_after_the_second_call` | met 누락(이름 기준) |
| 리온 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 코미 | `komi_third_call_adds_two_han_with_honba` | `komi_not_third_call_no_bonus`, `komi_sp_not_full_no_bonus`, `shupang_sp_not_full_no_reduction` | OK |
| 코미(수영복) | `komi_swimsuit_condition_met` | `komi_swimsuit_condition_not_met` | OK |
| 델리아 | `delia_condition_met` | `delia_condition_not_met`, `mute_condition_not_met` | OK |
| 루포 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 모모 | - | `bundle4_momo_counts_a_pon_for_concealed_triplet_yaku_without_changing_fu` | met 누락(이름 기준) |
| 버터 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 베니 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 베니(베니) | `bundle4_beni_honey_removes_and_rejects_the_pon` | `bundle4_beni_needs_three_paid_uses_against_the_same_discarder` | OK |
| 그윈 | `bundle4_gwyn_chooses_from_legal_interceptions_after_ron_passes`, `bundle4_gwyn_intercepts_daiminkan_and_prioritizes_a_pon_capable_gwyn`, `bundle4_gwyn_tie_goes_to_the_seat_nearest_after_the_discarder` | `bundle4_gwyn_does_not_intercept_without_spirit_points`, `bundle4_gwyn_kan_capable_seat_outranks_chi_only_seat` | OK |
| 슈로 | `bundle3_shuro_copy_has_an_independent_use` | - | not-met 누락(이름 기준) |
| 디아나 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 스패럿 | `ran_and_sparat_marks_are_public`, `sparat_condition_met` | `makasha_condition_not_met`, `random_play_with_view_abilities_keeps_views_leak_free`, `sparat_condition_not_met` | OK |
| 마고 | `mago_condition_met` | `mago_condition_not_met` | OK |
| 바나 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 밍스 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 유미미 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 쵸피 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 엘레나 | `elena_condition_met` | `elena_condition_not_met` | OK |
| 아멜리아 | `amelia_condition_met` | `amelia_condition_not_met` | OK |
| 아멜리아(R41) | - | `bundle3_ameliar41_can_clear_han_reduction_but_not_when_sealed` | met 누락(이름 기준) |
| 로네 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 로네(시장) | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 칸나 | `kanna_riichi_counts_as_four_with_honba` | `kanna_sp_not_full_riichi_stays_two`, `kanna_win_without_riichi_unchanged`, `komi_sp_not_full_no_bonus` | OK |
| 힐데 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 페스타 | `festa_and_alice_branches_are_announced_and_match_their_effects`, `festa_blue_extends_ippatsu_one_turn`, `festa_call_still_clears_ippatsu`, `festa_green_adds_two_han`, `festa_red_reduces_deal_in` | `random_play_with_view_abilities_keeps_views_leak_free`, `vivi_another_seat_keeps_dora` | OK |
| 리스티 | `choice_phases_always_get_a_legal_bot_answer`, `listi_learns_the_suit_groups_of_a_tenpai_target_and_nobody_else_does`, `reconnect_gets_the_same_filtered_view_and_old_json_still_loads` | `listi_offers_every_opponent_whatever_their_hands`, `opal_condition_not_met_with_a_short_gauge`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 헤일리 | `hailey_condition_met` | `hailey_condition_not_met` | OK |
| 헤일리(멀쩡) | - | `bundle3_hailey_keeps_deal_in_medals_until_a_win_spends_them` | met 누락(이름 기준) |
| 캐시 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 이드(재활) | `ide_stored_tsumo_follows_the_payment_ratio`, `ide_stores_the_deal_in_and_collects_it_from_the_next_payer` | - | not-met 누락(이름 기준) |
| 알레트 | `alette_condition_met` | `alette_condition_not_met` | OK |
| 타이다 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 오르 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 레이지 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 마에스트로 2호 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 아이시아 | `aishia_condition_met` | `aishia_condition_not_met` | OK |
| 하이디 | `haidi_condition_met` | `haidi_condition_not_met` | OK |
| 실라 | `sila_condition_met` | `sila_condition_not_met` | OK |
| 가비아 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 나이아 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 이프리트 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 라이카 | `activation_kind_examples`, `raika_seals_target_for_three_draws` | `raika_mixed_suits_not_offered`, `raika_sp_not_full_not_offered` | OK |
| 시저 | - | `bundle3_caesar_transfers_only_an_eligible_opponents_sp` | met 누락(이름 기준) |
| 니콜 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 잉클 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 미로 | `miro_mixed_tenpai_pays_in_full`, `miro_one_suit_tenpai_pays_half` | - | not-met 누락(이름 기준) |
| 코페 | - | `bundle3_body_completion_accrues_only_the_increase` | met 누락(이름 기준) |
| 멜루나 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 블랑셰 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 아일라 | `aila_non_itsu_ron_is_paid_by_the_discarder_only`, `aila_ron_spreads_half_to_the_other_two` | - | not-met 누락(이름 기준) |
| 오로라 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 빅우드 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 뮤트 | `mute_condition_met` | `mute_condition_not_met` | OK |
| 아르코 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 쥬비 | - | `bundle3_body_completion_accrues_only_the_increase` | met 누락(이름 기준) |
| 셰이디 | `choice_phases_always_get_a_legal_bot_answer`, `reconnect_gets_the_same_filtered_view_and_old_json_still_loads` | `listi_offers_every_opponent_whatever_their_hands`, `random_play_with_view_abilities_keeps_views_leak_free`, `shady_keeps_furiten_on_the_real_discards_and_needs_two_river_tiles`, `shady_shuffles_what_everyone_sees_but_not_the_real_rivers` | OK |
| 셰이디(역전) | `choice_phases_always_get_a_legal_bot_answer`, `pick_phase_answers` | `random_play_with_view_abilities_keeps_views_leak_free`, `reversal_face_down_discard_stays_hidden_until_the_round_ends`, `shady_keeps_furiten_on_the_real_discards_and_needs_two_river_tiles`, `target_choice_stays_inside_the_offered_seats` | OK |
| 림 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 림(혼돈) | - | `bundle4_rim_ignores_every_furiten_only_for_the_leader` | met 누락(이름 기준) |
| 스피키 | `bundle3_spiky_charges_by_honors_in_the_river` | - | not-met 누락(이름 기준) |
| 스피키(메이드) | `spiky_maid_cleared_river_is_hidden_from_other_seats_only` | `bundle4_spiky_maid_releases_river_furiten_and_keeps_called_history`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 에스피 | `bundle4_espie_rejects_ron_on_the_face_down_discard` | `bundle4_espie_discard_cannot_be_claimed_and_flips_on_the_next_turn`, `espie_face_down_discard_shows_no_real_id_to_others`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 베루 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 메죵 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 셀리네 | - | `bundle4_celine_bait_only_ignores_furiten_for_the_same_tile_kind` | met 누락(이름 기준) |
| 앨리스 | `aila_non_itsu_ron_is_paid_by_the_discarder_only`, `alice_ember_adds_one_han`, `alice_scratch_charges_the_marked_discarder`, `alice_umbrella_reduces_deal_in`, `festa_and_alice_branches_are_announced_and_match_their_effects` | `alice_scratch_does_not_raise_a_tsumo_share`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 레테 | `activation_kind_examples`, `uses_active_when_should_use` | `raika_sp_not_full_not_offered`, `rete_erases_only_the_chosen_tile`, `rete_other_tile_keeps_furiten`, `rete_sp_not_full_or_empty_river_not_offered` | OK |
| 바롱 | `baron_shows_every_opponent_the_same_other_tile_but_judges_the_real_one`, `choice_phases_always_get_a_legal_bot_answer`, `pick_phase_answers`, `reconnect_gets_the_same_filtered_view_and_old_json_still_loads` | `baron_condition_not_met_without_a_river_tile_or_a_full_gauge`, `baron_disguise_never_reaches_other_seats_through_events_and_never_collides`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 키샤 | `kisha_bonus_caps_at_three`, `kisha_condition_met` | `kisha_condition_not_met` | OK |
| 사리 | `leader_elsewhere`, `sari_other_discards_stay_inside_until_the_dealer_throws_again` | - | not-met 누락(이름 기준) |
| 다야 | `daya_first_draw_haku_is_dora_with_honba`, `leader_elsewhere` | `daya_other_seat_haku_is_not_her_dora`, `daya_sp_not_full_no_extra_dora` | OK |
| 다야(퓨어샤인) | `activation_kind_examples`, `daya_first_draw_haku_is_dora_with_honba` | `daya_other_seat_haku_is_not_her_dora`, `daya_sp_not_full_no_extra_dora`, `kanna_sp_not_full_riichi_stays_two` | OK |
| 루드 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 실피르 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 키디언 | `kidian_condition_met` | `kidian_condition_not_met` | OK |
| 시스트 | `syst_collects_half_a_million_per_hand_dora` | `syst_does_not_count_ura`, `syst_with_no_hand_dora_does_not_fire` | OK |
| 제이드 | - | `bundle3_jade_collects_green_draws_without_sp_and_resets_next_round` | met 누락(이름 기준) |
| 리츠 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 피라 | `bundle3_pira_kan_dora_recounts_earlier_draws` | - | not-met 누락(이름 기준) |
| 오팔 | `choice_phases_always_get_a_legal_bot_answer`, `opal_shows_everyone_the_targets_dora_count` | `opal_condition_not_met_with_a_short_gauge`, `random_play_with_view_abilities_keeps_views_leak_free` | OK |
| 네티 | `leader_elsewhere`, `neti_called_discard_is_recounted_too`, `neti_later_dora_recounts_old_discards` | - | not-met 누락(이름 기준) |
| 두두 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 아네트 | - | `anette_prediction_is_private_and_not_in_the_public_event`, `bundle3_anette_cannot_pick_self_and_nomination_is_private`, `random_play_with_view_abilities_keeps_views_leak_free` | met 누락(이름 기준) |
| 아라그니아 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 벨리타 | `belita_first_place_menzen_adds_three_with_honba` | `belita_not_first_menzen_adds_two_with_honba`, `belita_open_hand_no_bonus`, `belita_sp_not_full_no_bonus`, `daya_sp_not_full_no_extra_dora` | OK |
| 프리클 | `bundle4_prickle_disallows_calls_until_the_targets_third_draw` | - | not-met 누락(이름 기준) |
| 마카샤 | `makasha_condition_met` | `kidian_condition_not_met`, `makasha_condition_not_met` | OK |
| 셰럼 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 포셔 | `bundle3_posher_refunds_the_accepted_riichi_deposit` | - | not-met 누락(이름 기준) |
| 롤렛 | `bundle4_roulette_hidden_riichi_forbids_calls_and_other_discards` | `bundle3_hidden_riichi_locks_the_hand_but_stays_private`, `random_play_with_view_abilities_keeps_views_leak_free`, `roulette_hidden_riichi_shows_nothing_to_other_seats` | OK |
| 벨벳 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 아사나 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 피코라 | `leader_elsewhere` | - | not-met 누락(이름 기준) |
| 바리에 | `varie_judges_rank_before_the_bonus_han`, `varie_menzen_rank_rise_adds_one` | `varie_does_not_spend_when_rank_stays`, `varie_open_win_does_not_fire` | OK |
| 레비 | `leader_elsewhere`, `rebi_other_discards_stay_inside_until_the_dealer_throws_again` | - | not-met 누락(이름 기준) |
| 레비(졸업) | - | `bundle3_rebi_graduation_only_bonuses_the_first_win` | met 누락(이름 기준) |
| 스노키 | `leader_elsewhere` | - | not-met 누락(이름 기준) |

## Open questions for the planner
1. Coverage: should Codex add an explicit `<stem>_condition_met` and `<stem>_condition_not_met` test for each of the 71 flagged apostles (or confirm the existing combined tests count)? "Done when" literally asks for the registry test and the 2,000-game run, both green; the met/not-met pairs come from the Task 1 text.
2. Reactive abilities emit no `AbilityUsed`, so the "uses" column is empty for 24 apostles. Add an event/counter for reactive firing in the sim (not the protocol) for M8?
3. Aotenjou scoring makes placement-point means very noisy at about 58 games per apostle. For M8, rerun with a larger run (for example 20,000 games) or rank the outliers by mean rank instead.
4. Win rate 93% with 6.8% draws is far above ordinary mahjong. Probably the Riichi plus ability-free base rules with bot play, not an M7 regression (the same bots without apostles can be compared if wanted). Not investigated.
