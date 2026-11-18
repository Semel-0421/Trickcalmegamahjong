# Task 6 report: disconnect and reconnect

- Room watches each seated connection for session shutdown or receiver closure, serializes the notification with game commands, and checks the exact outbox identity before accepting commands or applying a close.
- The disconnected seat is marked and broadcast, stops using a human clock, and uses the standard bot. The all-disconnected deadline is two minutes and clears when a human returns.
- Reconnect validates the room token, replaces the old transport, broadcasts Room, and sends a current seat-filtered Update. The actor completes bot actions before handling the next command.
- RED then GREEN: reconnect_restores_control_and_view (including bot takeover and no stale opening draw) and all_disconnected_closes_room. wrong_token_rejected also passes; its rejection was already present. The deterministic mid-response-window fixture confirms that the returning player does not get the response the bot already submitted.
- Updated the lobby test to keep the joined connections alive during its membership assertions.
- Full gate: python tools/check.py printed OK before commit.
