# Task 4 — Enlarge the phone table again

Base: `bf98a87` on `codex/opening-ui-research`.

- The compact landscape camera moves from 45° to 40° effective FOV, increasing projected width by about 14%. Desktop framing, tile positions, and the seat-relative meld rules retain their existing values.
- The short landscape emote control moves below the dora display so a four-meld row across the table clears it. The phone ability control sits to the outer left of the player's portrait, clearing the left-side melds. The ability control retains a minimum 44×44 CSS px area.

## Verification

- Production build, scoped spelling and 214 focused client tests passed.
- A paired WebKit bot round reproduced the previous camera and narrow-screen control positions for the baseline. The minimum projected discard width rose from 10.9 to 12.4 CSS px at 568×320 and from 12.8 to 14.6 at 667×375. Both captures kept 14 hand tiles; the sampled live call prompt with two buttons did not cover a river or meld.
- Chromium rendered the crowded fixture with 72 river tiles and 24 meld tiles, including four groups across, at 568×320, 667×375 and 812×375. There was no observed clipping or overlap with the measured HUD controls. The emote picker opened and the ability button center remained reachable at all three sizes.
- The comparison and raw evidence are in `D:/Trickcalmegamahjong/asset-work/ui-table-mobile-zoom-20261212/`. The browser checks used emulation; physical handsets were outside the run.
