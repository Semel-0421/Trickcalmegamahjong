# Task 6 report: 10,000-game run and report

- Ran with the final standard profile (after `tune(bot)`): 10,000 hanchan (seed 1, 16 threads, release) in 89.9 s: 0 errors; 2,000 tonpuu in 8.8 s: 0 errors. Wall uniformity p = 0.7240.
- No errors, so no `fix(...)` commits and no regression seeds. (The earlier 10,000-game run with the pre-tune profile also had 0 errors.)
- Report: `docs/reports/m2-sim.ko.md` (commands, run time, errors, p-value, rates, deal-ins, ranks, han summary, top-15 yaku, yakuman, max han + seed, sweep table, "봇 수준의 한계"); linked in the README docs table.
- Honest finding: standard does not beat weak beyond noise; `standard_beats_weak` is `#[ignore]`d with a comment (see task 5 report).
