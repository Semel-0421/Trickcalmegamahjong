# Table effects, task 1

Codex on codex/room-picker, based on f7972bc. Local only, pending Planner review and release approval.

- Isolate the draw face, discard landing, and riichi stick arc from hand sorting. Separate tile, call and win timbres with the existing synth.
- Use named ability motifs for 20 entries and catalog types for shared artwork. Keep the existing character portraits and reduced-motion path.
- Follow the winning tile with transient light sheets, feather clipped edges, keep the stamp visible and overlap the yakuman lead with the first impact. No engine, meld layout, gameplay timer or asset changes.
- Client 53 suites / 528 tests and production build passed using D drive temp after initial ENOSPC. Diff check clean. Spelling flagged only the existing Three.js material property.
- Evidence in D:/Trickcalmegamahjong/asset-work/table-fx-20261212. Chromium fixture on a static 568x320 table, gallery.png, table.wav and portable preview.html. The preview covers three ability cues, five win impacts and nine sounds. It omits the following yakuman movie and live 3D physics.
- Default URL scroll check failed on the room dialog. Isolated preview on 5294 and server on 8937 passed 667x375 lobby, closed/open picker, table, hand result and game over. WebKit SE smoke showed no measured portrait overlaps but failed P1 (missing SP label samples) and C16 (14.2 fps in 2 s). Static preview returned 401s and could not import the test-only TS result fixture. No physical phone or full device matrix. Repository check stopped at pre-existing Rust formatting in step 4.
- Follow up with real-device profiling and cold-cache playback. Large particles load on demand and may appear late on slow connections.
