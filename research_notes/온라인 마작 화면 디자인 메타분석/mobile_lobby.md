# Mobile orientation, touch input and lobby/menu flow in online mahjong (2020-2026)

Coverage note: web search returned little on Mahjong Soul / Tenhou / Riichi City orientation and discard mechanics. Findings below are mostly from App Store listings, one news article and one review page. Many questions end in Gaps.

## Q1. Which apps support portrait, landscape or both; how is the table rearranged in portrait?

### Takeaway
Japanese riichi apps with a mobile focus commonly offer both orientations (Shoryujin, MJ, Toryu, Minna no Mahjong). In MJ's 2021 portrait update, hand tiles are enlarged in portrait. I found no verified orientation data for Mahjong Soul, Riichi City, Hime Mahjong, Happy Mahjong or Korean apps.

### Cited Findings
- Sega MJ added portrait play on 2021-05-27 (Ver.5.6). The orientation is switched before a match starts, and the default orientation and the portrait screen position can be set. — [Game Watch](https://game.watch.impress.co.jp/docs/news/1327522.html)
- In MJ portrait mode, hand tiles are enlarged and swipe operations become available. — [Game Watch](https://game.watch.impress.co.jp/docs/news/1327522.html)
- Mahjong Shoryujin (offline/CPU app, JP) supports both portrait and landscape. The listing gives examples of landscape with two hands (seated or lying down) and portrait with one hand. — [App Store JP](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80-%E6%98%87%E9%BE%8D%E7%A5%9E-%E7%84%A1%E6%96%99%E3%81%A7%E9%81%8A%E3%81%B9%E3%82%8B%E3%82%B5%E3%82%AF%E3%82%B5%E3%82%AF%E9%BA%BB%E9%9B%80/id483092906)
- Mahjong Toryu is described as playable one-handed in portrait. Orientation can be set to device tilt, portrait lock or landscape lock (per a search-engine summary of the listing and reviews, not read directly). — [app-liv](https://app-liv.jp/4507298/)
- Minna no Mahjong is introduced as playable in both orientations. — [app-liv](https://app-liv.jp/2692676/)
- A review of a Tenhou-related app (undated) says portrait play nearly causes wrong discards and landscape is easier. The review page itself was last updated 2025-10-01. — [app-liv](https://app-liv.jp/4166919/)
- Chinese-language results: a Tencent Happy Mahjong article mentions that small screens cause wrong discards. The summary I read recommends a PC cloud version and says nothing about orientation. — [Tencent App Treasure](https://sj.qq.com/blog/1669168825000) (search summary only)

### Inferences
- Both-orientation support with a pre-match or setting-based choice is the common pattern among the Japanese apps found. Portrait mode seems to trade table overview for a larger hand.
- Portrait one-handed play (commuting) is the stated reason for portrait support in at least Shoryujin and Toryu.

### Gaps
- Mahjong Soul, Tenhou (official app), Riichi City, Hime Mahjong, Meitan 3-que-1 and Korean apps: no source found on orientation. A search for 마작 앱 세로모드 was not run because earlier searches were unproductive.
- How the opponents' discard rivers and wall are rearranged in portrait is not described in any found source.

## Q2. Touch interaction: tap vs tap-twice, drag, mis-tap prevention, tile enlargement, safe area

### Takeaway
Found evidence: discard-button method on phones vs two-touch on tablets (Shoryujin), a mis-tap fix that removed the pon/chi/kan button from the in-game menu, enlarged hand tiles and swipe in MJ portrait. No safe-area/notch data found.

### Cited Findings
- Shoryujin's listing: iPhone uses a discard-button ("捨牌") method; iPad uses a two-touch method. — [App Store JP](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80-%E6%98%87%E9%BE%8D%E7%A5%9E-%E7%84%A1%E6%96%99%E3%81%A7%E9%81%8A%E3%81%B9%E3%82%8B%E3%82%B5%E3%82%AF%E3%82%B5%E3%82%AF%E9%BA%BB%E9%9B%80/id483092906)
- Shoryujin v3.4.1 (Oct 2025 or later; the page shows no year) removed the pon/chi/kan button from the in-game MENU "to prevent accidental taps"; it can still be set in settings. — same App Store listing
- Shoryujin's update notes also list a fix for tile highlight and discard afterimage during rotation (3.3.7, 2025/09/11), so orientation rotation mid-game is supported. — same listing
- Mahjong Mobile (not riichi-specific) is described as using a slider to select a tile, then tapping to discard. — [App Store](https://apps.apple.com/app/mahjong-mobile/id365726409) (search summary only)
- MJ portrait: enlarged hand tiles and swipe operation. — [Game Watch](https://game.watch.impress.co.jp/docs/news/1327522.html)
- Mahjong Toryu setting list includes automatic discard after riichi (ON/OFF), which reduces discard taps; this is not explicitly framed as mis-tap prevention. — search summary of [App Store JP](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80-%E9%BE%8D%E7%89%8C-%E5%88%9D%E5%BF%83%E8%80%85%E3%82%82%E6%A5%BD%E3%81%97%E3%81%8F%E9%81%8A%E3%81%B9%E3%82%8B%E3%82%AA%E3%83%95%E3%83%A9%E3%82%A4%E3%83%B3%E3%83%9E%E3%83%BC%E3%82%B8%E3%83%A3%E3%83%B3%E3%82%B2%E3%83%BC%E3%83%A0/id1618905908)
- Mahjong Soul user reviews on the App Store JP (2020/08/02) complain that the auto-win button is small and controls are poor; another (2020/10/12) says the browser version controls better. — [App Store JP, Jantama](https://apps.apple.com/JP/app/id1469186379)
- Small-screen wrong discards are a reported complaint in Tencent Happy Mahjong coverage. — [Tencent App Treasure](https://sj.qq.com/blog/1669168825000)

### Inferences
- Two-step discards (select, then confirm by button or second tap) are used where screen real estate is small; accidental-tap mitigation is also done by moving risky call buttons out of reach.
- The Mahjong Soul auto-win button complaint suggests small action buttons are a real pain point for mobile.

### Gaps
- Mahjong Soul's own discard mechanic (single tap, double tap, drag) and any related setting: not confirmed from sources. The Mahjong Soul start guide PDF returned only metadata (file names hint at a "when discarding" page; not usable as evidence).
- Tenhou and Riichi City discard mechanics: not found.
- Notch / safe-area handling: no source found for any app.

## Q3. Lobby/home composition, mode selection, taps from launch to match

### Takeaway
Home screens commonly combine a character, a main "game" entry, and secondary entries (profile, character, bag, ranking, menu). Mode lists: Mahjong Soul has ranked, friend and tournament modes; Riichi City has ranked, tournament-style and challenge modes. Tap counts to match were not documented in any source.

### Cited Findings
- Mahjong Soul modes: 段位戦 (ranked, worldwide), 友人戦 (friend match with custom rules, CPU allowed), 大会戦 (player-hosted tournaments); 3- and 4-player; replay and spectate. Characters have voices and stamps unlocked via affection. — [App Store JP, Jantama](https://apps.apple.com/JP/app/id1469186379)
- Mahjong Soul ranked is a 東風 (east-only) game format per a search summary. — [Game Watch](https://game.watch.impress.co.jp/docs/news/1221037.html) (not read directly)
- Riichi City lobby has six areas: Main Game, Profile, Character, Bag, Ranking, Hamburger Menu. The character represents the player on the table and in the lobby. The guide lists modes Ranked Match, Grand Prix, 1-Round Challenge and Daily Tournaments, and mentions free weekly gacha. — [Riichi City unofficial guide](https://sites.google.com/view/howtoriichicity)
- Shoryujin updates mention improvements to the shop UI, event item selection UI and gacha navigation (3.3.21, Sep 2025 or later). — [App Store JP](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80-%E6%98%87%E9%BE%8D%E7%A5%9E-%E7%84%A1%E6%96%99%E3%81%A7%E9%81%8A%E3%81%B9%E3%82%8B%E3%82%B5%E3%82%AF%E3%82%B5%E3%82%AF%E9%BA%BB%E9%9B%80/id483092906)

### Inferences
- Gacha and shop are a standard secondary lobby entry in character-based mahjong (Mahjong Soul, Riichi City), reachable from the home screen rather than inside the table.
- The Riichi City "Main Game" button as one top-level entry suggests a launch -> main game -> mode -> match path, but the exact tap count is not stated anywhere.

### Gaps
- Number of taps from launch to match for any app: not found.
- Rank display placement on the home screen: not found.
- Meitan 3-que-1, Hime Mahjong, Happy Mahjong and Korean apps' lobbies: not researched in depth.

## Q4. Player/reviewer opinions on portrait vs landscape

### Takeaway
Limited evidence. A reviewer prefers landscape for accuracy; apps promote portrait for one-handed convenience and both for flexibility.

### Cited Findings
- "In portrait I nearly discard a different tile by mistap; landscape is easier to use" (paraphrase of an undated review). — [app-liv](https://app-liv.jp/4166919/)
- A positive review praises being able to play in either orientation (Minna no Mahjong). — [app-liv](https://app-liv.jp/2692676/)
- Wider game-design guidance recommends allowing play in both orientations for accessibility. — [Game Accessibility Guidelines](https://gameaccessibilityguidelines.com/allow-play-in-both-landscape-and-portrait/)

### Inferences
- Portrait tradeoff seems to be: one-handed commuting convenience vs smaller tile hit areas and mis-taps, which MJ addressed with enlarged hand tiles and swipe.

### Gaps
- Reddit and forum threads on Mahjong Soul or Riichi City portrait demand: none found.
- Any quantitative survey on orientation preference: none found.
