# Balanced bot open tanyao

## Scope

The 1,000,000-game baseline used the standard bot. Its 500,000 hanchan subset recorded tanyao in 9.59% of wins, compared with 22.54% in the Tenhou reference. The live room uses four human-inspired profiles, so this change was evaluated against the current four-profile lineup with the Pilot V2 apostles.

Enable the existing open-tanyao policy on the balanced profile. It checks hand shape, the offered tiles, a strict shanten improvement after discarding, and push/fold before calling. The regression test checks a productive chi, refusal of a terminal chi, refusal of a chi at unchanged shanten, and the historical standard profile's response.

## Same-seed comparison

Each comparison uses the same seed range, game length and apostle assignment on both sides. Yaku rates are per win. Table call rate and balanced-seat win and deal-in rates are per seat-round. Rank is averaged across completed games. All 7,000 games completed without errors.

| Length and metric | Before | After |
| --- | ---: | ---: |
| Hanchan, tanyao in wins | 2,319/18,650 (12.43%) | 3,060/19,039 (16.07%) |
| Hanchan, riichi in wins | 46.76% | 41.23% |
| Hanchan, table call rate | 39.45% | 45.14% |
| Hanchan, balanced mean rank | 2.549 | 2.266 |
| Hanchan, balanced first / fourth place | 22.85% / 25.85% | 32.30% / 18.75% |
| Hanchan, balanced win / deal-in rate | 21.84% / 12.74% | 21.13% / 13.54% |
| Tonpuu, tanyao in wins | 867/6,986 (12.41%) | 1,169/7,128 (16.40%) |
| Tonpuu, riichi in wins | 47.32% | 41.05% |
| Tonpuu, table call rate | 39.71% | 45.59% |
| Tonpuu, balanced mean rank | 2.495 | 2.312 |
| Tonpuu, balanced first / fourth place | 26.47% / 26.80% | 32.40% / 21.27% |
| Tonpuu, balanced win / deal-in rate | 22.29% / 12.58% | 21.69% / 12.80% |

The result supports shipping this policy candidate for review. It also shows a higher balanced-seat deal-in rate in both samples. The simulation measures bot self-play against this lineup.

## Reproduction and verification

- Hanchan: `sim --games 2000 --seed 2026120931 --threads 8 --length hanchan --profile human --apostles pilot-v2 --walls 1000 --json hanchan.json`
- Tonpuu: `sim --games 1500 --seed 2026120932 --threads 6 --length tonpuu --profile human --apostles pilot-v2 --walls 1000 --json tonpuu.json`
- Build both revisions with `cargo build --locked --release -p sim`. The baseline is master at 1f6ed65. Raw local results are in D:/Trickcalmegamahjong/work/bot-tanyao-20261209.
- `cargo test --locked --release -p bot -p sim` passed 61 tests with one previously ignored test. `cargo fmt -p bot --check` passed. Workspace formatting reports differences in unchanged server and admin-daemon sources.
- Review, merge and deployment are pending.
