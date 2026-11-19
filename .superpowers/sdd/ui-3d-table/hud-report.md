# HUD and hand improvements from the augment-game review (2026-11-19)
Based on `docs/design/11_이능마작분석.md` and the earlier reference pass. Client tests 91/91, typecheck, build pass. Screenshots: `hud-desktop.jpg`, `hud-phone-landscape.jpg` (bot game in the browser pane).

## Changed
- My hand and draw tile are drawn 1.3x (`Slot.scale`, `MY_HAND_SCALE`; hand z 13.2). Camera pulled to (0,31,24) looking at z 6 so the larger hand fits.
- `ui/hud3d.ts` (3D mode only): four corner seat cards (wind chip, name, rank by score with ties by seat order, points, riichi mark, ability name + portrait, clock for the acting seat), dora card, hint line at the top ("내 차례 — 버릴 패를 누르세요", "쯔모 가능…", "론 가능…", "울 수 있습니다…", "다른 사람의 차례입니다"). Replaces the old center HUD box; the DOM fallback board is unchanged.
- ~~Scores shown divided by 1000~~ **Retracted** (see the correction below).
- Compact cards on short viewports (max-height 480px), ability line and dora card hidden there.
- Tests: `my hand is drawn larger…`, `seat_cards_ranked_and_in_corners`, `hint_follows_legal_actions`.

## Not done (from the review)
- Settings toggles (auto-sort, auto-win, skip calls, auto-discard), codex page, tutorial, report tab: separate features.
- Tile corner hotkey marks, drag-up to discard.

## Correction (quick-settings commit)
An earlier version of this commit divided scores by 1000 and rounded them. That was wrong: the game deliberately uses 25,000,000 start points and 1,000,000-point riichi sticks (`docs/design/01_대국규칙.md`, `09_구현규칙.md`, marked [변경]). Scores are now shown exactly as sent. The fractional values (24,991.6) I reported were a side effect of my own division, not an engine issue. The score cards and the center panel use the raw value; the panel font was reduced for the longer numbers.

## Notes
- The camera change makes the table slightly smaller than the previous pass; the trade-off is a fully visible, larger hand.
