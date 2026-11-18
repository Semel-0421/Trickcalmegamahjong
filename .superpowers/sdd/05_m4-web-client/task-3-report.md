# Task 3 — lobby and room

- Added Korean lobby forms, six-character uppercase room codes, copy-code feedback, room seats, host controls, and the shared notice and engine version footer.
- Wired server messages into the reducer and rendered the lobby or room from the resulting state. Wall messages are processed in receive order while Web Crypto verifies reveals.
- The initial suite failed to import the missing UI. The form submission tests mount their elements because jsdom does not submit detached forms.
- `python tools/check.py` printed `OK` with 24 client tests passing.
