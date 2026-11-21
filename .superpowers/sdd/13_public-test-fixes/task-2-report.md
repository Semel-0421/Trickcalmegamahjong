# Public-test fix 2 — phone layout

Reported: the first screen could not scroll on a phone; rank and score overlapped on the table.

- Home: the narrow-screen rule fixed `.lobby` to the viewport height with `overflow: hidden`. It now has `height: auto` and a min-height, so the page scrolls. Below 560 px wide the home is one column: profile row (nickname + 사도 선택), a small hero, then full-width cards; the public-room list is inline instead of a popover.
- Table, short landscape (≤480 px tall): opponent cards size to content (max 46%), the head shrinks, the score keeps its own space, the SP bar is hidden. Checked in the browser: no rank/score overlap on any card at 844×390; `profile_overlap.py` still OK.
- Screenshots: `shots/t2-lobby-390x844-full.png`, `shots/t2-table-844x390.png`.
