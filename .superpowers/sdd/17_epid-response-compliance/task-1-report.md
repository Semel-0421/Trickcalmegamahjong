# Plan 17 Task 1 — Public Hungeul tile atlas

## Ownership and scope

- Builder: Codex; worktree/branch: `epid-p17-tiles`.
- Base: `bcd01299144cf4a3ceda0dfc038e21bc065adcbb`, also the merge base with `handoff-private-tile-sync`.
- Instructions: external `prompt-codex-t1-tiles.md`, `worker-1-tiles.spec.md`, repository Plan 17 Task 1 and AGENTS.md.
- Created the external `.codex-t1-started` marker first to prevent the daily cron from re-firing.
- Resumed the existing uncommitted Task 1 implementation and incomplete report; reviewed the diff before continuing. Other UI screenshot changes and untracked `.serena/` are excluded.
- Task 1 only. Task 2 is already present in the base; Tasks 3–5 were not started.
- One path-scoped local commit includes this report. No merge, push or deployment. Planner review and user merge/push approval remain separate.

## Changes

- Regenerated `client/public/tiles/atlas.png` using the local Hungeul font: 2048 x 1720, 38 occupied cells, 587,931 bytes.
- SHA-256: `0d9a25be507241712d89711e7de26297c2d3b6523b77ed2dee59f21de2d6d429`.
- `tools/tiles/build_faces.py`: generate public and local atlases with Hungeul man tiles; accept `--hungeul-font` for worktrees; fail before overwriting the public atlas if the required local font is absent.
- `tools/tiles/test_build_faces.py`: cover the missing-font failure without writing an atlas.
- `client/vite.config.ts`: tunnel mode uses the public raster and blocks private-atlas/font requests, including encoded paths. Existing raw-private/secrets guards remain in place.
- `client/src/scene/tileMesh.test.ts`: actual Vite build/preview and HTTP tests verify public PNG bytes, private/font file exclusion, public fallback loading and tunnel HTTP blocking with an existing private fixture.
- `README.md`: one public-release-tiles paragraph with the regeneration command and raster-only distribution rule.

## Decisions and interfaces

- The base config exposed private-atlas in tunnel mode, while the existing `tools/test-tunnel-config.mjs` and Task 1 require blocking it. Followed Task 1; tunnel users now receive the committed public Hungeul PNG. Local development still supports its private override.
- Distribution exclusions concern files/directories. Existing runtime URL fallback strings remain; no private atlas or font file is shipped.
- No new dependency, runtime atlas loader change, ability/audio/style change or Task 2 reimplementation was needed.
- Existing report recorded RED failures for the missing-font check and tunnel config before implementation. This resumed run independently verifies the final implementation; it does not claim to have witnessed those earlier RED runs.

## Verification

Regeneration:

```powershell
python tools/tiles/build_faces.py C:/Users/Administrator/AppData/Local/Temp/MPLUSRounded1c-ExtraBold.ttf --hungeul-font D:/Trickcalmegamahjong/client/assets-private/fonts/Hungeul_OTF/Hungeul.otf
$env:TRICKCAL_PUBLIC_FONT='C:/Users/Administrator/AppData/Local/Temp/MPLUSRounded1c-ExtraBold.ttf'
python -m unittest discover -s tools/tiles -p test_build_faces.py
node tools/test-tunnel-config.mjs
python tools/check.py
```

- Python tile tests: 15 passed, no skips; existing Pillow `getdata()` deprecation warning.
- Tunnel config check: passed.
- PNG visual inspection: completed; Hungeul man tiles, red fives and 38-cell layout present.
- Initial standalone npm test ran before the fresh worktree's WASM bindings existed and failed on missing `engine_wasm.js`. Full check generates these ignored prerequisites before client tests.
- Full check: `python tools/check.py` exited 0 and printed `OK` (13/13 steps). This includes fmt, clippy, workspace tests, protocol export/drift, WASM builds, client typecheck, `npm test` and `npm run build`.
- Final client suite: 34 test files passed, 315 tests passed. Both new real HTTP/build atlas tests passed.
- Production audit: `dist/tiles/atlas.png` matches the source SHA-256 above; no private-atlas, assets-private or font files in dist; no tracked .otf/.ttf files.
- Build warnings: existing private-atlas URL reference remains unresolved for runtime fallback; existing main JS chunk exceeds 500 kB. Neither warning fails the build.
- `git diff --check`: passed. Final verification log: `scratch/resume-check.log`.
- Independent review agent examined the scoped diff and spec: no findings. Review did not run tests or verify WebGL rendering.
- Logs are under `.superpowers/sdd/17_epid-response-compliance/scratch/` (ignored).

## Limitations and next steps

- Static loading uses real HTTP/PNG bytes with an injected Three.js texture loader; actual browser WebGL gameplay and physical-phone checks were not run.
- Font files and generated build output remain outside the commit.
- Planner should review this Task 1 commit/report before integration. Full email archival (Task 0), other Plan 17 tasks and public release authorization remain outside this worker's scope.

## Follow-up verification

- On 2026-11-26, reran the tile generator unittest with `TRICKCAL_PUBLIC_FONT` set to the installed public font: all 15 passed, none skipped.
- Removed an extra trailing blank line that made `git diff --check bcd0129 04cc17a` report whitespace despite the original report saying it passed.
