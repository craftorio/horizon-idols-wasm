# Developing Craftorio Idols

This page is for people who build or change the mod. The player's page is `README.md`; the rules for agents are in
`AGENTS.md`. The behaviour was planned in the OpenSpec change `idols-core` of craftorio/horizon-idols (and
`idols-worldgen` in horizon-vanillaworld); the move to WebAssembly is `openspec/changes/idols-wasm-port/` here.

## Building and testing

- `make hooks` once per clone: the `commit-msg` hook.
- `make check`: no Rust or Python file longer than 400 lines, the licence copies, the generated files, `cargo fmt
  --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test`. The Makefile sets Rust 1.99.1.
- `make declare` writes the block declarations, the models and the textures from `art-source/` (`tools/idols.py`).
  A test checks that its output is committed.
- `make preview OUT=<folder>` draws preview PNGs of the textures and the model faces, without the game
  (`tools/preview.py`, `tools/render.py`).
- `make wasm OUT=<folder>` writes `<folder>/craftorio_idols.hmod`. It needs the checkouts `../horizon` (the game the
  mod is built for) and `../horizon-ui` (CUI's core, built in) beside this one; craftorio-launcher's
  `scripts/horizon-wasm-mod.sh` copies all three into `../horizon/target/craftorio-mods/` and builds there.
- A test client: craftorio-launcher's `scripts/horizon-native-client.sh` with `../horizon-ui` only, and the `.hmod` in
  the game folder's `horizon-mods/` (`mod.craftorio_idols:true` in `horizon-mods.txt`). Never build that client with
  craftorio/horizon-idols, the old native mod: both have the id `craftorio_idols`.

## A new look

The owner's rules for the art are in `art-source/ART-RULES.md`.

1. `assets/craftorio_idols/looks.json`: a row with its id, its head and its name (en, ru, uk). `material` paints the
   head of another look in another block. `world.json`: where the world has it, on an altar of the same block.
   `moss` (with the id of the clean look), `grass` or `vines` put plants on it (`tools/plants.py`): a grey overlay that
   the game tints with the biome's colour.
2. `tools/heads.py`, `tools/skins.py`, `tools/materials.py` and `tools/styles.py`: its head, its face, its block and its
   light, when they are new.
   A new material copies a vanilla block: give it in `BLOCKS` of `tools/tones.py`; its average must be the block's
   (`tools/tests/test_tones.py`). `python3 -I tools/tones.py --table` prints them all. Every material is within 5 % of
   its block, but obsidian, kept as it is so that the dragon's face reads on it. A hat on wood is one tone lighter than the
   head; a hat of any other material has the head's own tones.
3. `make declare`. A look costs 20 block states.

## Adding names

The lists are in `assets/craftorio_idols/names/`, one for each kind of place: an id, and the name in English, Russian and
Ukrainian. Add a row and run `make declare`. Never remove an id: saved worlds have it. The tests refuse names that sound
alike. When a list is in use, names are made of two parts from `assets/craftorio_idols/name_parts.json` ("Quiet Porch"):
the same rules. `python3 -I tools/places.py` prints the lists as a table.

## Idols of the world

The distances between the wild idols, their looks and the altars are in `assets/craftorio_idols/world.json` (then
`make declare`). A data pack can replace the structure sets `craftorio_idols:wild_overworld`, `wild_swamp`,
`wild_nether`, `wild_end` and `wild_deep`. `tools/village.py` and `tools/wild.py` write their data.

A cave set (`ground: "cave"`) has the heights of its floors in `depth` (both ends in); a group may have other stones
under y 0 in `below_zero`, chosen by the height of the altar's floor. The start of a wild altar runs on a world
generation worker, where a wasm call has about 100 ms: each noise column it asks for costs time, so the search for a
floor (`src/wild/place.rs` `spot`) stops as soon as no floor can be good (`src/tests/spot.rs`).

## The pictures of the README

They are in `docs/media/`, WebP, at most 1600 pixels wide. The in-game shots were taken with BSL Shaders by capttatsu
(its terms allow screenshots) in a scratch world, with the HUD hidden (F1); the pack itself is never put into this
repository. `looks.webp` is drawn without the game by `tools/render.py`. Show what is in `main`: retake a picture when a
look, a menu or an altar changes.
