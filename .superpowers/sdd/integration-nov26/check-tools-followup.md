# Browser check follow-up

- Codex owns the browser harness and match completion checks on `integration-nov26` (base `031fe88`). Cursor owns the nickname layout on `cursor-nickname-nov26` in the profiles worktree.
- The phone harness now resolves Playwright from `client/package.json`; a root invocation completed both iPhone SE orientations. In the short WebKit run the landscape view reported overlapping seat portraits, blocked controls, a slow rotation back, and low measured frame rate. This is emulator evidence. The three-second play window did not reach a real hand result in this harness.
- The 667×375 no-scroll run against a private server with `TRICKCAL_BOT_MS=0` passed all six screens through standings in both normal and fullscreen runs. This shows the standings path works with unpaced bots in that configuration; it does not establish the cause of every prior timeout or prove the full viewport matrix.
- Evidence under `scratch/`: `fast-scroll/`, `fast-scroll-fullscreen/`, `phone-recheck/`, and `phone-five-recheck/`. Keep browser screenshots and logs out of the commit.
