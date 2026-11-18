# HUD and hand improvements from the augment-game review (2026-11-19)
Based on `docs/design/11_이능마작분석.md` and the earlier reference pass. Client tests 91/91, typecheck, build pass. Screenshots: `hud-desktop.jpg`, `hud-phone-landscape.jpg` (bot game in the browser pane).

## Changed
- My hand and draw tile are drawn 1.3x (`Slot.scale`, `MY_HAND_SCALE`; hand z 13.2). Camera pulled to (0,31,24) looking at z 6 so the larger hand fits.
- `ui/hud3d.ts` (3D mode only): four corner seat cards (wind chip, name, rank by score with ties by seat order, points, riichi mark, ability name + portrait, clock for the acting seat), dora card, hint line at the top ("내 차례 — 버릴 패를 누르세요", "쯔모 가능…", "론 가능…", "울 수 있습니다…", "다른 사람의 차례입니다"). Replaces the old center HUD box; the DOM fallback board is unchanged.
- Scores are shown as whole points: `view.scores` are in thousandths (25,000 points = 25_000_000). The DOM fallback list now divides too (it printed 25,000,000 before).
- Compact cards on short viewports (max-height 480px), ability line and dora card hidden there.
- Tests: `my hand is drawn larger…`, `seat_cards_ranked_and_in_corners`, `hint_follows_legal_actions`.

## Not done (from the review)
- Settings toggles (auto-sort, auto-win, skip calls, auto-discard), codex page, tutorial, report tab: separate features.
- Tile corner hotkey marks, drag-up to discard.

## Notes
- Scores seen in the bot game were not multiples of 100 before rounding (e.g. 24,991.6). After rounding all four sum to 100,000. This looks like an engine/bot-ability quirk, not a UI issue; worth a look by the planner (rounding hides it).
- The camera change makes the table slightly smaller than the previous pass; the trade-off is a fully visible, larger hand.
