# Out-of-scope UI audit items
- Builder: Cursor
- Model / effort: inherit, low
- Branch: handoff-private-tile-sync (`D:/Trickcalmegamahjong`)
- May touch: `client/src/style.css`
- Must not touch: plan 18 files other than `style.css` rules named here (`table.ts`, `table-sidebar.css`, seat placement, 44px targets, footer padding). Do not revert the rest of the `--clay-*` block.
- Design refs: `DESIGN.md` (button press moves down 3px; focus ring stays), `docs/plans/18_ui-audit-fixes.md`

**Status:** Complete (apostle left bar removed, clay easing, `.home-create` contrast — present in `style.css`).

## Goal

Close the three items plan 18 left out: the apostle-card side stripe, the bounce easing, and the lobby heading that actually fails contrast.

## What is not a defect

The detector’s 1.0:1 hits on `section.home-practice > h2` and `section.home-board > h2` are sampler errors. Those headings are `#fff` on `#2f7a52` / `#2f5f8f`. Do not recolor them.

## Tasks

### Task 1: Drop the side stripe on apostle cards

`style.css` line 110 sets `border-left: 4px solid var(--green)` on `.apostle-grid button`, and line 372 repeats `border-left-width: 4px`.

- Remove both declarations.
- Keep the existing full border, paper background, and ink text so the card still separates from the picker.
- Do not add a new accent bar.

### Task 2: Replace bounce easing

`--clay-transition` (line 57) uses `cubic-bezier(.34, 1.56, .64, 1)`, which overshoots. The committed press is already `button:active { transform: translateY(3px) }` with `ease-in` and must stay a 3px downward press.

- Change only the cubic-bezier in `--clay-transition` to `cubic-bezier(.22, 1, .36, 1)`.
- Leave duration, shadow, and the 3px press rule as they are.
- `@media (prefers-reduced-motion: reduce)` already sets `button { transition: none }`. Do not remove it.

### Task 3: Make the create-room heading meet 4.5:1

`.home-create` is `linear-gradient(135deg, #b06a1c, #8f5212)` with `color: #fff` from `.home-card`. White on `#b06a1c` is about 4.3:1.

- Darken only the lighter stop to `#8a4e10`. Leave the darker stop `#8f5212`.
- Do not change practice, join, or public-room gradients.
- Check the heading and the white label text on that card still read on both stops.

## Done when

- No `border-left: 4px` on `.apostle-grid button`.
- `--clay-transition` has no `1.56` control point.
- `.home-create` lighter stop is `#8a4e10`.
- `cd client && npm run check:no-scroll` passes.
- One path-scoped commit. Do not push. Do not start plan 18’s tasks in this commit.
