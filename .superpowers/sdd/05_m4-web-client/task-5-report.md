# Task 5 — hand and game results

- The first suite failed to import the missing result module.
- The hand overlay uses settled transfers and scores from the outcome, displays the revealed hands and indicators, and labels every generated yaku variant. Acknowledgement sends `NextRound` and dismisses the overlay. A new deal clears it automatically.
- Final standings show server scores and placement points, the rules' uma, leftover deposits, seed, and wall verification status. Returning to the lobby clears the reconnect session and starts a fresh connection.
- `python tools/check.py` printed `OK` with 40 client tests passing, including all six result screen tests.
