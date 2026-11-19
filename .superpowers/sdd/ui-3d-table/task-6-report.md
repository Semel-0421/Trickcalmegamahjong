# Task 6 report — apostle cut-ins and call popups

Branch: `Semel-0421/ui3d-presentation`. Merged `master` at `1e3a189` (includes `d0d670a`). Task commit: `git log -1 --format=%H -- .superpowers/sdd/ui-3d-table/task-6-report.md`.

## Changes

- The Director maps riichi to `riichi`, calls to `chi` / `pon` / `kan` alongside the 600 ms call popup (kan ×1.3), and `AbilityUsed` to `ability`. The ability event replaces the old log-derived banner and does not replay when the table rerenders. Normal play leaves `idle`, `draw`, and `discard` to the debug controls. Task 7 owns the win/draw wiring.
- The overlay resolves the seated apostle by name and gets the ability name from the catalog. The manifest is fetched once when a seated apostle has a clip pack, and its image URLs are preloaded. The WebP includes the loop metadata, and the overlay removes the image at the manifest duration. The fresh image played again in Edge without a cache-busting URL.
- The overlay uses the current table bounds and appends to `body`. CSS position, floor shadow, near-edge gradient and slight motion give the 2D frame depth. Reduced motion shows a static frame with a 200 ms fade. The same overlay works over the fallback HTML board. `?debug=cutin` exposes the 13 actions and the fallback.
- The Director caps the wait for ordinary overlays at 700 ms and still waits for the scene. The cut-in keeps playing for its own duration. Kept ability steps when input becomes available so an ability triggered by a player's draw can still appear. A call with no clip uses the call popup alone.
- Missing clip assets use a 352×352 still and, for abilities, a 256×256 icon. `artFor` applies a rolling hash over the apostle name's Unicode code points, modulo eight. Without a name, it uses the seat index. All asset URLs honor Vite's base URL.
- Copied the original manifest and its `clips/` subtree from the user's D: drive art folder. The leftover `daya_pureshine.glb` is outside the rendering path. The user's art workspace and Cursor-owned files received no Task 6 edits.

## Asset sizes

Clip bytes (10,925,944 total, plus the manifest).

| Action | Bytes | Manifest ms |
| --- | ---: | ---: |
| idle | 500,228 | 1,500 |
| draw | 709,082 | 1,250 |
| discard | 716,588 | 1,250 |
| chi | 734,074 | 1,250 |
| pon | 619,514 | 1,050 |
| kan | 760,248 | 1,300 |
| riichi | 811,954 | 1,400 |
| ron | 896,606 | 1,500 |
| tsumo_win | 1,140,466 | 1,700 |
| victory | 1,001,218 | 1,550 |
| exhaustive | 773,032 | 1,400 |
| loss | 1,038,804 | 1,700 |
| ability | 1,224,130 | 1,700 |

| Variant | Still bytes | Icon bytes |
| ---: | ---: | ---: |
| 0 | 3,360 | 2,314 |
| 1 | 3,580 | 2,467 |
| 2 | 3,758 | 2,585 |
| 3 | 3,530 | 2,445 |
| 4 | 3,683 | 2,587 |
| 5 | 3,754 | 2,575 |
| 6 | 3,537 | 2,437 |
| 7 | 3,859 | 2,595 |

The generator uses Pillow 12.3.0's built-in Aileron Regular subset. The author publishes Aileron with no rights reserved and permits modification and redistribution. [Pillow ImageFont](https://pillow.readthedocs.io/en/stable/reference/ImageFont.html#PIL.ImageFont.load_default) · [Aileron license](https://dotcolon.net/fonts/aileron/)

## Verification

- Baseline: generated ignored WASM bindings using `python tools/build_wasm.py`. Client tests 119/119, typecheck and build passed.
- Red: tests failed on missing overlay modules and generator, and on the uncapped overlay wait.
- Green: client tests 125/125, typecheck and production build passed. The build emits the existing private-atlas warning. Python checks 2/2 passed, covering sizes, transparency, the clip manifest, encoded durations and looping.
- Headless Edge with a real server and WebGL: picked Daya in a bot game, checked the riichi debug clip, confirmed visible animation on a second play, and checked the generated fallback. A real bot riichi also produced its cut-in. [Daya screenshot](task-6-daya-cutin.png) · [Fallback screenshot](task-6-fallback-cutin.png)

## Open checks

- The browser run did not produce a live call. The Director event-mapping and DOM popup tests cover that path. Physical phone playback and frame pacing remain unmeasured.
