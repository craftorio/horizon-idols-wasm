# Design: Craftorio Idols as a WebAssembly mod, in a repository of its own

Paths: `../horizon-idols/...` is the native source at `8f98a8c`; `../horizon/...` is Horizon `18bf2b72be`; a path
without a prefix is in this repository after the copy (task 3), the same as in `../horizon-idols`.

## The owner's answers (2026-12-09)

All six open questions of `proposal.md` are answered as recommended (`../craftorio-launcher/docs/decisions.md`, "Idols
moves to a new wasm repository"):

1. A plain copy of `horizon-idols` at one commit, no history.
2. `horizon-idols` is frozen from the copy's commit; a needed fix goes into both; it is archived after the switch.
3. The art and its generator (`tools/`, `art-source/`) move here.
4. The name `horizon-idols-wasm` until publishing.
5. Wait for the CUI core crate (decision 2, option A).
6. One release switch after the parity check (decision 5).

## Feasibility

"Proven" means one of our shipped wasm mods uses it. "Engine test" means Horizon's own wasm tests cover it. "Offered"
means the call has no `Not on wasm` mark (`../horizon/crates/horizon-mod-api/src/lib.rs:46`) and a `Wire` form, but no
test of a wasm mod uses it yet.

| Feature of Idols | Where in Idols | The call | On wasm |
|---|---|---|---|
| Mixins, internals | none (`horizon-mod.toml:18-21` has only the pins) | - | not needed |
| Native link: CUI | `Cargo.toml:15`, `horizon-mod.toml:14-16`; uses in `src/game/ui.rs:13`, `src/menu.rs:15-16` and 9 more files | `craftorio_ui::*` | **gap**: a wasm mod cannot link a native mod (`../horizon/crates/horizon-mod-package/src/layouts.rs:115-125`); fix: the CUI core crate built in (decision 2) |
| Native links: JEA, JEI, others | none | - | not needed |
| Grief Protection's answer | `src/game/land.rs:10-13` | `commands().command_info`, `run_command_with_output` | offered (`../horizon/crates/horizon-mod-vocab/src/host/services.rs:220,269`); a wasm mod running another mod's command is proven by `../horizon-ui/probes/uiprobewasm` |
| Blocks: idol, top half | `src/game/block.rs:67`, `src/game/halves.rs:37`; `data/craftorio_idols/horizon/block/` | `BlockPart`, `r.block_part` | engine test (`../horizon/crates/horizon-mod-wasm/tests/fixture/src/block_state_notice.rs:26`) |
| Block entity | `src/game/mod.rs:48-50`, `src/game/block.rs:136` | `block_entity_type`, `block_entity_part` | engine test (`fixture/src/lib.rs:311`, `fixture/src/interaction.rs:123`) |
| Idol item | `src/game/place.rs:16` | `ItemPart`, `r.item_part` | engine test (`fixture/src/predicted_use.rs:49,101`) |
| Fuel slot, hoppers | `src/game/mod.rs:55-66`, `src/game/handler.rs:7` | `block_container`, `block_capability_before_game(&ITEMS, ..)` | engine test (`fixture/src/capability_registration.rs:68-85`) |
| Menus: fuel and list | `src/game/mod.rs:51-52`, `src/game/block.rs:195,212`, `src/game/ui.rs:136` | `menu_part`, `open_mod_menu(.., MenuReplace::InPlace)` | engine test (`wire-loopback/tests/wire_loopback/menu_replace.rs`, `menu_slot_rules.rs`, `menu_transfer.rs`) |
| List panel | `src/lib.rs:174-179` | `screen_render_background`, `DrawContext` | offered; drawing is proven (Armed Villagers) |
| Models over two blocks | `src/tall.rs:31`, `src/lib.rs:144-162`; 5 models name the loader | `register_model_loaders`, `bake_model_loader`, `ModelLoaderQuad` | **works on wasm** (spike, "Spike result"); the bake runs on the resource loader (`../horizon/crates/horizon-client-render/src/mod_model_loaders.rs:27-37,44-62`) |
| Plants in the biome's colour | `src/tint.rs:14`, `src/lib.rs:149-155` | `register_block_tint_sources`, `TintLayer` | **works on wasm** (spike); `TintLayer` has `Wire` (`../horizon/crates/horizon-mod-vocab/src/block/block_tint.rs:215-216`) |
| Particles | `src/game/glow.rs:24-27,90`, `src/game/travel.rs:157`; 12 files in `assets/craftorio_idols/particles/` | `particle_key`, `ParticleOptions::simple` | proven (`../horizon-armedvillagers/src/server/care.rs:10`) |
| Creative tab | `src/game/creative.rs:28`; `data/craftorio_idols/horizon/creative_tab/` | `build_creative_mode_tab_contents` | proven (`../horizon-armedvillagers/src/hooks.rs:110`) |
| Wild altars | `src/game/wild.rs:32`; 9 structures, 4 structure sets in `data/craftorio_idols/worldgen/` | `register_structure_type`, `StructurePiece`, `WorldgenHost` | **works on wasm** (spike); docs say yes (`../horizon/docs/modding/src/how-to/world/structure-types.md:37`) |
| Village altars | `data/craftorio_idols/worldgen/template_pool/village/*.json` (`horizon:add_to`, `lithostitched:guaranteed`) | data only, read by the engine | the same for both kinds |
| The list of all idols | `src/game/state.rs:103-130` | `world_data_files().read/write` | proven (`../horizon-griefprotection/src/game/mod.rs:88`) |
| A player's learned idols, the guard | `src/game/known.rs:9`, `src/game/guard.rs:16` | `AttachmentType` with a codec | proven (`../horizon-carry/src/lib.rs:31`) |
| Block entity NBT | `src/game/data.rs:13-16`, `src/game/block.rs:16-17` | `BlockEntityOnLoadEvent`, `BlockEntityUpdateTagEvent`, `Compound` | engine test (`wire_loopback/block_entity_on_load.rs`) |
| Config | `src/lib.rs:61-73`, `src/config.rs` | `Config::new(..).file(..)`, `config_loading` | proven (`../horizon-carry/src/lib.rs:106`) |
| Commands `/idols place, list, rename` | `src/lib.rs:75-81`, `src/command.rs:10-12` | `register_commands`, `run_mod_command` | proven (Grief Protection, `uiprobewasm`) |
| Blast, wither, unbreakable | `src/game/blast.rs`, `src/game/wither.rs:84-85`, `src/game/solid.rs` | `ExplosionCalculator`, `add_effect`, `player_break_speed`, `block_drops` | offered; plain hooks with `Wire` |
| Swap of looks | `src/game/swap.rs:12-15` | `MenuSlotRulesEvent`, `HostTransaction` | engine test (`menu_slot_rules.rs`) |
| Statics with a lock, atomics | `src/game/state.rs:53`, `src/game/glow.rs:31,35`, `src/game/mode.rs:16` | `LazyLock<Mutex<..>>`, `AtomicU64`, `AtomicU8` | proven (`../horizon-carry/src/client/mod.rs:27`, `../horizon-armedvillagers/src/server/shield.rs:10,17`): wasm32 without `+atomics` makes plain loads and stores |
| Embedded tables | `src/world.rs:154`, `src/style.rs:16`, `src/fit.rs:10-12`, `src/place_name.rs:24`, `src/made_name.rs:33` | `include_str!` | about 0.5 MB of JSON; far under the 64 MiB module limit |

Nothing in the list is native-only. The one gap is CUI. Two items need a run to be sure: the model loader and the
tint sources. The spike (decision 1) checks them first.

## If the spike finds a gap

Each needs the owner's decision before any Horizon change (the rule: avoid Horizon changes).

- **The model loader does not reach the wasm mod.** Workaround in the mod: `tools/geometry.py` already splits a
  model into two cells; the 5 models that name `craftorio_idols:tall` get plain JSON models for the lower and the
  upper block (`idol_top`, `src/game/halves.rs`), and `src/tall.rs` goes. Cost: the upper block draws a part of the
  look, so its block state must know the look; `looks.json` must not grow a state property (AGENTS.md rule). A Horizon
  change otherwise: wasm dispatch of `bake_model_loader` on the resource loader.
- **The tint sources do not reach the wasm mod.** Workaround: the plants keep the plains' green (the item and the
  menu have it already). A loss the owner sees: no dry grass in a savanna. A Horizon change otherwise.
