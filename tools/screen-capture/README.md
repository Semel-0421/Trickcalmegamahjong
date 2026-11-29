# screen-capture

Captures lobby, in-game, call and round-result screenshots at 1920x1080 and 812x375 (phone, landscape, touch) from a running client, and writes viewport-relative element boxes to `measure.json`. Used by plan 20 (table screen benchmark).

## Ports

Ports 8787, 5173, 8790 and 3001 belong to the always-on public server. Never bind, proxy to or kill anything on them. Start a private stack as below. The plan suggests client port 5199; if it is taken by another session, use any other free port and pass it with `--base-url`.

## Start a private test stack

```bash
cd client && npm ci                      # only if node_modules is missing
python tools/build_wasm.py               # only if client/src/wasm is missing (use CARGO_TARGET_DIR=D:/trickcal-cargo-target/check)

# terminal 1: server
CARGO_TARGET_DIR=D:/trickcal-cargo-target/check TRICKCAL_BIND=127.0.0.1:8797 cargo run -p server

# terminal 2: client (proxies /ws to the private server)
cd client && TRICKCAL_WS=ws://127.0.0.1:8797 npx vite --port 5199 --strictPort
```

## Run

```bash
python tools/screen-capture/capture.py                       # default: 02,05,06,08 against http://127.0.0.1:5199
python tools/screen-capture/capture.py --base-url http://127.0.0.1:5299 --steps 02,05 --out some/dir
```

Options: `--base-url`, `--out` (default `.superpowers/sdd/20-table-screen-benchmark/scratch/`), `--steps`, `--game-seconds` (default 240), `--call-seconds` (default 90, how long to wait for a call before skipping step 06).

Output per viewport (`pc`, `phone`): `02-lobby-<vp>.png`, `05-ingame-<vp>.png`, `06-call-<vp>.png`, `08-result-<vp>.png`, plus `measure.json`. A step that does not appear in time is skipped and listed under `skipped` in `measure.json`; the run never fails because of it. PNGs and `scratch/` are not committed.

`measure.json` holds, per viewport and step, fractional boxes (`x`, `y`, `w`, `h`, plus `px` in CSS pixels) or `null` for: `hand_tile`, `own_hand`, `seat_cards[]` (slot and class), `ability_button`, `call_buttons`, `hand_result`, `result_table`, `result_next_button`, `next_overlaps_table`, `lobby_practice`.

Stop the server and client you started when done (only those processes).
