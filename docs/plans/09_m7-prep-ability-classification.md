# M7 Prep: Ability Implementation Classification Plan

> Builder: **Codex** (Orca worktree). Report in `.superpowers/sdd/09_m7-prep/task-1-report.md`. Runs in parallel with M6; may create only `docs/design/11_능력구현분류.md` and `tools/classify_abilities.py` (+ its test). No engine code.

**Goal:** For all 137 abilities in `data/abilities.csv`, say which M6 hook, effect type and view/wall facility each needs, and list every need the M6 design does not cover, so the M7 plan can be written from facts.

**Spec:** `docs/plans/07_m6-ability-core.md` (hooks: on_hand_start, on_draw, on_discard, on_call, on_opponent_call, on_riichi, on_win_check, on_score, on_deal_in, on_hand_end, active UseAbility; effects: AddHan, ReplaceYakuHan, ReducePaymentHan, ExtraDoraKind, Seal, EraseRiverTile, HideDiscards, WallChoice, MoveTileToDeadWall, OddsBoost), `docs/design/02_능력시스템.md` §3, §4, §8, `docs/design/08_기술설계.md` §3.3, §4.

## Task 1: Classification document

- `tools/classify_abilities.py`: reads the CSV and writes the skeleton table (one row per apostle: race, apostle, eldain, trigger, limit, kind, activation Active/Reactive by the M6 rule: trigger contains `임의` or starts with `내 차례`). Test `tools/test_classify_abilities.py` (unittest): 137 rows, 라이카 Active, 슈팡 Reactive.
- `docs/design/11_능력구현분류.md` (Korean): the generated table plus, filled in by reading each effect text, columns: 필요한 훅, 필요한 효과(M6 Effect 이름 또는 "신규: …"), 상태(스택·표식 등 국/게임 사이 유지 여부), 화면 처리(02 §8), 난이도(하/중/상). Then sections:
  1. M6 Effect로 충분한 능력 수와 목록
  2. 신규 Effect·훅·상태가 필요한 능력: 필요한 것별로 묶어서 (예: "지불자 선택 지불 — 마요, 시스트")
  3. 규칙 해석이 모호한 능력(질문 형태로, 추측하지 않음)
  4. M7 작업 묶음 제안(난이도·공통 기능 기준 5~8개 묶음)
- Do not edit `data/abilities.csv` or other design docs.
- Commit `docs: ability implementation classification for M7`.

## Done when

Every one of the 137 rows has all columns filled, the test passes, and `python tools/check.py` prints OK.