- **A structure type traps or is too slow.** Workaround: the wild altars become data structures (NBT templates with
  `terrain_adaptation`), as the village altars are. Cost: the ruins lose their random fallen stones and the swamp's
  late placement; the owner judges from screenshots.
- **A trap or a limit in a hot hook.** The mod returns earlier (most calls are not about an idol); then the owner.

## Decision 1: a spike before the work

The spike answers: does Idols build and load as wasm with the CUI core, and do the model loader and the tint sources
work? It runs on scratch copies in `../horizon-work/idols-wasm-spike/`. No repository changes; `../horizon` stays clean
(only its `target/`).

1. Copy `../horizon-ui`; put its `#[horizon_mod]` impl (`../horizon-ui/src/lib.rs:71-169`) behind a feature that is
   off. Copy `../horizon-idols`; drop `[native]` and `[dependencies]` from its manifest; name the CUI copy with
   `default-features = false`; add the forwards by hand.
2. Stage both and run `cargo-horizon-mod horizon-mod build --wasm`.
3. Count the errors by kind: a call not on wasm; an atomic refused at link; a path crate refused; `#[horizon_mod]` in
   the dependency; the payload codec; the module size.
4. Load the `.hmod` in a scratch client home, with a client built without the native Idols. Check: no refusal in the
   log; the idol in the creative tab; a fox idol's ears over the top block (the loader); a pig idol in a savanna
   with yellow grass (the tint); `/locate structure craftorio_idols:wild_plains` finds an altar.

