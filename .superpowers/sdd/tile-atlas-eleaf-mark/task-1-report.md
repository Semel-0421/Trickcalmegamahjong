# Red five pin and Eleaf inlay

- Codex worked in Semel-0421/codex-parallel with agent-bus file claims. Baseline atlas: a677a42.
- Restored red to all five coins in the red-five pin cell. The standard gold pin palettes remain byte-identical. Redesigned the default back as an original teal and lime three-leaf inlay with a curled stem on a deep green field.
- Visual reference: official Japanese Trickcal promotion (https://x.com/trickcal_jp/status/2015635810935263400). No source pixels are included in the atlas.
- The red-five regression failed on the previous atlas and passed on the rebuilt atlas. All 18 Python tests and the TypeScript/Vite build passed. Compared all 40 cells, with changes limited to 35 and 37. Inspected the comparison image with ordinary five pin, red five pin, and the new back.
- This revision uses the existing 3D atlas mapping. Full gameplay and physical devices were outside the verification. No push, merge or deployment.
