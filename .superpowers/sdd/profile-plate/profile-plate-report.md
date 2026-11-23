# profile-plate report

Spec: docs/feedback/2026-11-23-next-patch.md. Branch profile-plate (from origin/master).

## Changes
- Seat cards are square apostle portraits only (ui/hud3d.ts); name and ability show in a body popover on tap/hover/focus (closes on outside tap, Escape or after 3 s). Turn = glowing border (`.seat-card.acting`).
- My SP bar and uses-left sit beside the ability button (`.ability-meter` in ui/actions.ts).
- Center plate (scene/panel.ts): per-seat wind, score, riichi pill, dealer (친) pill; middle: round, remaining tiles, honba, deposits. Dark backing, outlined text. Canvas size = next power of two >= longest projected edge x min(2, dpr), clamp 512..2048 (1024 low-spec); Table3D repaints on resize and low-spec change.
- tools/phone-smoke: P1 check (square portraits, overlap with 3D wall tiles via a dev-only `globalThis.__scene3d`), B10 now also measures portraits with the menu closed, extra desktop sizes 812x375 and 667x375, SMOKE_TRACE.

## P1 (phone-smoke, landscape, CPU-throttled Chromium / WebKit)
| device | min portrait side | non-square | wall-tile overlaps | overlaps with dora/hand/buttons/hint/bar |
|---|---|---|---|---|
| iPhone SE 568x320 | 44.0 | 0 | 0 (81 wall tiles) | 0 (40 samples) |
| iPhone 14 750x340 | 44.0 | 0 | 0 | 0 (41 samples) |
| Pixel 7 863x360 | 44.0 | 0 | 0 | 0 (9 samples) |
| iPad Mini 1024x768 | 53.8 | 0 | 0 | 0 (30 samples) |
| Desktop 1280x720 | 50.4 | 0 | 0 | 0 (15 samples) |
| Desktop 812x375 | 44.0 | 0 | 0 | 0 (7 samples) |
| Galaxy S9+ 658x320, Desktop 667x375 | not measured: lobby flow aborts before the table (see below) | | | |

## P2
Projected score plate (9.6 world units, camera TABLE_CAMERA), see scene/panel.test.ts:
- 667x375 canvas: far edge 113.8 px, near edge 126.2 px, height 97.3 px. Smallest text MIN_FONT = 58 design units of 512 -> 58 x 113.8 / 512 = 12.9 CSS px wide (far edge, worst case); 11.0 px tall after camera foreshortening. Score text is 58, round 62.
- 1280x720: far 218.4, near 242.3 px. Texture 512 px >= 242.3 x 2 = 485 (dpr 2); unit test checks texture >= shown x min(2, dpr) for 667x375, 812x375, 1280x720, 1920x1080 and the low-spec / 2048 clamps.
- Caveat: at 667x327 (stage with a quick bar) the far edge is 99.2 px -> 11.2 CSS px.

## P3
Unit tests (ui/hud3d.test.ts): seat cards hold only a portrait (no name, score, rank, SP, wind, ability text); tap shows name + ability, outside tap and 3 s close it; ability meter shows `SP 40 · 2회` from view.sp / view.uses_left next to the ability button.

## P4
- `npx vitest run --pool=threads --maxWorkers=3`: 33 files, 295 tests pass. `npm run typecheck`, `npm run build` pass.
- phone-smoke: A4, B5-B10, B12 do NOT all pass; every remaining failure also fails on origin/master or is outside my files:
  - iPhone SE: B6/B7/B9 fail identically on unmodified master (hand tile centers covered by table-screen, 33 taps blocked). Checked by running smoke on master.
  - Pixel 7 and 812x375: B10/B9 "메뉴" is covered by the fullscreen toggle (top-right overlap; quick bar / gear work of the other agent).
  - iPhone 14: B6 safe-area and B7 hand tile covered while action bar shown (not portrait related; P1 passes).
  - A4 fails in the room screen (fullscreen toggle covers "방 설정", apostle list rows covered) on SE, Galaxy, 667x375 and all portrait runs; Galaxy S9+ landscape and 667x375 never reach the table because `방 설정` cannot be tapped.
  - Passing: iPad Mini and Desktop 1280x720 pass A4, B5-B10, B12 fully; iPhone 14 passes A4, B5, B8-B10, B12; SE passes B5, B8, B10, B12; Pixel 7 passes B5-B8, B12.

Screenshots: table-1280x720.png, table-812x375.png (mid-game).
