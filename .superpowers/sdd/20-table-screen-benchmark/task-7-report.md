# Task 7 report: default call button

Before: no explicit default marker existed. "치" yellow / "취소" grey was only the generic button styling (`#e0b44a` for calls, `#31443e` for Pass/Cancel, red for Ron/Tsumo); nothing was focused.

Changed:
- `client/src/ui/actions.ts`: after the bar is built, `markDefault` adds class `is-default` to Ron/Tsumo, else the first of Pon/Chi/Kan, else Riichi. Pass is never default and stays. Focus moves to it with `preventScroll: true` (deferred by a microtask when the table is not yet attached); skipped when a hand tile is focused or the button is disabled. Ability button untouched.
- `client/src/styles/room.css`: `.is3d .action-bar button.is-default` gets a `#ffd166` ring plus soft glow; white focus-visible outline. No new colours.
- `client/src/ui/actions.test.ts`: (a) Ron+Pass, (b) Pon+Chi+Pass, (c) Riichi+Pass assert class, focus, Pass present and not default.

Verification: `npx vitest run` 35 files / 346 tests pass (wasm built via tools/build_wasm.py). `check:no-scroll`: lobby, room-picker, table, hand-result PASS at 1280x720; the later `setup` cases crash the headless browser (environmental, not in the touched area). Capture `--steps 06`: pc captured (퐁 shows gold ring, 취소 plain); phone: no call offered within 90 s. Screenshot: `scratch/06-call-pc.png`.
