# Task 10 — Apostle picker on home

- `client/src/ui/lobby.ts`: a "사도 선택" button (`[data-home-apostle]`) sits directly under the nickname input in the top-left profile. It opens `dialog.apostle-dialog` with the existing picker and a sticky footer with 확인 and 닫기. 확인 confirms the highlighted apostle (or asks to pick one first); 닫기 / Escape close without change. The picker's own confirm button is hidden inside this popup, and its bottom sheet is static there so it never covers the footer.
- `client/src/apostleChoice.ts`: the choice is saved in localStorage (`trickcal.apostle`) and the home avatar and button label ("사도: 요미") update.
- Pre-applied: 방 만들기 sends `apostle: <choice>`; the bot-game button becomes "<이름>로 시작" and starts at once with that apostle, skipping the picker. With no home choice the old flow (picker first) is unchanged.
- Tests: `lobby.test.ts home_apostle_button_picks_and_preapplies`; browser check `home_apostle.py` at 1920×1080, 1366×768, 390×844 (button under the field, 확인/닫기 visible, practice table starts with the chosen apostle). Screenshots `shots/t10-*`.
- Narrow screens: the nickname row wraps so the button stays under the field.
- Question: in a room someone joins (not creates), the joiner still picks in the waiting room; the home choice is not sent for joins because `join_room` has no apostle field. Should joins pre-apply it too (would need a `choose_apostle` right after joining)?
