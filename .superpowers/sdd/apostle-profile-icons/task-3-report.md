# Task 3 report — Merge master into the apostle profile branch

- Resolved the table, picker, stylesheet, and test conflicts. Kept the 3D Task 6 cut-ins and debug triggers (`?debug=cutin`, `?debug=win1` through `?debug=win5`, and `?debug=draw`), the Task 7 win/draw and next-round flow, and the branch's portraits, profile motion, and playable-roster filter.
- Routed the ability announcement through the Director's overlay `cutIn` using the apostle and ability name from the event. Removed the separate table banner. The cut-in uses its normal clip or fallback timing up to the three-second event deadline, including time spent in the queue. The acting seat's highlight and tag keep their three-second expiry across rerenders.
