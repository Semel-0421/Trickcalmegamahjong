# Test PC public BGM verification

On 2026-11-28 the seven local fan remix masters and their loop metadata were found in D:/Trickcalmegamahjong/client/dev-assets/bgm. Ran tools/audio/publish_public_bgm.py against that directory on work/nov28-public-bgm, based on c1e481e. The generated public tree is local to D:/trickcal-cargo-target/nov28-ui-release/client/public/audio/bgm. No release or remote deployment was performed.

Started the Vite server with TUNNEL=1 on loopback. Read the served manifest, fetched all seven OGG files and all seven JSON files, verified OggS headers and byte equality with the source files, and compared loop start/end against ffprobe durations. Seven of seven passed. This tests the tunnel-mode server, not an external network connection or a listening session.

python tools/check.py printed OK, including 327 client tests. The remote Check workflow also passed for c1e481e on main (46066404110) and the v0.1.1-alpha tag (46066437238). Generated audio stays on the test PC, as described in docs/plans/00_remaining-work.ko.md.
