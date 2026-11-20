# Task 1 — Call-target highlight

- `client/src/scene/table3d.ts`: new exported `CALL_HIGHLIGHT` setting (outline color, light color, intensity, pulse, lift). The strong gold emissive (0.9) and white pulse (up to 1.35) are replaced by a pale yellow outline box (`setCallOutline`, built once per tile from its bounding box) plus a soft emissive tint (0.18, pulse up to 0.30). Applies to the newest discard and to river/meld tiles matching the pre-selected hand tile.
- Test: `table3d.test.ts` checks the setting stays pale yellow and soft.
- Dev tooling: `client/vite.config.ts` proxy target reads `TRICKCAL_WS` (default unchanged) so a second server can run beside the user's.
- Screenshots: `shots/t1-*` (made with `shots.py`; server on 8797, Vite on 5191).
- Note: in portrait 390×844 the table shows the existing "가로 화면으로 돌려 주세요" gate, so portrait table shots show the gate.
