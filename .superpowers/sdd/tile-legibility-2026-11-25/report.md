# Private tile atlas synchronization and eight-sou readability

## Scope and ownership

User requests on 2026-11-25: correct the shared handoff first; apply existing corner numerals and dragon faces to the Hungeul atlas; then improve eight-sou differentiation from six-sou and increase face resolution.

Branch: `handoff-private-tile-sync`, based on `0f2496a`. No merge or push. The pre-existing 35-line CSS token change in `client/src/style.css` is excluded. The user explicitly authorized the private asset update; the old handoff's blanket asset restriction does not apply to this request.

## Findings and changes

- The served private atlas was stale. The public version already had corner numerals and updated dragon art, but the private version did not. The existing canonical generator builds both; the separate sample-folder generator is an older copy and was not used.
- Updated the shared handoff with actual runtime paths, observed behavior, remaining V1/V2 description mismatch, layout failures, verification commands and limits. Retracted the unsupported claim that the dealer patch added 100-seed server integration tests.
- Preserved the Hungeul numerals and Korean `만`, while regenerating corner numerals on all 30 suited faces, including red fives. All three dragon faces match the public atlas, including its recognizable white-dragon frame, green 發 and red 中.
- Eight-sou follows the searched reference: each row has two upright outer stalks and two diagonal inner stalks; the lower row mirrors the upper one. Six-sou retains its upright 3-by-2 leaf motif. Eight-sou remains entirely green for the existing green-yaku convention.
- Kept the 128-by-172 logical drawing coordinates. Rasterize paths and font outlines at 4x, then downsample to 2x output (256-by-344 per face, 2048-by-1720 atlas). This is native redraw plus antialiasing, not enlargement of the old bitmap. Cell order, UV fractions and CSS aspect ratio are unchanged.
- Public atlas is tracked; the Hungeul font and private atlas remain ignored. No game logic, ability data, CSS, protocol or renderer changes.

## Verification

- RED: new output-size test failed (old 1024-by-860 versus required 2048-by-1720). At 32px/48px, eight-sou retained 44/108 green pixels below the corner, versus six-sou's 72/151; the minimum 90% visibility check failed at both widths.
- GREEN: `TRICKCAL_PUBLIC_FONT=C:/Users/Administrator/AppData/Local/Temp/MPLUSRounded1c-ExtraBold.ttf python -m unittest discover -s tools/tiles -p 'test_*.py' -v`: 12 passed, none skipped. Public cell count/uniqueness, plain-gold one-pin, corner numerals, wind readability, double resolution and eight-sou small-size visibility are covered. This is a visibility regression proxy, not a human legibility score.
- `cd client; npx vitest run src/tiles.test.ts src/scene/tileMesh.test.ts --pool=threads --maxWorkers=2`: 2 files, 14 tests passed.
- `cd client; npm run build`: passed, including TypeScript checking. Existing private-atlas build-path and bundle-size warnings remain.
- Compared all 28 non-man face cells byte-for-byte between generated public and private atlases; identical. The ten man faces (including red five) remain different, preserving Hungeul.
- Downloaded the private atlas from the running localhost server and the current Cloudflare URL: both match local SHA-256 `d4a8ef681daa67a98c429ae4bdca6d41f527a33de1d92bce7a4578fa0e9f6a55` (598,381 bytes). Public atlas: 634,738 bytes.
- Reloaded an existing bot game at 812-by-375. Its hand contained both six-sou and eight-sou: the new diagonal eight-sou, corner labels, Hungeul man faces and red 中 rendered together. Existing 3D discards also rendered. No browser console errors were captured after reload.
- No physical phone test. Existing V2 description and mobile clipping problems remain outside this tile request; see the handoff.

## Reproduction and rollback

Generate using `python tools/tiles/build_faces.py <MPLUSRounded1c-ExtraBold.ttf>`. The current font is under the Windows temporary directory; locate it again if that file has been removed. Private Hungeul is read from `client/assets-private/fonts/Hungeul_OTF/Hungeul.otf`.

Original PNG backups and before/after hashes are under ignored `asset-work/tile-legibility-2026-11-25/`. Restore only the desired original atlas from there to roll back local art. Already-open games need a reload to replace cached image/GPU textures; no Rust server restart is required.

Review outputs: `C:/Users/Administrator/Documents/Codex/2026-11-25/dks/outputs/eight-sou-m-facing.png`, `hungeul-tile-atlas-updated.png`, `tile-asset-verification.json`. The private PNG must be regenerated on other PCs rather than expected from Git.

## Final M/W correction (2026-11-25)

Replaced the separated chevrons with the requested facing M/W arrangement. Regenerated both atlases, reran all 12 Python tile tests (pass), and compared against the preceding public atlas: only cell 25 (eight-sou) changed. Localhost and Cloudflare downloads match the new private SHA above. The earlier 14 client tests and build apply to the preceding resolution change; this follow-up changes only eight-sou art at the same dimensions. No merge or push. Preview: `outputs/eight-sou-m-facing.png`.

