# Codex review of M7 Tasks 1–2

- Base snapshot: `a391504` from `Semel-0421/m7-all-abilities`. Codex works on `Semel-0421/m7-task12-review`. Cursor independently owns Task 3 in the original worktree, session `f0e9b053-f195-4fb7-9fc3-1a0626148c6a`. Orca accepted the handoff and Cursor confirmed its scope.
- The original snapshot passed format and stopped at strict Clippy with 9 diagnostics. The targeted cleanup uses let chains, standard collection and integer predicates, and the repo's existing narrow lint exemption for the settlement signature. Original output: `D:/Trickcal-CargoTargets/m7-task12-review/baseline-check.log`.
- B13 charges the next win's payers in their existing payment ratio. Pure responsibility-payment ron had no ordinary amount, so the stored award was zero and the round cleared the stored amount anyway. The regression reported `[0, 0, 0, 0]` instead of `[0, 1000, -500, -500]` for a split responsibility ron. Include pre-personality responsibility amounts in the weights for the stored payment. Preserve the existing exact-sum remainder rule and the existing personality treatment of the stored amount. Failing-test output: `D:/Trickcal-CargoTargets/m7-task12-review/responsibility-red.log`.
- Neti's existing test changed the first indicator. The updated test reveals the next retained kan indicator using the round's actual reveal path and asserts that both the previously counted discard and the newly eligible discard count. Sari and Rebi's confirmed boundary tests are kept.
- Ner uses the four triplet yaku enumerated by the confirmed A10 list. Cursor's question about extending the list remains recorded in its Task 2 report.
- Verification command: `python tools/check.py`, with `CARGO_TARGET_DIR=D:/Trickcal-CargoTargets/m7-task12-review` and an ignored `target` junction for the WASM build. Final log: `D:/Trickcal-CargoTargets/m7-task12-review/check.log`.
- Keep Task 3 implementation separate. Carry the Codex review commit onto the Builder branch after Task 3 reaches a safe checkpoint, then rerun gates. This review is by Codex.

## Final verification

- `python tools/check.py` exited 0 and printed `OK`. All 11 steps completed, including Clippy, workspace tests, protocol drift check, both WASM builds, and the web build. Engine library: 367 passed, including both regression cases. Client: 155 passed.
- Source edits: `engine/src/settle.rs`, `engine/src/round.rs`, `engine/src/round/bundle1_tests.rs`, and `engine/src/round/bundle2_tests.rs`. No client or design files changed. The review result is local. Task 3, actual browser play, and the M7 Task 8 all-apostle run are outside this snapshot's verification.
