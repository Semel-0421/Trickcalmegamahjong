# Tile atlas design critique — 2026-11-25

Method: dual-agent (A: /root/atlas_design_review · B: /root/atlas_evidence_review). Design A finished before parent read detector B. Baseline 41c39fe. Inspection only; no product changes.

The full Korean user report is `2026-11-25-tile-atlas-critique.ko.md`. Editorial Nielsen score14/20; heuristics1,3,7,9,10 n/a for a static atlas. This is not recognition accuracy, accessibility certification or release sign-off.

## Findings

- P2: corner numeral/art collisions at4/7/8pin and4/5/6/9sou; ivory halo cuts into artwork. Reserve a stable quiet zone and reposition colliding motifs.
- P2:7/8sou have heavier optical weight than2–6/9sou. Normalize surviving stem/leaf weight at36px while preserving the world-tree theme and conventional8sou structure.
- P2: live dora width14.39px makes corner numerals3.37px em and ~2.5–2.7px ink height. At36px hand width ink height is~6.2–6.8px. Larger source images cannot overcome limited display area. Consider larger miniature contexts or a size-specific simplified face.
- P3: private Hungeul man strokes/dots are lighter than honors/public man. Preserve the selected font identity; tune optical scale/spacing/weight only if requested.

## Strengths and evidence

Authored coin/sprout/parrot theme; distinct6/7/8/9sou silhouettes; structurally different dragons; red-five border as a non-color cue. No reason found to undo8sou arrangement.

Live private hand widths39.39px at812x375 and36.30px at667x375. Both RGBA atlases2048x1720, 38occupied/2empty cells. Localhost bytes match disk: public634738bytes SHA4159be8118639f2c6ac1c0e64693f71daa28ba13f98f824c0266ec97ea27db82; private598381bytes SHAd4a8ef681daa67a98c429ae4bdca6d41f527a33de1d92bce7a4578fa0e9f6a55.

Palette-to-ivory contrast: ink11.26, red5.90, stem8.16, coin rim7.06. Highlight leaf1.66 is interior decoration with dark contour, not by itself a text AA failure.

Impeccable detector on `client/src/tiles.ts`: exit0, `[]`. It does not assess raster typography. No overlay injected: browser evaluation is read-only. No observed neighboring-cell bleed or corner clipping in the sampled DOM hand. Mipmap bleed was not isolated and is not reported as a defect.

No human/physical-phone recognition test or colorblind simulation; public PNG inspected but public runtime fallback not forced. General mobile-body16px advice was not applied literally to tile rank labels. Existing CSS35lines preserved.

## Reproduction and archived evidence

Independent reports, measurements, detector command/output and scale sheets: `work/tile-atlas-audit-2026-11-25/`. Generated sheets use native36/48px samples and64px color/grayscale detail. Parent metrics distinguish glyph8 ink24designpx from glyph2 ink22designpx; different digits need not have identical bounds. Raw assessment B contained a prose1.59 typo for leaf highlight; authoritative measured JSON is1.663.

User outputs: `C:/Users/Administrator/Documents/Codex/2026-11-25/dks/outputs/atlas-design-audit-2026-11-25.ko.md`, `atlas-corner-crowding.png`, `atlas-private-scale-sheet.png`, `atlas-public-scale-sheet.png`, `atlas-audit-measurements.json`.

No asset/code fixes, merge or push. Suggested next choice: corner quiet-zone / sou optical-weight / miniature dora priority, with scope core3P2s or including P3Hungeul optical tuning.
