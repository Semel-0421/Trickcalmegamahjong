# Task 3 — Enlarge the table and clarify discarded tiles

Base: `f76cbcd` on `codex/opening-ui-research`.

- Tightened effective 3D camera FOV from 48° to 45° on phone landscape and from 45° to 43° on wide desktop. The camera helper now supplies the field of view used in the renderer and projection tests. Tile coordinates, scales and the seat-relative meld rule are unchanged.
- Lightened the matte tsumogiri gray and riichi blue face tints. The desktop portrait clearance now includes projected rivers and melds and adds an 8 px gap.
- Fixed the projection fixtures to measure the actual camera. At 667×375 the smallest score lettering grows from about 8.6 to 9.3 CSS px horizontally. The earlier 11 px assertion used a 36° camera even though the old renderer ran at 48°; the previous threshold was not achieved on screen.

## Verification

- Production build and 208 focused client tests passed. Table-fit coverage includes four open kans per seat at 568×320 and 667×375, alongside the long river footprint and own third river row checks.
- Paired local WebKit captures used the same match and tiles, reproducing the old camera and discard tints for the baseline. Minimum projected river widths grew from 10.1 to 10.9 CSS px at 568×320 and from 11.9 to 12.8 at 667×375. These normal-turn mobile captures had no river or meld clipping or overlaps. A separate 568×320 live frame with two call buttons had no overlaps in the sampled state.
- The desktop portrait initially intersected some meld bounding boxes. A projected-tile clearance retest in Chromium with 18 discards in every river, two open melds on the right and four across found no river or meld clipping or HUD overlap at 1280×720, 667×375 or 568×320. This dense layout was a fixture; the paired mobile images are actual bot gameplay.
- The spelling check found only the unchanged Three.js `metalness` property. The diff whitespace check passed. Physical handsets and all live action combinations were outside this verification.
- Local comparisons and geometry evidence: `D:/Trickcalmegamahjong/asset-work/ui-table-zoom-20261212/`.
