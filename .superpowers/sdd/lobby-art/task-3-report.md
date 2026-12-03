# Leader dan progression report

- Owner: Codex. Branch: `codex/leader-dan`. Base: `c0d6e96` (development after the lobby integration).
- Added nine configured ranks above the existing leader rank. Base leader through eighth dan promote at 500pt. Promotions and demotions use the destination starting balance of 250pt in this range. Ninth dan retains normal point changes and can demote. Existing placement deltas and match eligibility continue to apply.
- Migration 6 converts legacy leader balances from 500pt upward at 250pt per promotion, up to ninth dan, retaining remaining points. Other ranks and balances below 500pt retain their existing values. Runtime rank names and the client fallback use the same kanji labels.
- Verification: server library 75 tests; client production build and 483 tests; focused progression UI rerun 7 tests after updating the highest-rank fixture. Checked threshold equality, zero-point retention, first-dan demotion, bot-match exclusion, the ninth-dan ceiling, and legacy migration in a test SQLite database.
- The existing profile and medal prototype edits in the checkout are outside this commit. Previously identified disconnect settlement, live account migration, merge, push, and deployment are pending.
