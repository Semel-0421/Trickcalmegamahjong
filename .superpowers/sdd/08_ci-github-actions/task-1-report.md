# Task 1 — Linux portability of check scripts

- Confirmed that the Builder branch contains baseline commit a324a9d.
- Resolve npm.cmd explicitly on Windows and npm on Linux. This also covers the existing dev.py caller. The check step list is unchanged.
- Reviewed build_wasm.py. Its command names already work on either platform and its paths use pathlib, so it required no edit.
- Test-first evidence: the Windows resolver case failed before the change. All three unittest cases passed after the change on Windows and Ubuntu WSL.
- Ubuntu WSL could not complete tools/check.py because cargo was missing at the first step. The full Windows check finished with OK before the commit.
