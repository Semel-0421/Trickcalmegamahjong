# In-game table references: Mahjong Soul, Tenhou, Mahjong Ichiban-gai (2026-11-19)

Source: official App Store promo screenshots (iTunes search API, jp store; ids 1469186379, 1187938169, 1578816591). Viewed only, nothing copied into the repo. Text search found no written descriptions, so this is from the images.

## What the three have in common
1. Camera: steep (about 55-65 degrees), tight. The wall ring nearly fills the screen; there is no visible cabinet or frame. Tiles are large relative to the table.
2. My hand is the biggest element, along the bottom edge, bigger than any other tile (Soul, Ichiban-gai). Opponents' hands are thin standing strips.
3. Dark blue felt in all three (Soul navy with diagonal X lines, Ichiban-gai blue with light bars on the sides, Tenhou dark blue with faint seat marks). Ivory tiles pop against it.
4. Center: a dark, raised panel with round wind, remaining tiles, honba/riichi sticks and each seat's points facing its owner. Soul adds a glowing outline, Ichiban-gai an octagon.
5. Seat info (portrait + name) sits at the screen corners, not on the felt.
6. Rivers sit tight around the panel in 6-wide rows; walls are two high.

## What we changed from this (this commit)
- Felt much darker (deep world-tree teal) so ivory tiles contrast; background and lights toned down.
- Steeper, tighter camera (y 30, z 21, look at z 3.6, fov 34): walls fill the view, frame only at the edges.
- Center panel now shows round, remaining tiles, honba, sticks and the four scores facing their owners (`scene/panel.ts`, drawn into a texture, updated from `tableScreen`).

## Not done yet (suggested next)
- Enlarge my own hand about 1.3x (needs a `scale` on `Slot`) so it reads like the references.
- Seat portraits at the corners instead of the DOM HUD list; dealer marker and riichi sticks on the panel.
- Soul-style faint diagonal seat lines on the felt (cheap texture) and light bars along the side edges (Ichiban-gai).
- Panel points: `view.scores` arrive in thousandths (25,000,000 = 25000 points). The DOM HUD still prints the raw number; worth fixing there too.
