# Task 3 audit — fan profile integration

- Audit base: `8ab0971` (includes `bcd0129`). The portrait and profile-motion commits `cd50991` and `f9c8364` are ancestors of this base; reapplying them is unnecessary.
- The manifest contains 21 pilot portraits, and `client/public/apostles` contains 42 WebP files (portrait and motion atlas for each pilot). The earlier task reports describe their fan-art origin; this audit did not independently trace each source image.
- `portrait()` shows the character's initial when a manifest entry or image is missing. The picker and server restrict selectable apostles to those in the portrait manifest. This existing 21-character restriction is stricter than merely displaying placeholders for all 137; do not claim the full roster is selectable or change the roster without resolving the design discrepancy.
- On this base, `npx vitest run src/ui/hud3d.test.ts src/ui/m5.test.ts src/ui/table.test.ts src/scene/tileMesh.test.ts --pool=threads --maxWorkers=3` passed 59 tests in 4 files. jsdom emitted canvas-not-implemented messages; the test process passed.
- Task 3 is not signed off: phone-smoke and portrait overlap must be rerun on the final integrated HUD, including open and closed sidebar states. Asset provenance and the roster discrepancy also remain to be resolved. Prior task reports are historical evidence, not a fresh visual verification.
