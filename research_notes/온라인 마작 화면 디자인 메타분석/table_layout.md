# Online riichi mahjong clients: table layout and camera (2020-2026)

Overall note: text sources that describe screen composition are scarce. Most beginner guides, wikis and store pages describe features, not geometry. Nothing here comes from visually inspecting screenshots (WebFetch is text-only). Items marked as gaps could not be sourced and need direct screenshot/video inspection.

## Camera angle and 2D vs 3D, per title

### Takeaway
Only weak textual evidence exists. Mahjong Soul uses 3D-modeled tiles; MJ is a 3D-rendered "realistic table"; Tenhou, Riichi City, Mahjong Fight Club and Touhou Gensou Mahjong camera angles are not stated in any source I could read.

### Cited Findings
- Mahjong Soul (pre-release Famitsu-style preview, Impress Game Watch): "3D-modeled tiles line up, and a hand appears when a tile is discarded". The article notes its screenshots were from development and may change. It does not describe the camera angle. (Note: the fetched article text was about a Yostar-related title page found via a Mahjong Soul search; the snippet is about a game with home-screen 雀士 characters and riichi sticks shaped like leeks, so attribution to Mahjong Soul is not certain.) — [Impress Game Watch](https://game.watch.impress.co.jp/docs/kikaku/1182189.html)
- Mahjong Soul play screen is described as "clean/uncluttered" with "large, easy-to-read tiles". — [Dengeki Online](https://dengekionline.com/articles/187324/)
- SEGA NET MAHJONG MJ app review: "realistically reproduces the mahjong table, with an assist display for a readable match screen". Camera angle not stated. — [app-liv review](https://app-liv.jp/827221/?review=156829)
- MJ series: the MJ3 entry says it inherited "3D polygon display with realistic reproduction" from MJ2 (arcade-era description, not the current app). — [Weblio MJ3](https://www.weblio.jp/content/MJ3)
- MJ app Ver.5.6 (2021-05-27) added portrait-orientation matches; in portrait the hand tiles are enlarged for readability, swipe operation is supported, and a "portrait screen position" setting lets the player choose in-match screen position. — [Impress Game Watch](https://game.watch.impress.co.jp/docs/news/1327522.html)
- Mahjong Fight Club (arcade original): old cabinets used a 15-inch square LCD (max 1024x768) with touch-panel discarding; separate live monitors show store/nationwide info. Camera/3D not described in the readable text. — [Japanese Wikipedia](https://ja.wikipedia.org/wiki/麻雀格闘倶楽部)
- Riichi City: a third-party guide-site page (mastering-mahjong) on Riichi City describes it as anime-style with characters, voices, cosmetics, tutorials, game logs, spectator mode, but gives no camera/2D-3D information. — [mastering-mahjong](https://mastering-mahjong.pages.dev/learn/riichi/platforms/riichi-city)
- Riichi City (App Store JP/EN listing): customizable Tabletops, Tiles and Riichi Sticks; animated character images and anime emotes as rewards; camera/3D not specified. — [App Store](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80%E4%B8%80%E7%95%AA%E8%A1%97-%E6%9C%AC%E6%A0%BC%E9%BA%BB%E9%9B%80%E3%82%B2%E3%83%BC%E3%83%A0/id1578816591?l=en-US)
- Tenhou manual: wall (牌山) and wait (待ち) display exists in Windows/Web/app/Desktop4K versions but not Flash; discard positions are randomized (except tsumogiri) and exclude the drawn tile's slot; the bar colour near each player's score marks player type (blue male, red female, green COM); hovering the center shows point difference in some versions. 2D/3D not stated. — [Tenhou manual](https://tenhou.net/man/)
- 雀姬 / 姫麻雀 (Chinese-developed riichi game with anime 雀士, Steam, Aug 2019 early access): table customizable with tablecloths, tile backs, etc.; no layout text. — [Steam](https://store.steampowered.com/app/1084520/_/)
- 雀龍門M (app-liv summary): "uses 3D in presentation while matches are played" and prioritizes realistic table feel. — [app-liv search result](https://app-liv.jp/5338663/)

### Inferences
- Of the titles checked, only MJ and (probably) 雀龍門M are explicitly 3D-rendered tables; Mahjong Soul has 3D tile models.
- MJ's portrait update implies a layout that can be re-anchored per orientation, with the player's hand scaled up in portrait.

### Gaps
- Exact camera pitch/FOV for any title: not found.
- Tenhou 2D/3D: not stated in the manual.
- Riichi City camera: one search result claimed overhead/3-4/first-person views, but the snippet attribution was to a different Steam title and could not be confirmed; treat as unverified.
- Touhou Gensou Mahjong layout: Steam/Famitsu text gave no layout detail.

## Player's hand position and size, opponents' hands/discards/melds

### Takeaway
No source gave measured proportions. Fragments only: assist features and tile-size claims.

### Cited Findings
- Mahjong Soul: "large tiles, easy to see"; dora tiles in the player's hand glow; touching a tile shows whether it appears in anyone's discards; at riichi/tenpai the discard choice shows waits and remaining counts. — [Dengeki Online](https://dengekionline.com/articles/187324/); [Japanese Wikipedia](https://ja.wikipedia.org/wiki/雀魂)
- Mahjong Soul / Tenhou: friend-match hosts can turn assist display off (Mahjong Soul). — [Japanese Wikipedia](https://ja.wikipedia.org/wiki/雀魂)
- MJ app assist display shows discard candidates leading to tenpai, shanten count, waits, safe tiles; a changelog notes the "operation panel always shown" setting (10.6.0) and a fix for the panel covering the discard river; replays add turn count and wall display. — [App Store](https://apps.apple.com/JP/app/id666206963)
- Mobile reviewers report mis-taps in portrait because tiles are small; landscape is easier (generic review summary for mahjong apps). — [app-liv](https://app-liv.jp/827221/reviews/?cur_page=1)
- Tenhou: manual sorting by dragging only in the paid Windows version; discard river offsets are randomized. — [Tenhou manual](https://tenhou.net/man/)

### Inferences
- MJ's panel-vs-river overlap fix suggests the river sits near the bottom/center where the operation panel appears, but this is not stated.

### Gaps
- Hand height as a fraction of screen, opponents' hand/meld placement, river grid geometry: no source found for any title.

## Center info panel (scores, round wind, dora indicator, remaining tiles)

### Takeaway
Only fragments: Mahjong Soul dora indicator top-left (Chinese guides); Tenhou center panel is hoverable for point difference; a generic older client shows the wall count at lower right.

### Cited Findings
- Mahjong Soul: the dora indicator tile is shown at the top-left of the table; after a kan the indicator row reveals the next tile. — [18183 guide](https://m.18183.com/gonglue/202209/4139284.html) (snippet-level; not independently verified from the page)
- Tenhou: hovering over the center panel shows point difference (Flash Premium and Windows versions only). — [Tenhou manual](https://tenhou.net/man/)
- A beginner explainer (mastering-mahjong) lists "points and remaining tiles" among on-table information but gives no position. — [mastering-mahjong](https://mastering-mahjong.pages.dev/blog/mahjong-soul-beginner-guide)
- Different (older) Japanese-mahjong client on sloperama: dora indicator in the center on the dead wall; remaining tile count at lower right. This is not any of the target titles. — [sloperama](https://www.sloperama.com/shanghai/Images/mjjpn.htm)

### Inferences
- Mahjong Soul, a mainstream web-first client, places the dora indicator in a screen corner rather than on a 3D dead wall.

### Gaps
- Contents and position of the center panel for MJ, Riichi City, Mahjong Fight Club, Touhou Gensou Mahjong: not found.
- Round wind/honba/riichi-stick-count placement: not found.

## Player avatar/portrait placement

### Takeaway
Little positional information. Characters play voice/effects during calls and wins; avatars are customizable.

### Cited Findings
- Mahjong Soul: selected character handles pon/chi voice calls, win effects and reads out winning hands; the hand appears when a tile is discarded. Avatar player can be set male/female; about 50 initial/gacha avatars plus collabs, all voiced; decorations change the table background and riichi sticks. — [Impress Game Watch](https://game.watch.impress.co.jp/docs/kikaku/1182189.html); [Dengeki Online](https://dengekionline.com/articles/187324/)
- MJ app: character/frame/background combos saved as "coordinates" (v11.0.0); a reviewer noted avatars and titles let you gauge opponents' strength and spending. — [App Store](https://apps.apple.com/JP/app/id666206963)
- Riichi City: Live2D-like "animated character images" and emotes are rewards. — [App Store](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80%E4%B8%80%E7%95%AA%E8%A1%97-%E6%9C%AC%E6%A0%BC%E9%BA%BB%E9%9B%80%E3%82%B2%E3%83%BC%E3%83%A0/id1578816591?l=en-US)
- Riichi City (Japanese media): the Live2D standing portraits move/sway; separate from the table's 3D viewpoint. — [search summary of a Japanese mahjong web-media article](https://apps.apple.com/jp/app/%E9%BA%BB%E9%9B%80%E4%B8%80%E7%95%AA%E8%A1%97-%E6%9C%AC%E6%A0%BC%E9%BA%BB%E9%9B%80%E3%82%B2%E3%83%BC%E3%83%A0/id1578816591) (low confidence; originating article not opened)
- Touhou Gensou Mahjong (Steam): each character has a cut-in illustration. Placement/timing not stated. — [Famitsu](https://www.famitsu.com/article/202409/17248)
- Tenhou: colour bar near the score marks player type; names of disconnected players show red. — [Tenhou manual](https://tenhou.net/man/)

### Inferences
- Portrait/cut-in art is treated as overlay effects tied to actions (call, win, riichi) rather than permanent frames in most titles checked, but placement per title is unverified.

### Gaps
- Position of avatars around the table (corners vs. beside each river) for every title: not found. Recommend direct screenshot analysis (e.g., app-store screenshots, YouTube frames) to fill this.
