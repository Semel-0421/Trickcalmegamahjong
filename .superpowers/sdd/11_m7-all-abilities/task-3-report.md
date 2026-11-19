# Task 3 report: resources, persistent state and ability control

Codex resumed Cursor's interrupted working tree from a391504. The takeover and initial compile failure are recorded in task-3-handoff.md.

- Connected SP changes and transfers, once-only nullification, immunity and debuff clearing. Ability uses consume SP and the relevant limit before checking a pending nullification. Hidden riichi scores as riichi without ippatsu or ura and follows the riichi discard and kan restrictions. Posher refunds the paid deposit when her effect succeeds.
- Added independent copied-use state for Shuro, with active and reactive execution in the copier's context. Wall and odds types are excluded. The copied state clears between rounds.
- Connected resource accrual and score/history hooks, including Anette's private nomination and next-win bonus, Ner (Angry)'s next-hand target memory, and Rebi (Graduation)'s previous-win count. Nomination is available on the first eligible turn alongside regular actions so the existing timeout can advance the game.
- Implemented the four user-confirmed resource rules. For the Pira dora history, ended rounds carry the finalized capped count and the current round retains draw identities for recounts. Body/wall and private-display work is split according to Tasks 5–6.
- See bundle3_tests.rs for targeted regressions covering these effects and their negative conditions. Start commit: a391504. The commit containing this report is the Task 3 checkpoint. No push or master merge.

## Verification

- Engine test command: cargo test -p engine --lib, with the workspace's isolated D:/cargo-target/m7-all-abilities target. See task3-engine.log in that directory.
- The sibling Codex review commit 92d6ce8 addresses the prior Task 2 Clippy failures and responsibility-payment regression. The combined full gate is recorded after the review commit is carried onto this branch.
- Engine result before integration: 389 passed, 0 failed.