The result goes into "Spike result" below as a table.

## Decision 2: CUI as a built-in crate

Options:

- **A. The core crate of `../horizon-ui`** (`cui-core-crate`), a path dependency `../horizon-ui` with
  `default-features = false`, ids `Ids::of("craftorio_idols")`: payload channels `craftorio_idols:cui_s2c` and
  `craftorio_idols:cui_c2s`. New CUI features reach the native and the wasm mods both.
- **B. A copy of the CUI files that Idols needs**, in `src/ui/`. No wait for `horizon-ui`; a fork of CUI to keep in step
  by hand.
- **C. CUI as a wasm library mod.** Refused: Knockout, Curios and Iron Chests are native and need the native CUI; JEA
  (with mixins) keeps Knockout native (`../craftorio-launcher/docs/decisions.md:1014-1019`).

Choice: **A**, as decided on 2026-12-07 (`decisions.md:1021-1034`). B only if the owner says so (open question 5).

`src/lib.rs` (214 lines today):

- `register`: the core's `hooks::register(r, Ids::of(NAMESPACE))`, then `game::register(r)`.
- `menu_closed`, `player_logged_out`, `client_player_logging_out`: the core's call first, then Idols' own code. Today
  the dependency's hooks run first (`../horizon/docs/modding/src/concepts/hooks-and-the-host.md:13`), so CUI's
  `menu_closed` (`../horizon-ui/src/server.rs:274-291`) runs before Idols' (`src/game/ui.rs:286`).
- Ten new forwards, one line each: `client_tick_post`, `screen_render_post`, `screen_render_foreground`, `screen_room`,
  and the six screen input hooks (`../horizon-ui/src/lib.rs:98-168`). The input hooks return the core's `Flow`.
- A test (`src/tests/forwards.rs`) reads `src/lib.rs` and finds a call for each name of the core's `hooks::FORWARDS`.
- `src/lib.rs` grows by about 70 lines, to about 290. If it passes 300, the forwards move to `src/forward.rs`.

