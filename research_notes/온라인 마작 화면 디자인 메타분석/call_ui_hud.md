# Call/Action UI, Timers and HUD aids in online riichi clients

Note: search tooling returned little primary UI documentation; most key questions remain gaps. Only verified items are listed.

## Button placement, size, order, colors; chi multi-option selection; call window; fake delay

### Takeaway
Only weak evidence found: Tenhou's clickable options sit near the bottom of the screen and its buttons are Riichi/Chii/Pon/Kan/Ron/Tsumo. No sourced data on size, colors, chi-selection UI, call-window length or fake delay for any client.

### Cited Findings
- Tenhou: call buttons are Riichi, Chii, Pon, Kan, Ron, Tsumo; "most clickable options are near the bottom of the screen"; center square shows round/seat winds, riichi sticks/honba, tiles left, names — [riichi.wiki Tenhou.net](https://riichi.wiki/Tenhou.net)
- A (non-riichi-specific, unclear game) client shows an auto-ignore timer beside an Ignore button after each discard; table leader sets 4/6/8/10s or Off; a Pause button sits next to the timer. Game not clearly identified, do not attribute to a specific client — [ilovemahj KB](https://ilovemahj.com/kb/67000399808)
- Mahjong Soul in-game button text/UI is not described on riichi.wiki — [riichi.wiki Mahjong Soul](https://riichi.wiki/Mahjong_Soul)

### Inferences
- Bottom-of-screen action row (Tenhou) is the only placement evidence; others need screenshots/UI-library check (e.g. uibowl) which was not done.

### Gaps
- Button sizes, colors, ordering, chi-combo picker, call window duration, fake-delay (疑似待ち時間) for Soul/Riichi City/Tenhou/MJ/MFC: not found.

## Turn time limits and timer display

### Takeaway
Riichi City and Mahjong Soul friendly rooms offer "base+bonus" presets 3+5, 5+10, 5+20, 60+0, 300+0 seconds. Ranked defaults not verified.

### Cited Findings
- Mahjong Soul friendly match thinking-time options: 3+5s, 5+10s, 5+20s, 60+0s, 300+0s (first number presumably base, second bank/extra; page does not define) — [riichi.wiki Mahjong Soul](https://riichi.wiki/Mahjong_Soul)
- Riichi City friendly-match Action Time options: 3+5s, 5+10s, 5+20s, 60+0s, 300+0s — [riichi.wiki Riichi City](https://riichi.wiki/Riichi_City)
- A tournament on Mahjong Soul-style ruleset lists "長考時間 5+20秒" (tournament setting, not ranked rule) — [Game8/search snippet, not fetched](https://game8.jp/jantama)
- A guide claims Soul default timer is 5s for regular discards, 10s for riichi/kan decisions, warning at 2s left; unverified secondary source, conflicts with the 5+20 style presets — [Mastering Mahjong via search snippet](https://mastering-mahjong.pages.dev/learn/riichi/platforms/mahjong-soul) (fetched page did NOT contain this)

### Inferences
- 5+20 appears to be an industry-common preset (Soul, Riichi City); display style unknown.

### Gaps
- Tenhou time rules (commonly 5s + bonus), MJ, MFC timers, and visual timer display: not found.

## Auto toggles (auto-win, no-call, auto-discard, auto-sort) and locations

### Takeaway
No source found for any client's auto toggles.

### Cited Findings
- Riichi City App Store text lists beginner features including win hints, discard suggestions, auto hints, auto point calculation (summarized via search; official listing) — [App Store Riichi City](https://apps.apple.com/jp/app/id1578816591)
- Board Game Arena bug tracker notes auto-pass/auto-discard exist but auto tsumo/ron was not implemented at that time (not a riichi-focused client) — [BGA bug 49178](https://da.boardgamearena.com/bug?id=49178)

### Inferences
- None safe.

### Gaps
- 自動和了 / 鳴きなし / ツモ切り / 自動理牌 locations and defaults for Soul, Riichi City, Tenhou, MJ, MFC: not found (Japanese searches returned unrelated pages).

## HUD assists (waits, furiten, shanten, points, discard suggestions, danger markers)

### Takeaway
Mahjong Soul friendly/ranked low rooms highlight dora and show waits+remaining counts on discard selection when tenpai; assist can be disabled in friendly/tournament, and is off in the top room (Throne). SEGA NET MJ officially advertises waits, shanten, safe tiles and efficiency candidates.

### Cited Findings
- Mahjong Soul: dora tiles in hand highlighted; when tenpai, discard selection shows waiting tile types and remaining counts; host may disable assist in friendly/tournament; not active in 王座の間 — [Wikipedia ja 雀魂](https://ja.wikipedia.org/wiki/雀魂)
- Mahjong Soul friendly: in-game hints on by default, disabled in Throne Room; "show all hands" option default off — [riichi.wiki Mahjong Soul](https://riichi.wiki/Mahjong_Soul)
- Riichi City: Star and Moon rooms have assist features active (Sun/Galaxy not stated as active) — [Riichi City ranked guide](https://sites.google.com/view/howtoriichicity/home/game-modes/ranked-match)
- Riichi City: "Advanced Assistance" unlocks at 7,000 charge points (function not described) — [riichi.wiki Riichi City](https://riichi.wiki/Riichi_City)
- SEGA NET Mahjong MJ official description: tenpai discards, shanten count, waits, safe tiles, discard candidates that approach tenpai; operation panel always visible since v10.6.0; replay shows turn counter and wall — [App Store MJ](https://apps.apple.com/JP/app/id666206963)

### Inferences
- Tiered assist (on in low rooms, off in top rooms) is a common pattern between Soul and Riichi City.

### Gaps
- Furiten warning, point calculation display, danger markers for Soul/Tenhou/MFC; MFC and Tenhou assists: not found.
