# M7 Task 3 takeover from Cursor

- Builder worktree: Semel-0421/m7-all-abilities at a391504. Orca Cursor session f0e9b053-f195-4fb7-9fc3-1a0626148c6a is stopped and its last response is "Add a payment method to continue". User reported weekly limit exhaustion. Codex takes over the existing worktree.
- Starting working tree: six modified engine source files and 21 untracked apostle modules. First compile fails on missing round wiring and non-exhaustive effects. Preserve the work and resolve each confirmed rule before committing.
- Codex Task 1–2 review 92d6ce8 is separate. Task 3 is the interrupted assignment. Tasks 4–8 remain separate plan tasks.

## Takeover decisions and remaining dependencies

- User resolved all four surfaced rule questions in this session. See the M7 Task 3 entry in docs/design/05_결정기록.md.
- Body accrual measures the before/after count at a draw or completed call. Adding a second kan representation alone does not earn a duplicate body. Pira recounts the current round when kan dora is revealed, carries prior round totals, and caps the scoring bonus at four.
- Sion still earns the original unclaimed-river milestones after calls without repeating an already awarded milestone. Ui (Memory) includes open meld tiles when measuring the dominant numbered suit. The implementation waits for a unique dominant suit on a tie.
- The same worktree resumes from Cursor's changes. Task 5 owns the remaining wall effects for Chloe, Ui (Memory), Sion, Ner (Angry), and Vivi (Holy); Task 6 owns view/prompt integration. Task 4–8 were not part of Cursor's interrupted assignment.

## Integration and final verification

- Task 3 implementation is 142c162. Task 1–2 review 92d6ce8 is integrated locally as 236bfaf. The settle.rs conflict resolution retains the Task 3 Aila immunity check and the review's responsibility-payment changes.
- With CARGO_TARGET_DIR set to D:/cargo-target/m7-all-abilities, python tools/check.py reached OK on all 11 steps. The engine passed 390 tests and the client passed 155. This includes strict Clippy, protocol export and drift checks, both WASM builds, and the production client build.
- Log: D:/cargo-target/m7-all-abilities/task3-combined-check.log. The client reported jsdom canvas warnings and deferred the optional private tile atlas URL to runtime.
- Continue with Task 4 in docs/plans/11_m7-all-abilities.md. The worktree remains on its local Builder branch.
