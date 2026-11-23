# Options window (설정) report

Built `client/src/ui/options.ts`: modal `<dialog role=dialog aria-modal>` on `<body>`, focus trap, Esc/close/backdrop, focus returns to the gear (falls back to the live gear if the table DOM was rebuilt).
Sections: 소리 (BGM and SFX volume 0-100 + mute), 플레이 (6 quick toggles with help text), 화면 (저사양 모드, 움직임 줄이기, default follows prefers-reduced-motion), 기타 (설정 초기화 with inline confirm). 손패 크기 skipped (not trivial).

- Storage: `trickcal.options` (new), `trickcal.quickSettings`, `trickcal.lowSpec`; all wrapped in try/catch. Old `soundOff` is read as the initial SFX mute and migrated once; `soundOff` is gone from QuickSettings.
- Wiring: Sfx has a master GainNode (`setVolume`); bgm master gain = volume/100, or 0 when muted (bgm subscribes to settings itself, so main.ts is untouched); shared live settings objects plus `subscribeSettings` keep dialog, quick bar and stage in sync.
- Table: gear (44x44) at the stage top-right; the stage `메뉴` disclosure is removed. The quick bar now has 쯔모기리, 후로없음, 자동화료, 자동정리, 한 번 눌러 버리기; 리치 확인 and 저사양 moved into the dialog. On tall screens the top/right seat cards move down (style.css only) to clear the gear.
- Limit: 움직임 줄이기 sets `html[data-motion=reduce]` and stops CSS motion; the 3D scene (table3d.ts, not editable here) still reads the device setting only.

## Results
- vitest 304 pass (new options.test.ts: persistence, legacy sound, sfx and bgm gain wiring, dialog focus/Esc/Tab trap, re-render survival, reset); typecheck and build pass.
- tools/phone-smoke/options-probe.mjs (new; iPhone SE, Pixel 7 landscape, 812x375, 1280x720): all checks pass. Gear >= 44x44 on lobby, room and table; all dialog controls >= 44x44; dialog fits the viewport; no overlap with seat cards, dora panel, hand, action bar, hint, quick bar or the fullscreen toggle; dialog survives table re-renders; focus returns.
- Official smoke (SE, Pixel 7, 1280x720): B10 (table toggles) passes everywhere. Remaining fails, not compared with a baseline run: SE room picker row hit by `.room-settings` (A4/P1.1), SE B6/B7/B9 hand tiles covered, C16 fps under CPU throttle. The lowSpec button left the bar, so C16 prints null for it.

## Update: baseline comparison (iPhone SE, official smoke, landscape + portrait)
Baseline = origin/master cace9e3 (own worktree), branch = options-window. Reports in `base/` and `smoke/`.

| Item | master | branch |
|---|---|---|
| A4 | FAIL (room picker row covered by SECTION.panel room, 31,127) | FAIL, identical |
| B6 / B7 / B9 | FAIL | FAIL, identical |
| B10 | PASS | PASS |
| C16 | PASS | FAIL (fps, informational) |

A4/B6/B7/B9 fail on master here too, so they are master baseline, not regressions. The first branch run was worse on A4 because the room gear sat in a new header row; it now sits in the room-code row, same layout as master.
움직임 줄이기 now reaches the 3D scene: table3d.ts reads `reducedMotionOn()` from settings.ts instead of matchMedia.
Gear vs `.fullscreen-toggle`: zero overlap at 667x375, 812x375, 1280x720 on lobby, room and table (options-probe). `check:no-scroll` fails identically on master at 812x375 and 667x375 (lobby main-clipped, setup timeouts); fullscreen-toggle fixes belong to the other branch.

## Update 2: merged master c6decf2 (toggle moved to the footer)
Baseline = c6decf2 in its own worktree (`base/`), branch = `smoke/`, `se/`, `se2/`. The first merged run regressed SE A4/B9/B10 (5th quick toggle hit the abilities summary; room gear row wrapped). Fixes: quick bar back to master's four toggles with 한 번 눌러 버리기 and 리치 확인 in the `메뉴` disclosure, gear at the screen corner (clear of the menu), room gear in the title row.
Final, all 5 devices, both orientations: A4, B6, B7, B9, B10 pass, same as baseline. C16 fps fails on 4 devices on both. `check:no-scroll`: 14 failing cases on the branch and on c6decf2 alike (lobby main-clipped at 812x375/667x375, setup timeouts), so master baseline.

Screenshots: options-dialog-desktop-1280x720.png, options-dialog-phone-812x375.png, options-dialog-table-desktop-1280x720.png, options-dialog-table-phone-812x375.png, plus table-*.png and room-*.png.
