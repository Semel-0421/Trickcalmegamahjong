# Task 4 report: representative abilities A

## Result
- Apostles: 슈팡, 코미, 칸나, 다야(퓨어샤인), 벨리타 in `engine/src/ability/apostles/`.
- `AbilityMods` are folded into `WinResult` in `Round::apply_score_mods` after the score and deal-in hooks.
- Score order (01 §2): replaced yaku han → dora (ability kinds added again, so a natural dora of the same kind stacks) → ability bonus han → honba han → deal-in payment reduction → `base_points`. Personality is unchanged and still runs in settlement after that.
- `WinResult` fields are unchanged, so the protocol TypeScript was not regenerated. `han` is the payment han: replaced yaku + dora (ability kinds included) + red + ura + ability bonus + honba, minus the deal-in reduction.
- `python tools/check.py`: OK

## Per apostle
- **슈팡** `on_deal_in`: closed hand has 2+ sequences → `ReducePaymentHan(2)`. Holds: pinfu+tanyao 30 fu, honba 1, payment han 1, base 240, child ron 1,000. Fewer than two sequences, and SP 50, leave han 3 / base 960 / ron 3,900.
- **코미** `on_call` when the open-call count is exactly 3 → `AddHan(2)` for her later wins. Holds: open tanyao 30 fu +2 + honba 1 = 4 han, base 1,920, child tsumo dealer 3,900 / child 2,000. A first call, and SP 40 on the third call, do not fire.
- **칸나** `on_riichi` → `ReplaceYakuHan` of both `Riichi` and `DoubleRiichi` to 4. Holds: first discard is a double riichi, plus ittsu, ippatsu and honba = 8 han 40 fu, base 40,960, child ron 163,900 plus the stick. A non-riichi win does not fire. SP 0 stays at 10 after the draw and the riichi stays 2 han.
- **다야(퓨어샤인)** `on_hand_start` on the first non-rinshan draw → `ExtraDoraKind(haku)` for her wins only. Holds: haku yaku 1 + 3 ability dora + honba 1 = 5 han 40 fu, dealer ron 30,800. Another seat's haku triplet is not her dora. SP 0 does not fire (the draw raises it to 10).
- **벨리타** `on_score`: menzen +2, or +3 when her rank is 1 (the +3 replaces +2). Holds, rank 1: haku 1 +3 + honba 1 = 5 han 40 fu, child ron 20,500. Not first: +2, han 4, ron 10,300. An open hand does not fire. SP 0 does not fire.

## Conservative edges
- 슈팡 counts the maximum number of sequences in the concealed tiles only. Open chis are not 손패. `111222333` counts as three sequences.
- Payment reduction is subtracted after honba and only from a ron (the discarder's `reduce_han`). It lowers the win's payment han before a pao split; a split where only the deal-in share drops is not specified and was not implemented. `saturating_sub` allows han 0; the example stays at 1.
- 코미's "third call" is the third open meld on the table (chi, pon, daiminkan, kakan), and only when she is the caller. Ankan is not a call. The fourth call does not fire.
- 칸나 also rewrites `DoubleRiichi` to 4, because a first-discard riichi is that yaku and the text is "this riichi counts as 4". A normal `Riichi` is rewritten the same way.
- 다야's extra dora is per her winning tiles, stacked on top of indicator dora. It does not make anyone else's white dragons dora. A rinshan draw is not the first tsumo.
- 벨리타's rank uses the same tie-break as the final standing: higher score, then the lower seat index. Equal scores make seat 0 first, so seat 1 gets +2. Ankan-only hands stay menzen.
- These examples store no personalities, so the multiplier is not applied. Tests that ron the dealer's first discard set `draws[winner] = 1` so the hand is not also renhou.

## Discarded before this task
- Uncommitted `engine/src/round/tests.rs` additions (`resonance_uses_chosen_personality`, `personality_multiplier_reaches_tsumo`) were Task 3 leftovers. The same names already exist on the settlement tests. They were discarded and are not in this commit.
