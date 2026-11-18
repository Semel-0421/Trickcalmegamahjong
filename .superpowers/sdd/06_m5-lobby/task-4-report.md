# M5 Task 4 report

Added the plan's full Korean unofficial fan-game notice as a native modal.
Confirming closes it and stores acceptance under trickcal.notice.v1.
When localStorage reads or writes throw, the dialog still opens and
confirmation still closes it. The footer notice remains visible in the app.

## Real browser run

Ran python tools/dev.py with Chrome 157.0.8103.79 and Edge 157.0.4341.60
in separate fresh headless browser contexts. The existing M4 development
servers occupied 5173 and 8787. Vite selected 5174. For this run only,
the M5 server bound to 18787 and the local Vite proxy targeted that port.
Restored the original Vite configuration byte-for-byte after the run.

- Both contexts displayed the first-visit notice. Confirming closed it.
  Chrome reload retained acceptance and did not reopen the notice.
- Chrome created public east-only room J46RHP. Edge saw the host nickname,
  east-only length, and 1/4, then joined through the board. A second Edge
  tab observed 2/4 and then removal of that row when play started.
- Start was disabled before choices were complete. Chrome chose Chloe and
  Edge chose Ouros. Ouros's confirmation stayed disabled until Edge chose
  Cool. Both waiting rooms showed both choices and both ability cards.
- Both browsers received a locked Room and Started, entered the table,
  and showed all four portraits. Both opened and inspected the four
  ability cards. The two bots drew Momo (Cheerful) and Sparrot (Pure).
- Edge at 375 px had a 375 px document width in the room and at the
  table. The hand scroller was 362 px wide with 480 px of content, and
  scrolling it horizontally changed its scroll position.
- Played one round with 38 legal UI clicks across the two browsers. Both
  showed the same bot tsumo result and clicked Next. Elapsed time was
  66.2 seconds. Browser console and page error collections were empty.

This browser run covered one round with two humans, not a full match
or a four-human table. Storage failures were exercised in automated tests.
All three new modal tests first failed on the previous implementation and
passed after the change. The original footer notice test remains present.

Final verification: python tools/check.py printed OK (55 client tests).
