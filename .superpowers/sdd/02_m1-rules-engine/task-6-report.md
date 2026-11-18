# Task 6 report
Yaku detection. Files: engine/src/yaku/{mod,standard,yakuman,local,original,exclusion}.rs (+ `pub mod yaku`).
Tests (36 in yaku::tests): one or more per yaku (situational flags, standard, yakuman, 11 local, 4 originals), plus the plan's named tests: shousangen_keeps_yakuhai, ryanpeikou_excludes_iipeikou, chinitsu_excludes_honitsu, double_riichi_excludes_riichi, daisharin_keeps_tanyao_and_chinitsu, daichisei_is_26_and_excludes_tsuuiisou_chiitoitsu, suuankou_tanki_26, kokushi_and_13_wait, junsei_chuuren_26, daisuushii_26, local_off_not_detected, hyakumangoku_needs_sum_100, seven_sisters, world_tree_eldr, bolttagu, cult_leader_advent, and exclusion_table_is_exact (every 09 6.5 row, nothing else).
Interfaces / decisions:
- `detect(shape, melds, ctx, rules)` as planned; it tries each wait reading and keeps the one with most han. Added `detect_with_wait(.., wait: WaitKind)` (Task 7 uses it) because pinfu, suuankou(-tanki) and sanankou depend on the wait. A shanpon ron makes that koutsu open (not an ankou).
- `exclusion::apply` matches the table against the original list (not iteratively), so SekijouSannen + DoubleRiichi + Riichi leaves only SekijouSannen.
- han(): doubles = Kokushi13, SuuankouTanki, Daisuushii, JunseiChuuren, Daichisei (26); tenhou/chiihou 13; CultLeaderAdvent 5/4; all other yakuman 13.
- Honroutou requires >=1 honor and >=1 terminal (all-terminal is chinroutou, all-honor is tsuuiisou). Sanankou/Sankantsu use ">= 3" and rely on the table to drop them under suuankou/suukantsu.
- Original yaku: SevenSisters only on the chiitoi shape (numbers 1-7 once each, any suits); WorldTreeEldr / CultLeaderAdvent / Bolttagu are standard-shape, melds allowed. Hyakumangoku sums every tile including meld tiles (a kan counts 4).
- Kokuiisou = 2p 4p 8p + winds; Benikujaku = 1s 5s 7s 9s + chun (09 6.3 wording).
- Situational flags (riichi, ippatsu, haitei, ...) are copied from WinContext; renhou/sekijou also need the local switch.
Note: hands like 112233m445566p77s are also seven sisters on the chiitoi reading (numbers 1-7).
