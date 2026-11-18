# Task 2 report
Hand decomposition and waits. File: engine/src/hand.rs (+ `pub mod hand` in lib.rs).
Tests (7): nine_gates_waits_on_all_nine_man, chiitoi_and_ryanpeikou_both_listed (22334455667788p returns Chiitoi and the 345p345p678p678p+22p Standard reading), kokushi_13_wait, no_waits_for_noten, karaten_1111m_tanki (2222m456p789p111s, waits [2m], karaten true; non-held tanki false), open_hand_decomposes_with_melds, meld_helpers.
Interfaces / notes:
- Meld variants: Chi/Pon{tiles,called,from}, Daiminkan{tiles:[TileId;4],called,from}, Kakan{tiles:[TileId;4] (all four),called,from (original pon call)}, Ankan{tiles}. Added tiles(), kind() (chi = lowest kind), is_open(), is_kan().
- waits() lists a kind even if the closed part already holds all 4 copies (reading then needs a 5th); is_pure_karaten() then flags it. Needed for the plan's karaten test.
- is_pure_karaten returns false for an empty wait list.
- Chiitoi requires seven distinct pairs (a quad is not two pairs). Kokushi/Chiitoi only with meld_count == 0.
- Added helper counts_from_notation("123m11z") (pub; z = honors 1-7) for tests in later tasks.
