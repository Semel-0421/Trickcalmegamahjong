# Task 7 report — win, exhaustive draw and next-hand readiness

Branch: `Semel-0421/ui3d-presentation`. Merged the approved last-hand decision from `2a40b9e` and synchronized with `master` at `a69a22b` before reporting. Task commit: `git log -1 --format=%H -- .superpowers/sdd/ui-3d-table/task-7-report.md`.

## Playback and readiness

- The Director runs end-of-hand presentations at normal speed even with a queue backlog. Completion waits for both the scene and the DOM overlay. Win reveals the hand, any melds, the winning tile and the score gain. Draw reveals only the tenpai seats' hands. The overlay and timers survive a table rerender.
- A confirm button or a timer sends `next_round` once after an ordinary hand. The timer starts when the result panel opens and expires after four seconds. Changing hands or going back clears it. A failed network send leaves manual confirmation available.
- On the last hand, the client keeps the table through the final scene presentation and result panel even when the server sends `game_over` immediately. Confirm or the same four-second timer opens the final standings locally. Neither path sends `next_round`. The server, protocol and Cursor-owned files have no Task 7 edits.
- A reconnect snapshot with a locally known result for the same hand retains that result without restarting playback or its deadline. The server sends an empty event list and supplies no round-end history on a fresh reconnect. If the snapshot has no legal actions or acting timers and the client has no result, it offers **다음 국 준비** without an automatic send. The server ignores the request outside a result wait.

| Tier | Total | Cumulative effects |
| --- | ---: | --- |
| 1 | 1.8 s | Ron / tsumo, hand and score |
| 2 | 3.0 s | Declaration clip or fallback still, light camera shake |
| 3 | 4.0 s | 500 ms at half speed, flash and sparks |
| 4 | 5.5 s | Camera zoom, stronger shake and table dim |
| 5 | 8.0 s | Declaration then victory cut-in, viewport glow, layered sound |
| Exhaustive draw | 1.8 s | Tenpai hands and the player's exhaustive clip if available |

The win clip starts 500 ms into the presentation. The clip renderer uses the asset manifest for duration and keeps the reduced-motion still path. Scene effects use a timer watchdog when frames stop. Reduced motion keeps the result readable and preserves the overall wait. Low-spec disables sparks. The optional losing-seat clip was left out to keep the reported timings. The existing sound-off setting controls the synthesized win sounds.

## Verification

- Baseline after the decision merge: client tests 125/125, typecheck and build. The new tests reproduced the premature result panel, duplicate send, early standings and missing reconnect action before implementation.
- Final: client tests 139/139, `npm run typecheck`, `npm run build`, and server tests 58/58. Build reported the existing optional private-atlas and bundle-size warnings. Timing tests cover all five tiers, the tier-four no-frame watchdog, ordinary confirm and timeout, terminal win confirm and draw timeout, and reconnect and new-deal behavior.
- Headless Edge with WebGL and a local bot room: ran `?debug=win1` through `?debug=win5` and `?debug=draw`. All rendered and cleared. Verified Daya's ron, victory and exhaustive clips. In a separate run on the normal URL, injected the last-hand update plus `game_over` through Playwright's WebSocket route, observed the table, presentation, result and final standings in order, and observed no outgoing `next_round`.

Screenshots: [Yakuman declaration](task-7-yakuman-ron.png) · [Yakuman victory](task-7-yakuman-victory.png) · [Exhaustive draw](task-7-draw.png) · [Last-hand result before standings](task-7-last-hand-result.png)

## Open checks

Physical phone performance, subjective sound balance and a naturally played final hand were outside the browser smoke test. The terminal browser check used a deterministic update in a live room. A GIF was not captured.
