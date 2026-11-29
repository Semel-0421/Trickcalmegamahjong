# Task 9a report: yakuman presentation framework

## Built
- `client/src/overlay/yakumanFx.ts`: 10 theme registry (T01–T10, `clip: null` everywhere, ready for 9b), yakuman table in assignment-table order (variants point at the base theme; excluded local/original yakuman are absent), `resolveYakuman`, `loadThemeClip` (1 s budget from event arrival), `playYakuman` (clip or generic band, then 3 s title card).
- `winScreen.ts`: tier-5 wins with a presented yakuman start the clip load on arrival, run the existing win cut-in, then the layer at +1400 ms. `makeWinScreen` gets an optional `apostleOf` (wired in `ui/overlay.ts`) for the winner art.
- `cutin.ts` / `director.ts`: new optional 6th arg `yakumanLayer`; the extra `victory` clip is skipped when the layer takes over. Non-yakuman calls keep their exact old argument list.
- `table.css`: `.yakuman-*` block next to the tier-5 block; glow `::before` hidden when the layer runs; reduced-motion disables the animations.
- Fixtures (`scene/fixtures.ts`): `yakumanWin`, `kokushiWin` (국사무쌍 13면), `daisangenWin` (no own clip), `doubleYakumanWin`, `daisharinWin` (excluded), `daichiseiWin`.
- `winTier.test.ts`: ability-only 13+ han (no 13-han yaku) stays tier 4.
- `tools/screen-capture/yakuman.py`: captures the generic band peak and the title card for four fixtures at both sizes (needs only the Vite server).

## Timing (generic)
0–1.4 s win cut-in, band 3.6 s (1.4–5.0 s), title card 3 s (5.0–8.0 s) = `PRESENTATION_MS[5]` 8000. Clip theme: 1.4 s + clip ms (<=10 s) + 3 s.

## P9 points and evidence
- Every presented yakuman resolves to a theme: `resolveYakuman` tests (lookup, variants, two yakuman). 국사무쌍 plays generic until 9b (clip null; registry field ready).
- Title card shows real hand, name, stamp: test "skips to the title card" (14 tiles) and capture JSON `tiles: 14`.
- Name >= 10 % of viewport height: font 12vh (`min(12vh,14vw)`); measured name box 0.126 of height at 1920x1080 and 812x375, all cases (`yakuman-measure.json`).
- Skip: no skip before 3 s (clip, tap and Enter), skip lands on the title card with the hand, title card cannot be dismissed (click/pointer/Enter during the 3 s). Generic band is not skippable (3.6 s only).
- Clip-late fallback: `loadThemeClip` null after 1 s; `playYakuman` with a null clip shows the generic stage.
- Reduced motion: poster 2 s (generic still when no clip), then a static title card.
- Excluded yakuman (대차륜, 볼따구, 일곱 자매): no layer, old cut-in call, 8 s (winScreen test). Excluded plus standard: standard one plays. 대칠성: T05, title "대칠성", "더블 역만". Double: both names, "더블 역만".
- Distinct from tier 4: tier 4 unchanged; the layer is a full-stage cover.

## Decisions to check
- Titles come from the engine yaku name table (`yakuName`), so 사암각 shows as "스안커" and 13면대기 as "국사무쌍 13면" (consistent with the result panel). Change names in `yakuNames` if the design doc wording is preferred.
- "Double": sum of han over 13+ han yaku >= 26, or two presented yakuman. An excluded 13-han yaku next to a presented one therefore counts toward the stamp but not the names.
- No `client/public/` files added.

## Results
- `npx vitest run`: 36 files, 368 tests pass. `npm run typecheck`: clean.
- Captures (not committed): `.superpowers/sdd/20-table-screen-benchmark/scratch/t9a/` — `{daisangen,double,kokushi13,daichisei}-{band,title}-{pc,phone}.png` and `yakuman-measure.json`. The band shots show the placeholder cut-in art (fan art is not in the repo).
- Ports used: client 5313 only (stopped). No game server needed.

## Follow-up (Planner review)
- Title-card hand tiles: 9.6% of viewport height on PC, 13.1% on phone (measured, `title.tile` in yakuman-measure.json); one row, max 90vw (1130 px / 533 px wide). Name stays 12.6%. A CSS test pins the sizes.
- Band art: `yakumanArt` uses `portraitFile(apostle)` (real app manifest) and shows the idle cell of the 2048 px pose sheet; placeholder only for apostles without art. Fixtures map to real apostles (`yakumanFixtureApostle`). Test checks poses/diana-prime.webp.
- All 16 PNGs re-captured. vitest 370 pass, typecheck clean.
