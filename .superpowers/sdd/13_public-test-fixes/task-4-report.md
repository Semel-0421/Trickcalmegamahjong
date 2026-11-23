# Public-test fix 4 — result screen too fast

Reported: the hand result moved on too fast to see the yaku and han.

- `client/src/main.ts`: the result stays for `RESULT_READ_MS = 15_000` (was 4 s) before readying by itself; the 확인 button still readies at once. The server's own 30 s result deadline is unchanged, so a slow player still cannot stall others longer than before.
- `roundFlow.test.ts` timings updated (15 s).
