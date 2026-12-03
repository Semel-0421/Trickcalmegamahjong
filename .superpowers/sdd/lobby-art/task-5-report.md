# Pure All Green report

- Owner: Codex. Branch: `codex/leader-dan`. Parent: `987a67a`.
- Approved rule: a winning hand containing only 2, 3, 4, 6, or 8 souzu is Pure All Green (26 han). A green hand containing Hatsu remains All Green (13 han). The two tags are mutually exclusive. Open hands are eligible. The win presentation uses the existing T06 theme and shows the distinct yaku name.
- Verification: engine regression covers Hatsu, closed and open Pure All Green, and non-green tiles. Protocol type export, client build and 483 client tests passed. The initial client run hit a 5-second timing-test timeout while the simulation was running; the full suite passed on rerun with two workers.
- Scope: engine yaku, generated client protocol, codex and presentation, rule records. The concurrent million-game process continues under its original 29-yakuman executable and reporting schema. No deployed service was changed.
