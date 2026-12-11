# Task 2 — Improve compact low-spec table readability

Base: `5800243` on `codex/opening-ui-research`.

- Compact landscape canvases use up to 1.5 rendering pixels per CSS pixel in low-spec mode, capped by native density and a 560,000-pixel budget for the increase. A canvas that already exceeds the budget at 1× stays at 1×.
- The camera, tile layout, score-panel texture policy, full-quality ratio and low-spec shadows and effects retain their settings.

## Verification

- The production client build passed. The full Vitest run passed 514 tests. The two known picker failures in `client/src/ui/m5.test.ts` reproduced exactly as reported on the base branch in Task 1. The new rendering test covers the phone cap, larger phone budget, desktop and narrow canvases, mode changes and DPR 1.
- Scoped spelling reported only the existing Three.js `metalness` property. The diff whitespace check passed.
- A local WebKit bot round held the same 20 discards, three meld tiles and 14 own hand tiles across the paired 568×320 captures. The old 1× buffer was reproduced by overriding the renderer density in the running scene for the first capture. Restoring the new policy changed the actual buffer from 565×313 to 847×469 and preserved tile projection and hand geometry. Shadows stayed off.
- On the same page, the 667×375 viewport rendered at 996×552, 812×375 at 1109×504 and 1280×720 at 1180×659 (1×). The 812×375 canvas was within the added-resolution budget. The emulated test did not measure physical-device frame rate or battery use.
- Local capture comparison and raw measurements: `D:/Trickcalmegamahjong/asset-work/ui-table-readability-20261212/`.
