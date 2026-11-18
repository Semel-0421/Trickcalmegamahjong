# M5 Task 1 report

Status: blocked on design during preflight.

## Fourth human cannot choose before the room locks

The M5 plan and the decision record lock apostle choices as soon as the
fourth human takes a seat. Starting requires all human seats to have an
apostle. Task 1 adds a separate ChooseApostle message and leaves JoinRoom
with a room code and nickname. Task 3 places the picker in the room, after
joining. The current server also routes room commands only after the session
has joined (server/src/rooms.rs).

Following those requirements in order, the fourth human joins with no
apostle and every subsequent ChooseApostle returns Locked. StartGame then
returns ApostleMissing. This also occurs when the first three people have
completed their selections.

Decision needed: how should the fourth human submit the apostle and any
required resonance personality before the selection lock? Please specify
the intended join/lock sequence in the plan so Task 1 can test it first.

## Quick-play flow needs the same start policy clarified

Task 3 keeps the existing “Play with bots immediately” button and makes its
room private. The existing client sends StartGame immediately after Joined
(client/src/main.ts), before the host can use the room picker. Under the new
requirement the server would return ApostleMissing. Please specify when the
practice host chooses an apostle and whether to start automatically after
that selection.

## Verification and delivery

HEAD is 81a87aa and the required ancestry check passed. Reviewed AGENTS.md,
the English M5 plan, the Korean decisions section, the M3 and M4 plans, and
the generated client protocol. Stopped before writing tests or implementing
a design assumption. No project check, browser run, commit, or push was
performed. Tasks 2–4 remain pending.

## Planner revision at 6feb568

Fast-forwarded from 81a87aa to 6feb568. The two findings above are resolved:
choices lock on successful start, and quick play collects a valid choice
before creating the private room.

## Remaining decision: reserved seat disconnected before selecting

The current M3 room changes an occupied seat to Disconnected when its socket
closes. It retains the seat and token, refuses a new player in that seat,
and restores it to Human on reconnect. Existing start behavior fills only
Empty seats with Bot, but bots also act for Disconnected seats.

Reproduction from the documented flows: the host chooses an apostle, a guest
joins and disconnects before choosing, then the host presses Start. The
revised plan says all human seats must have a choice and bots receive random
choices, but gives no start policy for a reserved, reconnectable seat with
no choice. If start requires the guest's choice, the remaining players need
the guest to reconnect because there is no seat removal flow. If start
proceeds, the server must assign an apostle to that reserved seat before
lock and the returning guest inherits it.

Decision needed: should the server return ApostleMissing until the
disconnected guest reconnects and chooses, or assign a random apostle to the
reserved seat and allow start? The answer also determines when the host's
Start button is enabled.

Stopped at Task 1 before tests or code changes. No task commit, check, push,
or browser run.

## Planner revision at a37de8a and implementation

Fast-forwarded to a37de8a. A disconnected seat keeps an existing choice.
If it has no choice, it receives a random catalog entry at start and keeps
it on reconnect. Connected humans still need a valid choice. Closing a
socket does not free its reserved seat. Selecting a normal apostle replaces
any previous resonance personality with the catalog personality. Invalid
choices leave the prior choice intact. A missing public flag defaults to
private for older clients.

The first server run produced 14 expected failures and 19 passes. The next
run passed all 14 new tests. The existing reconnect wall-history test was
updated to expect the catalog between the current room and wall history.
Protocol bindings were regenerated with the protocol export test.

Final Task 1 verification: cargo test -p server passed (47 tests).
python tools/check.py printed OK (42 client tests). The M4 quick-play
button needs the Task 3 picker before it can meet the new start check.
