# Follow-up U1 — joins pre-apply the home apostle

User decision 2026-11-20: a join also applies the home apostle.

- `client/src/main.ts`: sending `join_room` sets `joining`; when the matching `joined` arrives and the saved home choice (`trickcal.apostle`) is in the catalog and the seat has no apostle yet, the client sends `choose_apostle` with it. An `error` clears the flag. No protocol or server change.
- Test: `m5.test.ts` "joining a room pre-applies the home apostle".
