# Plan 16: UI Enhancement & Pacing Improvement (UI 개선 및 대국 템포 정비)
- Builder: Codex
- Model / effort: gpt-5.3-codex, medium
- Branch: ui-enhancement-pacing
- May touch: client/src/, client/public/, engine/src/, bot/src/, server/src/, tools/, docs/feedback/
- Must not touch: data/abilities.csv, docs/design/
- Design refs: docs/feedback/2026-11-25-ui-critique.md, docs/design/01_대국규칙.md, docs/plans/15_ui-tooling.ko.md

**Status:** Partial. Tasks 2–4 reported under `.superpowers/sdd/16_ui-enhancement-pacing/`. Task 1 (souzu) has tile commits on main but no `task-1-report.md`.

## Background & Objective
Following the UI critique and player feedback on 2026-11-25:
1. **Souzu Visibility (삭수패 가시성)**: Souzu (bamboo) tiles have thin strokes and unconventional symbol layouts, causing recognition issues on mobile screens. We will remaster Souzu tiles to match traditional Riichi Mahjong layouts and increase stroke weight and color contrast.
2. **Bot Pacing (봇 턴 속도)**: Bot turns execute too quickly (<100ms), giving players no time to follow discards or understand game state. Introduce a configurable `min_think_delay` (600ms–1000ms with jitter).
3. **2-Step Discard (모바일 2-Step 타패)**: Prevent accidental discards on touch devices via 1st-tap lift-up with discard preview, 2nd-tap confirmation.
4. **CSS Tokens & Styling (클레이모피즘 토큰)**: Integrate `--clay-*` tokens and tactile button styles into `client/src/style.css`.

## Tasks

### Task 1: Souzu Tile Remaster & Visibility Enhancement
- Adjust Souzu glyph generation or SVG/texture assets for 1s through 9s.
- Follow traditional Japanese Riichi Mahjong tile symbol arrangements.
- Increase bamboo stroke thickness by ~1.5x and strengthen dark-green/red contrast.
- Run `python tools/check.py` to verify assets and client build.

### Task 2: Bot Pacing & Turn Delay
- In bot simulation / client table runner, introduce a minimum thinking delay (`min_think_delay`: ~800ms ± 150ms) before a bot action is submitted.
- Ensure automated discards show clear discard animations or state transitions so players can track opponent discards.
- Add toggle or speed setting in client options (Normal: 800ms, Fast: 300ms, Instant: 0ms for testing/simulations).

### Task 3: Mobile 2-Step Discard & Discard Preview
- On touch devices (or configurable), 1st tap lifts the tile up (`translateY(-8px)` + preview badge).
- 2nd tap or upward flick confirms discard.
- Tapping another tile switches selection smoothly.

### Task 4: UI Styling & Claymorphism Token Integration
- Add `--clay-radius`, `--clay-shadow`, and tactile interaction styles to `client/src/style.css`.
- Ensure center scoreboard uses 2x canvas DPR for crisp text rendering on mobile high-DPI displays.

## Verification
- `python tools/check.py` passes all steps.
- `cd client && npm test` passes.
- `node tools/phone-smoke/smoke.mjs <url>` verifies touch targets and layout stability.