Two copies of CUI on one client (the native `craftorio_ui` for Knockout and Curios, and Idols' own) keep their own
state and channels. Input is cancel-first, so one event is handled once (`../craftorio-launcher/docs/mod-api-native-vs-wasm.md`,
"A shared library as a built-in crate").

## Decision 3: the repository

- A new repository, not a branch of `horizon-idols`: the native mod keeps shipping from its repository until the
  switch, and both checkouts can be built at the same time.
- The copy (task 3) takes every file of `horizon-idols` at one commit except `.git`, `target/`, `check.log`,
  `HORIZON_COMMIT` (written fresh), `.claude/settings.local.json`, `__pycache__/` and `openspec/changes/` (the open
  changes there stay with the native repository; this one replaces `idols-wasm`). `openspec/specs/idol-wild` comes
  over as the baseline.
- `NOTICE.md` names the source repository and commit. `assets/craftorio_idols/notice.md` stays a copy of it
  (`scripts/license-copies.sh`).
- The art: `tools/` and `art-source/` come over (open question 3). `make declare` and the check in `make check`
  (`python3 -I tools/idols.py --check .`) work here as there.
- Files at most 400 lines (`scripts/max-lines.sh`), `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, tests:
  all already true in the source, kept by `make check`.

## Decision 4: building the `.hmod`

Today `../craftorio-launcher/scripts/horizon-mods.sh:42-58` copies `Cargo.toml`, `horizon-mod.toml`, `src`, `assets`,
`data` into `<horizon>/target/craftorio-mods/<name>/` and rewrites only the API path. A path `../horizon-ui` then points
nowhere. The mod tool keeps a local path dependency and only makes it absolute
(`../horizon/crates/cargo-horizon-mod/src/wasm/group.rs:224-241`), so the dependency must exist and must use the same
API crate.

- **Chosen** (the 2026-12-07 answer): `../craftorio-launcher/scripts/horizon-wasm-mod.sh <horizon> <mod> <out>`. It
  stages the mod as today; for each path dependency `../horizon-<name>` in its `Cargo.toml` it stages that checkout
  (`Cargo.toml`, `src`, `assets`) beside it, with the API path rewritten the same way, so `../horizon-ui` works as it
  is. `horizon-mods.sh` calls it for each mod; `make wasm OUT=<dir>` here calls it too.
- The mod with only the API path (Carry, Held Lights, Armed Villagers) builds to the same `.hmod` as before.

## Decision 5: the switch-over

- `../horizon-server/mods.toml`: the `[[native]]` entry of `craftorio_idols` (`mods.toml:31-34`) goes; a `[[wasm]]`
  entry with no side and `checkout = "../horizon-idols-wasm"` comes after `armed_villagers`. `craftorio_ui` stays native
  for Knockout, Curios and Iron Chests.
- `../craftorio-launcher/scripts/horizon-mods-deps.py:14-22`: a mod id listed twice (in one kind or across kinds) is a
  problem line. `horizon-release.sh:94` already stops on any line.
- The release (main session): the engine without the native Idols, the client without it, the wasm `.hmod` in the
  client's `horizon-mods/`, all in one `make horizon-release`. `horizon-release.sh:189-230` checks that the client and
  the server have the same wasm mods.
- `make horizon-bump` then pins `HORIZON_COMMIT` here as for every mod of `mods.toml`
  (`../craftorio-launcher/scripts/horizon-bump.sh:3-6`). Before the switch this repository is not in `mods.toml`, so its
  `HORIZON_COMMIT` is set by hand to the commit `../horizon` is on.
- A client of the old native release with `0.1.0` is refused at join with a message that names Idols
  (`../horizon/docs/modding/src/how-to/content-mods.md:178-183`): the launcher's update fixes it.

## Decision 6: the two repositories during the move

- From the copy's commit, `horizon-idols` gets no new feature (open question 2). A bug fix that must reach the dev
  server before the switch goes into both, the same day.
- Before the switch, task 9.1 lists `git log <copy commit>..main` in `horizon-idols`; each commit there is in this
  repository too, or the report says why not.
- After the switch: `horizon-idols` gets a README line and an `AGENTS.md` line "moved to horizon-idols-wasm"; its
  open changes (`idols-wasm`, `idols-core`) are closed with a note; the GitHub repository is archived (main session).
- The other repositories that name `horizon-idols`: `../horizon-vanillaworld/README.md:32` (the mod table) and
  `PLAN.md:86-99`; `../craftorio-launcher/scripts/agents-sync.sh:10` (main session).

## Decision 7: the parity check

The in-game check compares the wasm mod with the native one, feature by feature (the list in the spec
`idol-parity`). The native side: a client built with `../horizon-ui ../horizon-idols`. The wasm side: a client built
with `../horizon-ui` only (for the native CUI mods) and the wasm `.hmod`. Same seed, same commands, the same
screenshots by name in `../horizon-work/screenshots/<NN>-idols-wasm-parity/native/` and `.../wasm/`. A difference is
a bug of the port unless the owner accepts it.

## Decision 8: the timing check

As decided for `idols-wasm`: scenes of 60 s, same world and seed, one player then two: (a) idle beside ten loaded
idols; (b) mining stone beside an idol (`block_break_progress_update`, `player_break_speed`); (c) mining an idol that is
not the player's (the guard); (d) a wild altar's chunk loaded. Native: `/modprofile` per hook, and the MSPT (`/tick
query`). Wasm: the MSPT. Client: the frame time with the list menu open. Budget: at most +0.5 ms mean MSPT per scene
and no new tick over 50 ms. The numbers go into "Timing result".

## Risks

- A wasm gap in an untested call: the spike finds it first; the workarounds are above.
- The bake of 5 tall models on wasm is slow at resource load: measured in the spike (the time of a reload, F3+T).
- The hot hooks are slower on wasm: the hooks return earlier; then the owner.
- An old world: same ids, same data paths, same attachments; task 6.4 checks one.
- Both mods loaded by mistake: refused by the game and by the new `mods.toml` check.

## Spike result

Run of 2026-12-09 on Horizon `18bf2b72be`, `horizon-idols` `8f98a8c`, `horizon-ui` `c81779e` (scratch copies in
`../horizon-work/idols-wasm-spike/`, removed after the run). The client: a native build with the CUI mod only, the
wasm `.hmod` in `horizon-mods/`, a fresh creative world, seed 7. Screenshots:
`../horizon-work/screenshots/180-idols-wasm-spike/`.

The build, by error kind:

| Kind | Count | Fix |
|---|---|---|
| A call not on wasm | 0 | - |
| An atomic refused at link | 0 | - |
| A path crate refused | 0 | the mod tool takes `../horizon-ui` beside the staged mod |
| `#[horizon_mod]` in the dependency | 1: `rust-lld: duplicate symbol: __horizon_mod_hooks` (CUI and Idols) | the core has no `#[horizon_mod]` |
| The same, with only the macro switched off | 1: `E0046 missing subscribed` (the macro writes `subscribed` of `impl Hooks`) | the core gives its hooks as plain functions, not an `impl Hooks` (the spike: an inherent `impl Mod` with the same methods) |
| The payload codec | 0 | - |
| The module size | `mod.wasm` 15.9 MB, `.hmod` 5.1 MB | under the 64 MiB limit; the first start compiles it in 7.4 s, then the cache |

In game, by call:

| Call | Check | Result | Screenshot |
|---|---|---|---|
| Load | no refusal in the log, no "Mods are missing" | **works**: "wasm mods loaded (1)", screen "playing" | - |
| `build_creative_mode_tab_contents` | the Idols tab with every look | **works** | `spike-creative.png` |
| `register_model_loaders`, `bake_model_loader` (`craftorio_idols:tall`) | the witch's hat above the two blocks | **works**: the hat's quads above 32 px are drawn | `spike-witch-hat.png` |
| `register_block_tint_sources`, `TintLayer` | moss and grass of an idol in the biome's colour | **works**: plains green, savanna olive | `spike-witch-hat.png` (plains), `spike-savanna-pig.png` |
| `register_structure_type` (`craftorio_idols:wild_idol`) | `/locate structure craftorio_idols:wild_plains`, the ruin there | **works**: found at 717 blocks; the ruin, its pillars and a pig idol | `spike-wild-altar.png` |
| CUI built in: server `open`, payload `craftorio_idols:cui_s2c`, screen hooks | the fuel menu and the list | **works**: title, fuel slot, bar, rows | `spike-menu-1.png`, `spike-menu-list.png` |
| CUI built in: input hook, payload `craftorio_idols:cui_c2s`, server event | a click on a row | **works**: the player travels to the idol | `spike-menu-travel.png` |
| `/idols place`, learning an idol (attachment) | the command and a right-click | **works** | `spike-menu-list.png` |

Differences from the plan:

- Decision 1 and task 1.3 name a fox's ears for the loader. At `8f98a8c` only the 5 witch models name
  `craftorio_idols:tall`; the fox's ears fit in two blocks. The check used the witch (`spike-witch-hat.png`, in place of
  `spike-fox-ears.png`).
