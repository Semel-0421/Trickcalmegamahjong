# Task 2 report — Ban ripped icons; fan portraits only

Epid Q7 forbids cropped original face icons in the repo, the build, and attachments. This task adds a check that fails the public tree if those samples appear, and it requires every portrait-manifest entry to have fan WebP files.

## Files removed

None. Tracked `client/public/` has no `epid-eldain-icon` sample. `client/src/` does not load `asset-work/`. This worktree's `asset-work/` has mahjong tile proposals only; `asset-work/eldain-2d-sample/epid-eldain-icon-sample.png` is not present. `client/public/tiles/atlas.png` was not edited.

## Files verified

`python tools/check_epid_assets.py` checked 21 fan portraits and 21 matching poses:

- portraits: `client/public/apostles/portraits/{aya,bella,chloe,daya-pure-shine,diana-prime,epica,erpin-royal,id,joan,ner-angry,ran,rinyua,shion,sylvia,tig-hero,ui-memory,ui,uros,vivi-divine,vivi,yomi}.webp`
- poses: the same stems under `client/public/apostles/poses/`
- placeholders left in place: `client/public/art/placeholder/icon_*.png` and `cutin_*.png` (CSS still uses `icon_3.png`)

Runtime paths are unchanged: `portraitFile()` still maps `client/src/apostle-portraits.json` to `apostles/portraits/<stem>.webp` and `apostles/poses/<stem>.webp`.

## Changes

- `tools/check_epid_assets.py` — fail on `epid-eldain-icon` under `client/public`, on `asset-work` or that name in `client/src`, and on a manifest slug with no fan portrait or pose WebP.
- `tools/test_check_epid_assets.py` — temp-tree cases plus the real tree.
- `tools/check.py` — runs the unittest and the audit before the rest of the suite.
- `tools/test_check.py` — asserts the audit step stays in `build_steps()`.
- `docs/patchnotes/template-upcoming.md` — notice line: character art is fan reinterpretation, not an official asset.

## Verification

- `python -m unittest tools.test_check_epid_assets tools.test_check` — 8 passed.
- `python tools/check.py` — exit 0. Includes the new steps, cargo fmt/clippy/test, protocol wasm, client typecheck, vitest 34 files / 312 tests, and `vite build`.
