# Online mahjong UX criticism, player feedback and design writing (2020-2026)

Method note: web search in this session returned mostly app-store pages, aggregators and a few blogs. Reddit, GDC talks and riichi.wiki did not surface; no primary community threads were retrievable. Evidence below is thin and mostly aggregator-level. Treat as indicative.

## Recurring UX pain points and best-regarded solutions, per game

### Takeaway
Mahjong Soul is consistently praised as the polished, beginner-friendly riichi client (tutorial, free access, cross-platform); its complaints cluster around monetization, perceived luck, connection stability and PC/mobile-port performance. Tenhou is the minimalist competitive benchmark; Riichi City is a Soul-like clone with weaker polish. Beginner aids (tile numbers, dora highlight, discard hints, remaining-tile counts) are the most praised legibility solutions.

### Cited Findings
- Mahjong Soul review aggregate (updated 2026-10-03): "Beginner-Friendly Learning Tool" 45 mentions, "Excellent Free Riichi Mahjong Client" 54, "well-explained tutorials and a gradual learning curve"; beginners use tile-number and dora-highlight helpers — [Vaporlens](https://vaporlens.app/app/2739990/mahjong_soul)
- Same aggregate, complaints: gacha 45 mentions; "game feels rigged/luck-based" 25; riichi/ippatsu loss frustration 23; poor netcode/server stability 5 (one reviewer reports losing connection for a round every match); white-screen rendering 8; fails to launch 5; unoptimized PC version 4; poor mobile port performance 3 — [Vaporlens](https://vaporlens.app/app/2739990/mahjong_soul)
- Same aggregate, UI/tutorial: "in-game UI makes advanced yaku hard to parse" (players use external wikis); some find tutorial weak or misleading for complete beginners (conflicts with the strong tutorial praise above) — [Vaporlens](https://vaporlens.app/app/2739990/mahjong_soul)
- An itch.io comment notes Mahjong Soul has a "Show Tile Indexes" option putting numbers on tiles for newcomers — [itch.io](https://itch.io/post/11730451)
- A review-aggregator page lists small tile size on phones as a common complaint, but it is for an app titled "mahjong-1" and may not be Mahjong Soul — [marlvel.ai](https://marlvel.ai/apps/mahjong-1/reviews)
- Riichi City is "largely a clone of Mahjong Soul" in features, with art/animation lacking Soul's polish, off-putting character designs and much untranslated English UI (Feb 2023) — [Gamesoft Robo substack](https://gamesoftrobo.substack.com/p/riichi-citys-lenient-ranking-rules)
- Riichi City ranking: dan badge plus granular R rating; looser Sun-lobby gating (4th dan, no R requirement vs Tenhou 1800R) leads to lopsided "pub-stomping" tables; Tenhou's strict ladder is described as emotionally punishing and isolating; Mahjong Soul's XP progression keeps players grinding at the cost of matchmaking quality (author's opinion) — [Gamesoft Robo substack](https://gamesoftrobo.substack.com/p/riichi-citys-lenient-ranking-rules)
- Platform feature roundup: Riichi City offers tutorials, game logs, spectator mode and iOS/Android/desktop/Steam; Tenhou offers ranked rooms, replay tools, mainly Japanese manual — [Mastering Mahjong](https://mastering-mahjong.pages.dev/learn/riichi/platforms)
- Riichi City "Newcomer's Trial" is a chapter-by-chapter tutorial with task lists, rewarded with currency, cosmetics and free gacha spins (reward-driven tutorial); Soul/City let players swap tiles and tablecloths via cosmetics — [Riichi City unofficial guide](https://sites.google.com/view/howtoriichicity/home/beginning-in-riichi-city)
- Tenhou: shows deal info in the centre, dora indicators in the wall, "go-to client" benchmark; Japanese-only, mobile app is the packaged HTML5 client so translation extensions do not work (2019 post, updated 2026-01) — [reki.wtf](https://reki.wtf/blog/2019/03-12-riichi-mahjong-clients-2019)
- FFXIV Doman Mahjong (as reviewed 2019): hidden wall with remaining-tile count, dora top-right, tile-efficiency discard hints bottom-right, danger-tile markers after riichi, called tiles left as darkened "ghost tiles"; considered the most beginner-friendly client; stylized manzu numerals caused confusion (1-man/7-man read as kanji), fixed by switching to traditional tiles — [reki.wtf](https://reki.wtf/blog/2019/03-12-riichi-mahjong-clients-2019)
- SEGA NET Mahjong MJ: author especially likes keyboard discarding; Minna no Mahjong: attractive, good AI, but criticized for limiting free play to three hanchan per day — [reki.wtf](https://reki.wtf/blog/2019/03-12-riichi-mahjong-clients-2019)
- Mahjong Soul App Store/Steam listing and a reviewer say tutorial teaches basics quickly; a community guide advises beginners to ignore chi/pon/kan buttons at first to keep hands closed — [Steam](https://store.steampowered.com/app/2739990/Mahjong_Soul/)
- Offline beginner apps: Mahjong School (character dialog + practice, one review reports freezing on first tile move) — [App Store](https://apps.apple.com/us/app/mahjong-school/id1485139926)

### Inferences
- The consistently praised pattern is layered assistance for novices (tile index numbers, dora highlight, discard/danger hints, ghost tiles for calls) that can be turned off for experts.
- Soul's PC/mobile-port performance and connection complaints are low in count (3-8 mentions) relative to monetization/luck complaints, so latency is a secondary complaint in aggregate data.
- Perceived "rigged" luck (25 mentions) may be partly a UX/feedback problem (no visible probability context), but sources only show the perception, not a cause.

### Gaps
- No direct Reddit (r/Mahjong, r/MahjongSoul) threads, GDC talks or riichi.wiki pages retrieved; search tool did not surface them.
- Mobile phone tile-size complaints for a specific title (confirmed Mahjong Soul or Riichi City) not verified.

## Call-button timing, auto-play aids, discard readability
### Takeaway
Little citable evidence was found on chi/pon/ron window length or auto-play settings. Only incidental design details were found.
### Cited Findings
- Doman Mahjong keeps called tiles on the table as darkened ghost tiles, aiding discard readability — [reki.wtf](https://reki.wtf/blog/2019/03-12-riichi-mahjong-clients-2019)
- Beginners advised to skip chi/pon/kan prompts to stay closed (implies prompts are pushy for novices) — [Steam](https://store.steampowered.com/app/2739990/Mahjong_Soul/)
- Riichi City guide confirms chii/pon/kan/riichi/kita actions but does not describe button design or auto options — [Riichi City guide](https://sites.google.com/view/howtoriichicity/home/beginning-in-riichi-city)
### Inferences
- A skip/"pass" affordance and clear call prompts are a design requirement implied by the beginner advice; no timing figures are available.
### Gaps
- Call window durations, auto-win/auto-discard/auto-pass options and player complaints about them: not found.

## Toxicity, cheating countermeasures, AI assistance (NAGA, Mortal)
### Takeaway
Mortal is an open-source mjai-compatible AI widely used for post-game review of Mahjong Soul and Tenhou logs; real-time assistants exist and bot use violates Mahjong Soul's ToS per third-party projects. No platform enforcement data or NAGA-specific sources were found.
### Cited Findings
- Mortal source published on GitHub 2022-04-13; weights initially withheld because a hosted version (mjai.ekyu.moe) existed — [Mortal gist](https://gist.github.com/Equim-chan/cf3f01735d5d98f1e7be02e94b288c56)
- mjai-reviewer produces HTML review reports from Tenhou and Mahjong Soul logs via Mortal/akochan, free web app; documentation addresses completed games only — [mjai-reviewer](https://github.com/Equim-chan/mjai-reviewer)
- MahjongCopilot is described as a real-time Mahjong Soul assistant; AlphaJong's README warns bots violate Mahjong Soul ToS and may be banned — [AlphaJong](https://github.com/Valyok26/AlphaJong); [MahjongCopilot listing](https://awesome.ecosyste.ms/projects/github.com%2Flatorc%2FMahjongCopilot)
- Mahjong Soul aggregate reports no cheating accusations, only luck perception — [Vaporlens](https://vaporlens.app/app/2739990/mahjong_soul)
- Tenhou's strict ladder isolates players, little in-game communication (author view) — [Gamesoft Robo](https://gamesoftrobo.substack.com/p/riichi-citys-lenient-ranking-rules)
### Inferences
- Review-after-game AI is a socially accepted feature; real-time assistants are an integrity risk that platforms address through ToS.
### Gaps
- NAGA (DMV/Japan) sources, Yostar/Mahjong Soul enforcement or ban statistics, chat-toxicity measures: not found. Search results for "Mortal/NAGA cheating" returned only unrelated games.

## Mobile portrait vs landscape; accessibility; disconnect handling
### Takeaway
No sourced player/designer discussion of portrait vs landscape for mahjong found.
### Cited Findings
- A generic mahjong app help page says only iPads currently support landscape play in that (unnamed) app — [Brainium help](https://brainium.helpshift.com/hc/en/4-mahjong/faq/67-why-won-t-my-screen-rotate)
- Riichi City App Store listing is "Designed for iPad" — [App Store](https://apps.apple.com/uz/app/id1578816591)
- Soul reviewer complaint of connection drops each match (single review) — [Vaporlens](https://vaporlens.app/app/2739990/mahjong_soul)
- Doman Mahjong's stylized numerals confusion (see above) is the only colorblind/readability-adjacent evidence; no colorblind-tile sources found — [reki.wtf](https://reki.wtf/blog/2019/03-12-riichi-mahjong-clients-2019)
### Inferences
- Portrait-vs-landscape tradeoffs must be argued from first principles in the design doc, not from cited player discourse.
### Gaps
- Portrait/landscape discussions, large-tile/colorblind accessibility, reconnect/AFK-takeover behavior and tutorials' effectiveness beyond store blurbs: not found.
