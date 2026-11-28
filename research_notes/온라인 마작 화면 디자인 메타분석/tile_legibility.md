# Tile art and legibility in online mahjong clients (2020-2026)

NOTE: Web search returned very little primary data on Mahjong Soul, Riichi City, Tenhou, SEGA MJ, MFC, Tencent. Most solid findings are FFXIV Doman Mahjong plus generic tile-set design lessons. Coverage is thin; treat as partial.

## Tile face style, indices, red-five, honors, backs, skins

### Takeaway
Little verifiable per-client data was found. Skins are cosmetic and changed via menus (Mahjong Soul dormitory, Riichi City Bag). FFXIV's stylized Doman set is the one documented case where themed numerals hurt readability.

### Cited Findings
- Riichi City: the Bag menu is where players set tile faces, tile backs, BGM, riichi sticks (confirms separate face/back skins) — [How to Find Your Way Around Riichi City](https://sites.google.com/view/howtoriichicity)
- Mahjong Soul: tile appearance ("麻雀牌") is changed via the dormitory (寮舎) decorations; the default is a yellow tile; others come from gacha, faith exchange or missions (non-official guide) — [game8](https://game8.jp/jantama/637825)
- FFXIV Doman Mahjong: three sets (default, Doman themed, Classic). Doman set uses stylized numerals for manzu, Namazu for pinzu, Sabotender for souzu; reviewer found the numerals hard to read for those unfamiliar with Chinese numerals — [reki.wtf](https://reki.wtf/blog/2021/06-10-a-look-at-doman-mahjong-in-final-fantasy-xiv-online)
- Red fives are a Japanese-set feature (first red 5 pin in the 1970s); gold fives are optional house tiles — [Wikipedia Mahjong tiles](https://en.wikipedia.com/wiki/Mahjong_tile)
- Generic tile-set design lessons (Playdate solitaire devlog, not a mahjong client): high contrast, unique silhouettes per symbol, bold symbols most readable, keep a corner pattern visible when tiles overlap — [Sparrow Solitaire devlog](https://vogelscript.itch.io/sparrow-solitaire/devlog/407578/the-art-of-designing-tile-sets)
- Non-riichi app (iLoveMahj) offers a "Large Print" style for small devices/legibility using number + suit symbol, vs "Classic" default — [iLoveMahj KB](https://ilovemahj.com/kb/67000193846)

### Inferences
- Separating face skin from back skin is the industry pattern (Riichi City).
- Corner/large-print variant is a proven accessibility option in adjacent mahjong apps.

### Gaps
- No sourced data on Mahjong Soul/Riichi City default face style, Arabic-numeral options, honor tile rendering, red-five marking, back colors, or Tencent/SEGA/MFC/Tenhou tile art. Searches returned nothing.

## Readability aids (highlight, dora, calls, riichi, tsumogiri, size)

### Takeaway
Best-documented aids are from FFXIV (tsumogiri grey, called-tile reddening, danger markers, tile-name hover). Other clients undocumented in found sources.

### Cited Findings
- FFXIV since patch 5.4: called tile is reddened and leaves a ghost tile (previously greyed); grey tiles now indicate tsumogiri discards — [reki.wtf](https://reki.wtf/blog/2021/06-10-a-look-at-doman-mahjong-in-final-fantasy-xiv-online)
- FFXIV: dangerous-tile marker highlights risky tiles red/orange; tile-name option shows names only on own hand, own turn, on hover; default top-right shows the dora itself, "Traditional" option shows the indicator tile; info spread across screen, no manual tile sorting — [reki.wtf](https://reki.wtf/blog/2021/06-10-a-look-at-doman-mahjong-in-final-fantasy-xiv-online)
- FFXIV launch post: markers flag high-risk discards; highlighted tile shows its name — [Mahjong Madness (FFXIV)](https://na.finalfantasyxiv.com/blog/002618.html) (via search summary, not fetched)
- Tenhou mobile review: tile enlargement option and calm simple screen noted — [app-liv review](https://app-liv.jp/4166919/) (via search summary, not fetched)
- Tenhou/Mahjong Soul: a commenter says tsumogiri/hand-discard information is shown only in replay (BGA bug thread; weak, second-hand) — [BGA #46537](https://it.boardgamearena.com/bug?id=46537)
- Mahjong Soul phone complaint is mis-taps when discarding (aggregator, weak) — [game-solver](https://game-solver.com/?p=769191)
- iLoveMahj: Large Print style for small devices — [KB](https://ilovemahj.com/kb/67000193846)

### Inferences
- Tsumogiri marking via grey/dim discard is established (FFXIV); drawn-tile gap separation in hand is the in-hand equivalent (not sourced).
- Phone pain point is touch precision as much as face legibility.

### Gaps
- Mahjong Soul/Riichi City/SEGA/MFC/Tencent: no sourced info on hover highlight, dora glow, riichi sideways tile, discard dimming, size options, colorblind/western tile options. Not found.

## Player complaints and praise

### Takeaway
Few direct tile-legibility complaints found; the notable one is FFXIV numerals. Others are adjacent (BGA).

### Cited Findings
- FFXIV Doman set numerals criticized (may read as katakana / unfamiliar Chinese numerals) — [reki.wtf](https://reki.wtf/blog/2021/06-10-a-look-at-doman-mahjong-in-final-fantasy-xiv-online)
- BGA users filed "Tiles are difficult to read" and "Too small on phone" reports (mahjong-solitaire/other games, details not fetched) — [BGA #122878](https://it.boardgamearena.com/bug?id=122878), [BGA #141777](https://it.boardgamearena.com/bug?id=141777)
- Physical-set remark: blank space can't be told as tile back vs haku — [reki.wtf sets](https://reki.wtf/blog/2021/07-08-mahjong-sets-under-100-bucks) (snippet only)

### Inferences
- Honor tile haku (blank) vs back confusion is a design risk worth testing for tile back skins.

### Gaps
- No Reddit/Steam review quotes obtained; accessibility reviews (Can I Play That) not found for any mahjong client.
