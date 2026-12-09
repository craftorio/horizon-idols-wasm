# Craftorio Idols as a WebAssembly mod, in a repository of its own

## Why

The owner wants Idols to be one WebAssembly (wasm) mod that is easy to install and to publish
(`../craftorio-launcher/docs/decisions.md:1014-1034`). A wasm mod is one file for every system: no compile on the
player's machine, no Rust, no consent for native code (`../craftorio-launcher/docs/mod-api-native-vs-wasm.md`, "The two
kinds").

On 2026-12-07 the plan was to move Idols in place, in `../horizon-idols` (its change `idols-wasm`, every answer taken,
`decisions.md:1036-1042`). On 2026-12-09 the owner chose a new repository instead: `horizon-idols-wasm` (this one). The
native mod keeps running on the dev server until the wasm mod passes an in-game check against it; then the server
switches in one release. This change carries over the approved answers of `idols-wasm` and replaces that change.

Today Idols is a native mod (`../horizon-idols/horizon-mod.toml:18-21`) with one native dependency, Craftorio UI (CUI)
(`horizon-mod.toml:14-16`, `Cargo.toml:15`). A wasm mod cannot depend on a native mod: "mixed native and wasm
dependencies aren't supported yet" (`../horizon/crates/horizon-mod-package/src/layouts.rs:115-125`). So the wasm Idols
builds CUI's code in, as a crate (the core crate of the change `cui-core-crate` in `../horizon-ui`, decided 2026-12-07).

## Feasibility (research of 2026-12-09, Horizon `18bf2b72be`)

Idols uses no Horizon call that is marked `Not on wasm`. The full table with the calls is in `design.md`, "Feasibility".
In short:

- **No mixins and no internals.** The manifest has the `mixins` pin of the native build but no `[[native.mixin]]`
  (`../horizon-idols/horizon-mod.toml:18-21`).
- **Native links to other mods:** only CUI. No link to JEA, JEI or any other mod in `Cargo.toml` or `src/`. The links to
  Grief Protection, Carry, Craftorio Spawn and Knockout are commands and ids, not code
  (`../horizon-idols/src/game/land.rs:10-13`, `../horizon-carry/src/config.rs:39`, `../horizon-spawn/src/idol.rs:31`).
- **Proven on wasm by our shipped wasm mods:** config files, attachments, payloads, commands, mod data files, creative
  tab contents, particles, `Mutex` statics and atomics (Carry, Armed Villagers, Grief Protection).
- **Offered on wasm, not yet used by any mod of ours on wasm:** block, block entity, item and menu parts, the item
  capability, `MenuReplace`, structure types, model loaders, block tint sources, screen backgrounds. The engine's own
  wasm tests cover block parts, block entity parts, capabilities and `MenuReplace`; its docs say structure types work
  in `mod.wasm`. Model loaders and tint sources have no wasm test. So the work starts with a spike (task 1).
- **The blocker is CUI only**, and it has a plan: the core crate (`../horizon-ui/openspec/changes/cui-core-crate/`).

## What changes

- **A new repository** `horizon-idols-wasm` (this folder, `git init`, LGPL-3.0-or-later files of `horizon-idols`). The
  mod id stays `craftorio_idols`, the name stays "Craftorio Idols", so the save data (`horizon-mod-data/craftorio_idols/`,
  `../horizon/crates/horizon-mod-vocab/src/host/config.rs:183-188`), the block ids, the attachments and the pack stay the
  same. The version goes to `0.2.0` (`decisions.md:1040`).
- **Ported as it is:** the game rules, the looks, the menu, the fuel, the swap, the guard, the world's altars, the
  names, the commands, the config, the art and its generator (`tools/`, `art-source/`), the tests, the docs. A copy of
  `horizon-idols` at one recorded commit; no rewrite.
- **Changed:**
  - `Cargo.toml`: the CUI core with `default-features = false`; `horizon-mod.toml`: no `[native]`, no
    `[dependencies]`.
  - `src/lib.rs`: forwards each hook of the core's `hooks::FORWARDS`; CUI's ids are `Ids::of("craftorio_idols")`.
  - The lang files get the core's `craftorio_ui.*` keys (`tools/lang.py`).
  - `Makefile`: `make wasm` builds the `.hmod`; `make check` as today.
  - `README.md`, `docs/INSTALL.md`, `AGENTS.md`: one wasm file, no CUI, no compile, no trust step.
