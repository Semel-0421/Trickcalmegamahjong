# Playtest Feedback Round 2 Plan

Korean: [12_ui-feedback-round2.ko.md](12_ui-feedback-round2.ko.md). **Builder: Codex** (Orca worktree `ui-feedback-2`). Reports: `.superpowers/sdd/12_ui-feedback-round2/task-N-report.md`.

**Prerequisite:** `Semel-0421/ui-integration-merge` (Codex, `2c2c59c`) reviewed and merged into master first. It touches the same client files.

## Global Constraints

- Do not change rules. The only engine/server changes allowed are room settings for Task 4 (timer) and Task 5 (local yakuman).
- Never commit `client/assets-private/` or the Hungeul font. For Tasks 6–7 commit only the atlas build script; generated art stays in the private folder.
- One commit per task, with screenshots at 1920×1080, 1366×768 and portrait mobile 390×844 in the report.
- `python tools/check.py` must print OK.

## Tasks

1. **Call-target highlight:** replace the strong glow with a pale yellow outline and soft light. It must contrast with the table felt, keep the tile face readable and be controlled by one setting.
2. **Seat winds and riichi:**
   - Each profile shows 東南西北 large, with the dealer in a distinct color.
   - A riichi badge appears next to the declarer's profile.
   - The riichi stick sits on the declarer's edge of the center score panel, like the per-seat stick slots on automatic tables.
3. **Profile size and position:** profiles scale with the viewport and hug the corners. A test asserts their rectangles overlap no hand, river or meld at 1366×768 and portrait mobile.
4. **Timer options:**
   - Room creation offers base time 30, 60 or 300 s and a per-turn bonus of +5, +10 or +15 s. Default is 30+10.
   - A 1.5 s animation gap runs between turns and does not consume time.
   - The server `TimerConfig` follows the room setting, bot games included.
5. **Local yakuman toggle:** one switch at room creation turns all 11 local yakuman on or off. It defaults to on, maps to `LocalYakumanSet` and shows in the room info.
6. **Corner numbers:** man, pin and sou tiles get a small Arabic numeral 1–9 in the top-left corner, legible at the small tile size.
7. **Honor tiles:** 東南西北 glyphs are stretched slightly taller to match the original reference, on a lighter background.
8. **Riichi effect:** on riichi the stick moves to the center panel, then a light burst plays for 1 s. The burst is reduced in low-spec mode.
9. **First-visit nickname:** right after the notice closes, a modal nickname prompt appears. It cannot be dismissed without a valid name, and the saved name is reused on later visits.
10. **Apostle picker on home:**
    - A "사도 선택" button sits directly under the top-left nickname field and opens the apostle popup.
    - The popup has 확인 and 닫기 at the bottom.
    - The chosen apostle is pre-applied to room creation and bot games.

Groups that touch disjoint files: table 1, 2, 3 and 8; home 9 and 10; room settings 4 and 5; tile art 6 and 7.
