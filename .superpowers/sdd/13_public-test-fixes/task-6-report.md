# Public-test fix 6 — tenpai hints

Requested: show waits when tenpai (also after calling), and riichi support showing which discard makes the hand tenpai.

- `engine-wasm`: new `hand_waits(tiles, meld_count)` wraps `engine::hand::waits`; empty unless the closed part has `13 - 3*melds` tiles. Rust test `waits_for_a_simple_tenpai`.
- `client/src/ui/hints.ts`:
  - `currentWaits`: waits of my 13-tile hand, each with unseen copies (4 minus own hand, rivers, melds, dora indicators).
  - `waitHint`: a blue "대기" button at the right end of the hand row; it opens a panel of wait tiles with the count left (0 = greyed). Works with open melds too.
  - `tenpaiDiscards`: when I hold 14 tiles, every tile whose discard leaves tenpai gets a small blue dot (`.tenpai-discard`, title "버리면 텐파이").
- `table.ts` passes these into the 3D hand; the wasm call is wrapped so tests that stub the module still render.
- Not done: the fixed/possible yaku and total han in the hint panel (needs a yaku preview API in the engine); left for the next plan.
- Tests: `hints.test.ts` (3).