- **Outside this repository** (each in its own repository, as its own commits):
  - `../horizon-ui`: the change `cui-core-crate`, tasks 2 to 4 (the core crate). Its task 1.1 points at the spike of
    `idols-wasm`; the spike of this change replaces it.
  - `../craftorio-launcher`: the one-mod wasm build that stages sibling path crates (`scripts/horizon-wasm-mod.sh`,
    used by `scripts/horizon-mods.sh`), and a check that no mod id is listed twice in `mods.toml`.
  - `../horizon-server/mods.toml`: at the switch, `craftorio_idols` moves from `[[native]]` (`mods.toml:31-34`) to
    `[[wasm]]` with `checkout = "../horizon-idols-wasm"`.
  - `../horizon-idols`: frozen from the copy's commit; closed at the switch (open question 2).
- **Checks:** unit tests as today; an in-game parity check of every feature against the native mod; an old world;
  the native CUI mods on the same client; the timing of the hot hooks.

## Never both

The native and the wasm Idols have the same id. They must never be loaded together: the game refuses a second mod with
the same id (`../horizon/crates/horizon-mod-package/src/dependencies.rs:378-382`), and both would register the same
`craftorio_idols:*` content. `mods.toml` names `craftorio_idols` once; a new check in craftorio-launcher refuses a
second entry. A test client for the wasm mod is built without the native Idols.

## Non-goals

- No change of the rules, the menu or the look. A player sees the same Idols.
- No new feature during the port (totem, off switch, player idol). They come after the switch, here.
- No native build from this repository, and no feature flag for one.
- No change in Knockout, Curios, Iron Chests or the native `craftorio_ui` (beyond `cui-core-crate`).
- No publishing: a public repository, a GitHub release, Horizon's registry. Each needs the owner's yes.
- The GitHub repository and the agents' sync are the main session's (see "Outside this change" in `tasks.md`).

## Horizon

- **No Horizon change is needed**, if the spike finds no gap. A gap found by the spike stops the work, and the owner
  decides; the mod-side workaround for each likely gap is in `design.md`, "If the spike finds a gap".
- **Put off, already decided** (`decisions.md:1036-1042`): `/modprofile` measures only native mods
  (`../horizon/docs/modding/src/how-to/native-mods/15-measuring-mod-calls.md:26`). Workaround: the server's mean tick
  time (MSPT) of the same scene, native against wasm. A row in `../craftorio-launcher/docs/horizon-fork.md`.

## Open questions for the owner

The answers of 2026-12-07 hold and are not asked again: version `0.2.0`; at most +0.5 ms mean MSPT per scene and no new
tick over 50 ms; CUI from the sibling checkout now; the build script in craftorio-launcher; no world converter.

1. **History.** Start with a plain copy of `horizon-idols` at one commit, or bring its git history over?
   Recommended: a plain copy; `NOTICE.md` and the first commit name the source commit, and the history stays in the
   archived `horizon-idols`. A merge of the history (`--allow-unrelated-histories`) keeps `git blame`, but mixes
   two layouts in one log.
2. **The native repository during the move.** Recommended: frozen from the copy's commit. A fix that must go to the
   dev server before the switch goes to both repositories the same day (task 9.1 compares them). After the switch,
   `horizon-idols` gets a README line "moved to horizon-idols-wasm" and is archived on GitHub (the main session).
3. **The art.** Recommended: copy `tools/` and `art-source/` here; this repository becomes the one place for the art.
   A shared generator in a third repository would be one more thing to keep in step for a frozen mod.
4. **The name later.** Keep `horizon-idols-wasm` after the switch, or rename it to `horizon-idols` once the old one is
   archived (GitHub redirects the old name)? Recommended: keep the name until publishing; decide the public name then.
5. **If `cui-core-crate` is late.** Recommended: wait for it (new CUI features then reach both kinds, as decided
   2026-12-07). The other way, a copy of the needed CUI files in `src/ui/`, unblocks the port but forks CUI.
6. **The switch.** Recommended: one release that removes the native Idols from the engine and the client and adds the
   wasm `.hmod`, after tasks 5 to 7 pass; then a check on the dev server with the world it has.
