# Version merge release — report

- Branch: `cursor/version-merge-release-a7f6`
- Base: `origin/main` (`ce328e8`)
- Merged: `handoff-private-tile-sync`, `Semel-0421/nov26-codex-large-work`
- Cherry-pick: `23d6ec0` (Cargo target dir in WASM build)
- Missing remotes (not in this clone): `epid-p17-bgm` (`c57188b`), `cursor-nickname-nov26` (`0c0bca1`)
- Conflicts resolved: `table-sidebar.css`, `ui/table.ts`, `ui/table.test.ts`, `tools/build_wasm.py`
- Follow-up fix: `fovWide` 34 so four-kan fit tests pass
- Check: `python tools/check.py` → OK (322 client tests)
