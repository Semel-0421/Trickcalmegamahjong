# UI fix part 2 report: in-game ability UI, phone layout, result overlay, accessibility

Branch `Semel-0421/ui3d-tile-faces`. Client tests 158/158, `npm run typecheck`, `npm run build` pass. `next_round` is still sent only from the result dialog's confirm callback (and the existing auto timer in `main.ts`). This change does not touch that flow.

## What
- Seat cards (`ui/hud3d.ts`): every seat has an SP bar. Mine shows value/max and "남은 N회". The ability line exposes the effect on hover and focus. Other seats get a thin bar only. Max is 100, the documented `AbilityConfig` default (`engine/src/rules.rs`). The player view does not include the rules, so the client cannot read a per-table max.
- Ability button (`ui/actions.ts`): labelled with the ability name. A player-activated ability (`임의` / `내 차례`) that is not legal is disabled with a reason: no uses left, SP below 100, otherwise "지금은 사용할 수 없습니다". Choices that need a target or a tile open a picker. A river choice is named with `tileLabel`; an effect that erases a tile (`지움`) reads "3삭 지우기". Wall-choice tiles use the offered id. The open picker is module state, so a re-render keeps it, and it closes on cancel, on a sent action, when the action is no longer legal, or when leaving the table.
- Candidate tiles are marked on the DOM river and via `TableScene.highlightTiles`.
- The ability cut-in stays at z-index 2. The result layer is z-index 40, so the banner paints under the dialog.
- Phone: in landscape the 3D stage fills `100dvh` minus safe areas. Hand faces are at least 36×50 px and the row scrolls. Under 520px tall, quick toggles sit in a "메뉴" button on the stage. Portrait shows "가로 화면으로 돌려 주세요" over the table only. Short seat cards are one line at 12px.
- Result dialog markup lives in `overlay/winScreen.ts` (`buildResultDialog`). `handOverlay` delegates to it. Sections: header (who, how), hand, yaku with han, total, score table. `role="dialog"` is unchanged. The confirm button still calls the `next` callback.
- Accessibility: canvas `aria-label` "마작 탁". The hand is a list; every tile has a name; tiles that cannot be discarded are `aria-disabled`. Seat cards are at least 12px. The sound control is labelled "효과음" in both states; pressed means on.
- Hint line sits above the hand instead of over the top seat card. Quick setting "한 번 눌러 버리기" (default off) keeps the two-step discard unless the player turns it on.

## Tests
SP and uses on seat cards; ability choice name and picker across two `tableScreen` calls; disabled reason; one-tap discard; sound label; result sections; canvas label; legal and non-legal hand tiles in the list. Existing `next_round` / last-hand tests still pass.

## Manual
Desktop, 812×375 and 390×844 screenshots were not captured in this session (no attached browser with a live table). Layout is in CSS (`orientation`, `max-height: 520px` / `480px`, `100dvh`, safe-area insets) and covered by the DOM tests above.

## Notes
- Erase wording: the catalog effect says "지움", not "지우". The button still reads "지우기" when the effect contains either.
- "한 번 눌러 버리기" was the open Part 0 item. Default stays two-step.
