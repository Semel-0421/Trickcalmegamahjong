# Task 9 — First-visit nickname

- `client/src/nickname.ts`: `trickcal.nickname` in localStorage; `validNickname` uses the lobby/server rule (1–12 chars, no control chars); storage failures are ignored.
- `client/src/ui/nickname-modal.ts`: modal `dialog.nickname-modal` with one field and 확인. 확인 stays disabled until the name is valid; Escape/cancel is blocked. On submit the name is saved and filled into the lobby field.
- `client/src/ui/notice-modal.ts`: `showNoticeModal(after)` runs `after` when the notice closes, or at once if it was accepted before. `main.ts` chains the nickname modal there, starts with the saved name, and also saves the name whenever a room is created or joined.
- Tests: `nickname-modal.test.ts` (rule, blocking, saving, reuse); `notice.test.ts` now checks the nickname modal opens right after the notice.
- Browser check: `first_visit.py` at 1920×1080, 1366×768, 390×844 — Escape does not close it, the name is saved, and after reload no modal shows and the lobby field has the name. Screenshots `shots/t9-*`.
- Also fixed here (from task 5): on narrow screens the two switches shared one grid cell and the timer segments overflowed; segments now wrap and the second switch gets its own row. The portrait home layout stays tall and narrow, as it was before this plan.
