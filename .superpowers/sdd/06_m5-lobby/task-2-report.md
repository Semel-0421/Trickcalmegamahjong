# M5 Task 2 report

Implemented a public room board. Subscription sends the current list and
the apostle catalog. The lobby actor coalesces changes for 250 ms and sends
a full list newest-first, capped at 100. Delivery uses the bounded,
nonblocking session outbox.

Public rooms leave the registry's board view when they start, fill, or
close. Existing subscribers receive the resulting list on the next
debounced broadcast. Join still checks availability in the room actor.
Reserved disconnected human seats count as occupied because they cannot
be taken by another player. Private rooms remain joinable by code.

All seven new board tests failed before implementation and passed after it.
The protocol crate regenerated the TypeScript files. python tools/check.py
printed OK (42 client tests).