## Reference-checked correction (supersedes the preceding M/W sketch)

The user requested an actual mahjong-tile search. Inspected https://jan39.com/img_pai/s8.png and consulted https://www.winmahjong.com/mahjong-tiles/ (bamboo section). The previous all-diagonal M/W was a simplified sketch. Updated to the reference structure: two vertical outer stalks and two diagonal inner stalks per row, vertically mirrored. Only eight-sou cell 25 changed; 12 Python tests passed again; local and tunnel bytes match the current SHA above. No game logic or dimensions changed.

## Final seven-sou sprout refinement

User requested finishing by reinforcing seven-sou with the world-tree sprouts used by the other sou tiles. Kept one red sprout over two rows of three green sprouts, broadened the paired leaves, thickened their outlines and stems, and spaced rows at logical y=35/83/133. Only cell 24 changed relative to the reference-checked eight-sou commit. All 12 Python tests passed again; public/private non-man cells match and local/tunnel bytes match the new SHA above. Eight-sou, font, corner labels, dragons and 2x resolution are unchanged. No merge or push. Preview: `outputs/seven-sou-sprout-final.png`. This closes the requested tile-art scope; unrelated V2 descriptions and layout issues remain in the handoff.

## Eight-sou world-tree styling follow-up (latest)

User explicitly requested applying the seven-sou treatment to eight-sou as well. Kept the searched upright-outer/diagonal-inner mirrored placement, but replaced plain banded stalks with paired world-tree leaves and the exact green palette, thick stem and outline style used on seven-sou. A local coordinate basis aligns the sprouts along each vertical or diagonal stalk; the lower row mirrors the upper. Only cell 25 changed relative to 67f069c. Regenerated public/private atlases, reran all 12 Python tests (pass), verified all other cells unchanged and matched local/tunnel private bytes to the updated SHA above. Dimensions, corner numerals and Hungeul man faces are unchanged. Latest preview: `outputs/eight-sou-sprout-final.png`. No merge or push.

## Atlas polish — 2026-11-25

- Reserved a clear top band for suited corner numerals while preserving pip and sprout counts; applied to public character tiles and both pin/sou atlases. Kept the established seven/eight-sou layouts and thickened the other sou sprouts for closer visual weight.
- Added a one-pixel optical stroke to the private Hungeul man glyphs. Regenerated both atlases locally; the private font and atlas remain ignored and are not committed.
- Enlarged HUD dora tiles to 1.5rem in a separate stylesheet, preserving the unrelated existing modifications to style.css.
- Verification: tile generator unittest 13 passed; client tile and HUD tests 18 passed; client build passed (existing large bundle warning and development-only private atlas warning). A failed-before/fixed-after clearance test covers the public suited faces.
- Existing local Vite server returned bytes identical to the regenerated private atlas. Chromium bot games at 812x375 and 667x375: hand size and HUD overlap checks passed, with no console errors; screenshots and details in work/atlas-smoke-2026-11-25/. Brief 1-second throttled FPS sample failed (13.8/11.8 fps); no full match, real device, or full five-device run was performed.
- Standard phone smoke initially could not resolve playwright from tools; a temporary copy under client was used for two selected viewports only. check:no-scroll was stopped after an existing setup selector timeout. python tools/check.py passed formatting and clippy, then cargo test stopped because the running server.exe was locked (Windows error 5); do not claim full gate passed.
- Deploy: the running Vite checkout serves these local changes; automatic production deployment monitors origin/main, so a feature branch push alone does not update main. No merge was requested. Existing uncommitted client/src/style.css was not staged.

## Centered tile artwork follow-up

Removed the full-width top band after user feedback that the motifs looked too low. Kept the corner index and adjusted the affected glyphs, coin and stalk placements individually. Confirmed all 27 public suited faces clear the corner rectangle and the artwork midpoint remains within nine logical pixels of the vertical center. Tile checks: 14 passed. Reviewed all 38 public faces at 36 CSS pixels. Local Vite HTTP responses for both atlas variants matched the regenerated files byte for byte. No new browser game was played in this pass.

## Photo-based riichi layout revision

Compared the three suits against Nazki rhetorica's Japanese Mahjong Tiles 1 photograph (https://commons.wikimedia.org/wiki/File:Japanese_Mahjong_Tiles_1.jpg). Aligned the columns across all rows of six/eight pin and nine sou, separated the top pair of six pin, and placed the seven-pin diagonal over its square. Normal and red fives share coordinates. Public man numerals use one size. Reviewed the private 36px suit sheet, passed all 14 tile tests with the public font installed, and verified both localhost atlas responses against the generated files.
