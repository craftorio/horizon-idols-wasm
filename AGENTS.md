# AGENTS.md

Craftorio Idols (`craftorio_idols`): a mod for Horizon (Minecraft 26.3 in Rust, our fork `craftorio/horizon`).
Stone idols with a glowing core, one for each biome: our waystones.

It moved here from `craftorio/horizon-idols` at `8f98a8c` (the native mod, now frozen): the OpenSpec change
`openspec/changes/idols-wasm-port/`. The behaviour was planned in `idols-core` there. Agents also read
`../craftorio-launcher/docs/agent-rules.md`.

## Layout

- A WebAssembly mod with `side = "both"`, no dependency. CUI's core is built in from `../horizon-ui` (a path crate,
  ids `craftorio_idols:cui_s2c`, `cui_c2s` and the HUD layer `cui_hud`): `src/lib.rs` calls each of CUI's hooks first (`src/tests/forwards.rs`
  checks it), and its texts are in our lang files (`tools/lang.py`). Links to Grief Protection, Carry, Knockout and
  Craftorio Spawn are optional: commands and settings, no code.
- Rules without the game, tested in `src/tests/`: `style.rs`, `charge.rs`, `fuel.rs`, `cost.rs`, `config.rs`, `name.rs`,
  `place_name.rs` (which name of `assets/craftorio_idols/names/` an idol gets),
  `made_name.rs` (names of two parts, when a list is in use),
  `deep.rs` (the altars of the deep in caves), `spot.rs` (the floor search stops early and finds the same),
  `registry.rs` (every idol of the world, one file), `list.rs`, `taker.rs` (who takes emeralds and who breaks a fuelled
  idol), `land.rs` (Grief Protection's answer), `arrive.rs`, `command.rs`, `menu.rs` (the widgets), `fit.rs` (texts cut or wrapped to
  a width).
- `src/game/`: the hooks' way to them. `state.rs` holds what a running server keeps; its lock is never held during a call
  to the host.
- The idols of the world: `world.rs` (the table `assets/craftorio_idols/world.json`), `wild/` (the place and the altars),
  `swap.rs`; in `src/game/`: `wild.rs` (the structure type), `solid.rs` (hard to break, no drop), `guard.rs` (whose own an
  idol is), `blast.rs` and `wither.rs` (the price of a destroyed one), `swap.rs`. `tools/village.py`, `tools/wild.py`: their data.
- `art-source/`: the owner's concept art, box geometry (`models/`), colours (`manifest.json`) and textures. Read
  only: change the art there only when the owner gives new art. **`art-source/ART-RULES.md` has the owner's rules: follow
  them in every new head.**
- `tools/idols.py` writes `assets/` and `data/` from `art-source/` (`make declare`); a test checks that its output
  is committed. `tools/variants.py`: the proportions (A, the owner's choice) and the body. `tools/heads.py`: the heads.
  `tools/skins.py`: the mobs' faces. `tools/materials.py`: the blocks that an idol can be of. `tools/styles.py`: the light
  of each style. `tools/turn.py`: where the creeper and the skeleton turn into their mob. `tools/charge.py`: the core at each step. `tools/lang.py`: the texts. `tools/places.py`: the names of places.
  `tools/icons.py`: the heads in the menu. `tools/plants.py`: the moss, grass and vines (`moss.py`, `grass.py`) as a grey overlay with a copy of each element, tinted by the biome (`src/tint.rs`). `tools/output.py`: writes and checks the files. `tools/tones.py`: each material against the vanilla block it copies (`tools/vanilla_tones.json`, made from a game's assets). `tools/geometry.py`: the elements, the texture packing, the split into two
  cells, the outline. `tools/paint.py`, `tools/paint_head.py`: the pixel art. `tools/render.py` (with a depth buffer), `tools/preview.py`: the
  preview PNGs. `tools/tests/`: tests of the tools (`make check` runs them).
- An idol is two blocks. The lower one draws all of it and keeps all that it has; the upper one (`idol_top`,
  `src/game/halves.rs`) is an outline. What is over 32 pixels
  would go through our model loader (`src/tall.rs`); at the present size nothing is.
- The looks are rows of `assets/craftorio_idols/looks.json` (`src/style.rs`, `src/look.rs`). Never add a state property that
  multiplies them.
- The server writes blocks only in the level that ticks now: such work runs in `game::level_tick`.
- The totems (OpenSpec `idols-totems`): rules in `src/pocket/` (`data.rs`, the stack's `custom_data`; `lore.rs`;
  `channel.rs`, the steps of a jump; `view.rs`, the menu; `confirm.rs`, the binding screen), the game in
  `src/game/pocket/` (`item.rs`, the item part; `stack.rs`; `menu.rs`, a menu without a block; `charge.rs`; `bind.rs`;
  `cast.rs`, the channel on the server; `fov.rs`, the synced attachment `craftorio_idols:channel` and the view).
  `tools/pocket.py` writes the models (a cross and the idol's head from "neck" up), the house sprites and the data;
  `tools/pocket_lang.py` the texts. The mod never ends a use itself (design D7); the bar is CUI's HUD
  (`cui_ids().with_hud()`). Tests: `src/tests/pocket.rs`, `src/tests/pocket_menu.rs`.
- How to add a look: `docs/DEVELOPING.md`.

## Building and testing

- `make check` with Rust 1.99.1 (the Makefile sets `RUSTUP_TOOLCHAIN`). The build goes into the shared target
  `../horizon-work/cargo-target` (`.cargo/config.toml`). No Rust or Python file is longer than 400 lines.
- `make wasm OUT=<folder>` builds `craftorio_idols.hmod` (craftorio-launcher's `scripts/horizon-wasm-mod.sh`; it needs
  `../horizon` and `../horizon-ui` beside this checkout, and leaves the checkout clean).
- Two Horizon pins. `HORIZON_COMMIT` is our fork, which our own server and `make check` here build against.
  `HORIZON_UPSTREAM_COMMIT` is plain upstream Horizon (github.com/horizon-rust/horizon), which the GitHub release
  is built against (`.github/workflows/release.yml`, `scripts/ci-sources.sh`): the releases are for the community,
  and upstream refuses a package that calls our fork's own functions (the owner, 2026-12-10). Use no fork-only call
  here; `horizon-ui` pins the same upstream commit.
  `.github/workflows/upstream-watch.yml` builds against the newest upstream main every 3 days and fails when it breaks (`scripts/ci-upstream-report.sh` writes the verdict); it never moves the pin.
- The test client: craftorio-launcher's `scripts/horizon-native-client.sh` with `../horizon-ui` only (never with
  `../horizon-idols`: the same mod id), in a work folder of our own under `../horizon-work/`; the `.hmod` goes into the
  game folder's `horizon-mods/`, with `mod.craftorio_idols:true` in `horizon-mods.txt`.
- Screenshots of game tests go to `../horizon-work/screenshots/<NN>-idols-<topic>/`.

## Rules

- `../horizon` is read only. Do not change the other mod repositories.
- All documentation is in Simplified English: short sentences, common words, active voice. Comments and commit
  messages too.
- Text that players see is in en, ru and uk (`tools/lang.py`).
- Commit only when asked. Never add `Co-Authored-By` or any other AI attribution line. `make hooks` once per clone:
  `commit-msg` rejects such a line.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same
everywhere.
