# Mobile HUD follow-up

- Owner: Codex, branch `Semel-0421/nov26-codex-large-work`, base `fc337c9`. Read `nov26-cursor-validation/.superpowers/sdd/integration-nov26/release-validation.ko.md` and used the existing phone-smoke criteria.
- Short landscape puts the action bar, self portrait and clock above the hand in independent columns. The abilities summary sits under the gear, clear of the open quick menu. The reconnect-ready control no longer covers the hand. The scene skips painting and performance sampling while the rotation gate hides the canvas, and the probe records browser orientation events as well as the Playwright round trip.
- Local pre-fix reproduction (`hud-before`): iPhone SE seat overlap 1,254px² and blocked Pass/Cancel; Galaxy S9+ Pass covered by a summary. After the HUD layout changes, each of five emulated profiles passed P1, B6, B7 and B10 in a real local bot match. The minimum hand tile was 36.3×50px and the minimum action target was 44×44px.
- In that run all five landscape-start round trips passed B5. Portrait-start recovery passed for iPhone SE and iPhone 14, and measured 643ms on Pixel 7, 507ms on Galaxy S9+ and 503ms on iPad Mini. Those three did recover with their hands visible and a sized canvas. This sample preceded the change to skip hidden scoreboard painting and frame sampling.
- The targeted HUD probe reuses the repository's phone-smoke measurement functions and starts a fresh host room for each orientation. This avoids Quick Start joining an unrelated test room. Raw reports and screenshots are under `D:/trickcal-cargo-target/nov26-codex-large-work/hud-before`, `hud-rooms-final` and `hud-rotation-final`. Keep screenshots and generated outputs outside git.
- C16 remained below 30fps in the short emulated sample. Device safe areas were approximated by the existing harness. Physical-device verification remains open.
- Focused client suites passed 78 tests across `table3d`, `rotateGate`, `hud3d` and `table`.

## Cold rotation follow-up

- A second five-device run passed landscape-start recovery on all five. Portrait-start still failed intermittently on iPhone SE and Galaxy S9+ (`hud-rotation-final`, `hud-cold-recheck`). Both restored usable hands. Galaxy S9+ had a worst in-page frame time of 809ms in that sample.
- The scene now lets the HUD paint one frame before restarting WebGL. The resize observer defers renderer resize and profile projection to the next animation frame and guards against applying a resize to a disposed stage.
- The subsequent portrait-start probe passed on iPhone SE (0ms in-page, 53ms Playwright round trip) and Galaxy S9+ (5ms in-page, 1,313ms round trip). Both restored 14 hand tiles and a nonzero canvas width. Reference: `D:/trickcal-cargo-target/nov26-codex-large-work/hud-cold-deferred/auto-report.md`.
- Final targeted real-match run with a 12-character Korean nickname and shanten preview passed P1, B6, B7, B9 and B10 on iPhone SE and Galaxy S9+. Minimum hand tile 36.3×50px, minimum action target 44×44px, zero blocked taps. Both orientations passed B5 on both profiles: in-page frame times 1–4ms. The slowest Playwright round trip in that run was 788ms. The separate 2-second C16 samples missed 30fps on both (21.8fps WebKit, 11.8fps Chromium with 4× CPU throttling). Reference: `D:/trickcal-cargo-target/nov26-codex-large-work/hud-final-two/auto-report.md`.

## Final verification at 5ef52bb

- `python tools/check.py` exited 0 with the worktree's external D: target. Rust workspace, WebSocket match completion, protocol drift, Wasm, client typecheck, 320 client tests in 34 files, and the production build passed. Raw log: `D:/trickcal-cargo-target/nov26-codex-large-work/check-final-2.log`.
- `npm run check:no-scroll` with `SIZE=667x375`, `FS=1` and unpaced local bots passed all six screens through standings. Every screen measured `scrollH=375 innerH=375`. Raw log: `D:/trickcal-cargo-target/nov26-codex-large-work/no-scroll-667-fs.log`.
- Scope commits: HUD `4ca29dd` and `5ef52bb`, Cargo-target tooling `9e99fff`, bot pacing `a14ac37` and `cd710dc`, shanten `fd764fe`. All are local. The two temporary listeners used for browser verification were stopped. The existing untracked `.serena/` was left in the worktree.
