# Task 4 — table and action controls

- Added relative seat positions, rivers and calls, concealed opponents' tile counts, melds, current round data, score and clock displays, and the scrollable own hand.
- The action controls use only the supplied legal actions. The table locks after a successful send and the application guards pending and superseded views. Riichi, multiple chi or pon options, and kan choices use the exact server actions.
- The first suite failed because the table module was absent. The ten requested jsdom cases passed after implementation.
- `python tools/check.py` printed `OK` with 34 client tests passing.