- The CUI copy also needed: its ids in the host's namespace (`craftorio_idols:cui_s2c`, `cui_c2s`, `cui_hud`), and no
  demo menu (its data is `craftorio_ui`'s). The core crate's `Ids` (decision 2) covers this.
- **The native CUI mod cannot have Cargo features.** Horizon's launcher refuses a native mod with a non-empty
  `[features]` table: `E_NATIVE_FEATURES` (`../horizon/launcher/src/native_mods/prebuilt.rs:94-100`); seen in this
  run with the `[features]` of `cui-core-crate` in progress. So "the core with `default-features = false`" (decision 2,
  task 5.1) needs another switch in `horizon-ui`: for example `#[cfg(not(target_arch = "wasm32"))]` on the native
  mod's `#[horizon_mod]` impl, or the core as its own crate in a folder of `horizon-ui`. This is `cui-core-crate`'s
  choice; task 5.1 follows it.

Not checked in the spike: the time of a resource reload (F3+T) with the tall models; the second start (cached
module); the CUI text keys `craftorio_ui.*` (the copy had none; no missing text was seen in the idol menus).

No Horizon change is needed for task 1.

## Timing result

Run of 2026-12-09 on Horizon `18bf2b72be`, an Apple laptop, the client offscreen at 960x540. Native: `horizon-idols`
`8f98a8c` with `horizon-ui` `2b8c6de`. Wasm: this repository's `.hmod` (the build of task 5.5). A fresh world of seed 7
for each run; each scene is 60 s, `/tick query` every 5 s (each answer is the mean of the last 100 ticks). Two runs on
each side, in turn. One player: the second player was left out of the timing (the two-player scenes of task 6.2 ran,
untimed).

| Scene | Native mean MSPT, run 1 / 2 | Wasm mean MSPT, run 1 / 2 | Wasm − native |
|---|---|---|---|
| (a) idle beside 10 idols | 7.35 / 7.25 ms | 7.35 / 6.92 ms | 0.00 / −0.33 ms |
| (b) mining stone beside an idol | 9.61 / 10.09 ms | 9.38 / 8.75 ms | −0.23 / −1.34 ms |
| (c) mining an idol not his own | 9.33 / 10.22 ms | 9.37 / 9.64 ms | +0.04 / −0.58 ms |
| (d) a wild altar loaded | 7.84 / 8.24 ms | 8.15 / 8.18 ms | +0.31 / −0.06 ms |

- The budget (+0.5 ms mean) holds in every scene. The differences are inside the noise of one side between its two
  runs (up to 0.9 ms).
- Ticks over 50 ms: the worst 100-tick P99 is over 50 ms in every scene on both sides (native 56-382 ms, wasm 61-94
  ms): the machine runs the integrated server and the client together. The wasm side has no spike the native side
  does not have.
- `/modprofile` on the native side, the whole timing run (about 5 minutes, ns): `server_tick` 2645 calls, mean 27 µs,
  max 9.2 ms (the first one); `level_tick_post` 1556, mean 9 µs; `player_break_speed` 19, mean 16 µs;
  `block_break_progress_update` 17, mean 0.9 µs; `block_entity_client_tick` 2265, mean 2.6 µs. All of Idols: 99.5 ms
  in 5 minutes. The wasm side has no per-hook numbers (`/modprofile` covers native mods only; the row in
  craftorio-launcher `docs/horizon-fork.md`).
- Client, `horizon-ctl bench 20`, run 2 (CPU frame time; the offscreen client is capped near 29 fps): the list menu
  open, native 10.37 ms, wasm 10.67 ms; no menu, native 9.86 ms, wasm 10.55 ms. Run 1: list open (the menu missed on
  the native side, so not compared), no menu 9.79 ms native, 10.22 ms wasm.
