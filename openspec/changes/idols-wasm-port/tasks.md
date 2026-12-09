# Tasks: Craftorio Idols as a WebAssembly mod, in a repository of its own

Each task ends with its check. From task 3 on, `make check` passes after each task. Files are at most 400 lines;
`cargo fmt`, `cargo clippy --all-targets -- -D warnings` and the tests stay clean. Long shell work goes into a script in
your own scratchpad subfolder, run with a short `bash <file>`. `../horizon` stays clean (only its `target/`). Start after
the owner answers the open questions; update the plan first where an answer changes it.

"In game" means a scratch home under `../horizon-work/`, a native client from
`../craftorio-launcher/scripts/horizon-native-client.sh`. The **native side** is built with `../horizon-ui
../horizon-idols`. The **wasm side** is built with `../horizon-ui` only (never with `../horizon-idols`: the same mod
id), and Idols' `.hmod` is in the home's `horizon-mods/` (with `mod.craftorio_idols:true` in `horizon-mods.txt`). An
operator player, a fresh world unless the task says otherwise. A second player is a second client in its own scratch
home that joins over LAN. After each launch and join, check `horizon-ctl screen`; on `"missing-mods"` (or a disconnect
after the join) use the same mods on both sides or a fresh world; a script stops with a message that names the mods
and never waits silently. Screenshots go to `../horizon-work/screenshots/<NN>-idols-wasm/` (the next free `NN`).

## 1. The spike (before everything else)

- [x] 1.1 Scratch copies of `horizon-ui` and `horizon-idols` in `../horizon-work/idols-wasm-spike/`, changed as design
      decision 1 says. Check: `git status` is clean in both repositories and in `../horizon`.
- [x] 1.2 Build the copy of Idols as wasm. Check: the report has the errors by kind and the size of `mod.wasm`.
- [x] 1.3 Load it on the wasm side. Check: no refusal in the log; screenshots `spike-creative.png`, `spike-fox-ears.png`
      (the tall loader), `spike-savanna-pig.png` (the tint), `spike-wild-altar.png` (a structure type). Done
      2026-12-09: the tall loader is the witch's (`spike-witch-hat.png`), see "Spike result".
- [x] 1.4 Write "Spike result" in `design.md` (kind, count, fix). Stop and report to the owner if a fix needs a Horizon
      change or one of the workarounds of "If the spike finds a gap". Check: `openspec validate idols-wasm-port --strict`.

## 2. The native baseline

- [ ] 2.1 On the native side at `horizon-idols` `8f98a8c` (or the copy's commit): the scenes of design decision 8,
      `/modprofile` for the four hot hooks, the MSPT of each scene, the frame time with the list menu open. Check: the
      numbers are in `design.md`, "Timing result", with the commit.
- [ ] 2.2 Keep a world with three placed idols (one learned, one renamed, one full of fuel) and one wild altar found, in
      `../horizon-work/idols-wasm-old-world/`. Check: the folder is there; a screenshot `old-world-native.png`.
- [ ] 2.3 The native screenshots of the parity list (spec `idol-parity`, task 6.1) into `.../native/`. Check: one
      screenshot for each scenario that has one.

## 3. The repository

- [x] 3.1 Copy `horizon-idols` at one commit into this repository, as design decision 3 says. Write `HORIZON_COMMIT`
      (the commit `../horizon` is on). Check: `diff -r` against the source shows only the files left out; the commit
      message names the source commit.
- [x] 3.2 `NOTICE.md` and `assets/craftorio_idols/notice.md`: a line "Moved from craftorio/horizon-idols at `<sha>`".
      Check: `scripts/license-copies.sh` passes.
- [x] 3.3 `make hooks`; `make check` as it is (still the native manifest). Check: it passes here as in the source.
      Note: macOS make does not take the `PATH` of the Makefile for the commands it runs itself; run it with
      `~/.cargo/bin` on `PATH` (the same in the source).

## 4. CUI core and the build (other repositories)

- [x] 4.1 `../horizon-ui`: the change `cui-core-crate` to its task 3.4 (its task 1.1 is done by task 1 here). Check:
      its tasks 2 and 3 are ticked; Knockout, Curios and Iron Chests build unchanged (its task 5.1).
      Done by `cui-core-crate` (78572ea..2b8c6de): its tasks 2 to 5 are ticked.
- [x] 4.2 `../craftorio-launcher/scripts/horizon-wasm-mod.sh` (design decision 4); `scripts/horizon-mods.sh` calls it.
      Check: the `.hmod` of Carry and Held Lights is the same as before (`cmp`, or its `[wasm] sha512`); `bash -n` and
      `shellcheck` are clean.
      Done 2026-12-09 (craftorio-launcher 0f53f78): Carry and Held Lights give the same `.hmod` as the old way (`cmp`).
- [x] 4.3 `../craftorio-launcher/scripts/horizon-mods-deps.py`: a line for a mod id listed twice. Check: a test copy of
      `mods.toml` with `craftorio_idols` in `[[native]]` and `[[wasm]]` prints the line and exits 1; the real file
      prints nothing.
      Done 2026-12-09 (craftorio-launcher 8bdddaf): "craftorio_idols is listed 2 times (native, wasm): list it once", exit 1.

## 5. The move to wasm

- [x] 5.1 `Cargo.toml`: `craftorio_ui = { package = "craftorio-ui", path = "../horizon-ui", default-features = false }`;
      version `0.2.0`. `horizon-mod.toml`: no `[native]`, no `[dependencies]`, the top comment says WebAssembly, version
      `0.2.0`. Check: `make check`.
      Done (17ca83f) without `default-features = false`: the crate has no Cargo features (`cui-core-crate`, after
      the spike), and on wasm32 it has no native mod.
- [x] 5.2 `src/lib.rs`: the forwards of design decision 2. Check: `make check`; `src/lib.rs` under 300 lines, or the
      forwards are in `src/forward.rs`.
      Done: `src/lib.rs` has 283 lines.
- [x] 5.3 `src/tests/forwards.rs`: each name of the core's `hooks::FORWARDS` has a call. Check: it passes; with one
      forward taken out it fails and names the hook.
      Done: with `screen_room` taken out it fails with `src/lib.rs does not forward the CUI hooks ["screen_room"]`.
- [x] 5.4 `tools/lang.py`: the core's `craftorio_ui.*` keys (without `craftorio_ui.demo.*`) in en, ru, uk; a Rust test
      against `craftorio_ui::lang::core()`. Check: `make declare`; `tools/idols.py --check .` is clean; the test fails
      with one key taken out of `ru_ru.json`.
      Done (4d4c67d): the test is `cui_texts_are_in_the_lang_files` in `src/tests/forwards.rs`; without
      `craftorio_ui.cancel` in `ru_ru.json` it fails, and `tools/idols.py --check .` says the file differs.
- [x] 5.5 `Makefile`: `make wasm OUT=<dir>` calls `../craftorio-launcher/scripts/horizon-wasm-mod.sh`;
      `scripts/license-copies.sh` keeps its check. Check: it writes `craftorio_idols.hmod`; `git status` stays clean
      (no `mod.wasm`, no `[wasm]` in the checkout); `mod.wasm` size in the report.
      Done (f11243c): `mod.wasm` 15.9 MB, `craftorio_idols.hmod` 5.1 MB; a build takes about 3 minutes.

## 6. The wasm mod in game

- [ ] 6.1 Every scenario of the spec `idol-parity` on the wasm side, with the screenshot of the same name in
      `.../wasm/`. Check: each pair (native, wasm) looks the same; any difference is in the report.
- [ ] 6.2 Two players: the menu works for both; whose idol is whose (`taker`, `guard`). Check: `two-players.png`.
- [ ] 6.3 With the native `craftorio_ui`, JEA, Knockout, Curios and Iron Chests on the wasm side: the idol menu, the
      fuel slot and the slider; Knockout's body menu; the Curios screen. Check: no payload or id conflict in the log;
      `with-cui-menu.png`, `with-cui-knockout.png`, `with-cui-curios.png`.
- [ ] 6.4 Open the world of task 2.2 on the wasm side. Check: the idols, their fuel, names and the learned one in the
      list; the wild altar's idol; `old-world-wasm.png`.
- [ ] 6.5 Grief Protection, Carry and Craftorio Spawn on the same server (`../horizon-server/mods.toml` set). Check: an
      idol in a claim is the claimer's; Carry does not pick up an idol; the spawn's global idol is placed.

## 7. Timing

- [ ] 7.1 The scenes of design decision 8 on the wasm side. Check: the numbers are in "Timing result" beside the
      native ones and within the budget; if not, a fix is proposed before task 8.
- [ ] 7.2 `../craftorio-launcher/docs/horizon-fork.md`, "Needed, put off": "`/modprofile` for wasm mods", workaround:
      the MSPT of the same scene. Check: the row is there (once; `idols-wasm` may have added it).

## 8. Documents

- [ ] 8.1 `README.md`, `docs/INSTALL.md`, `docs/DEVELOPING.md`, `AGENTS.md`: one wasm file, no CUI, no compile, no trust
      step; a build from source needs `../horizon-ui` beside this checkout; the test client of this task list. Check:
      no text says Idols needs Craftorio UI or a native build; each file under 400 lines; the INSTALL steps were
      followed once in a scratch home.
- [ ] 8.2 `../craftorio-launcher/docs/mod-api-native-vs-wasm.md`, "Our mods": Idols is wasm, in this repository; the
      spike's facts in "Not yet checked for wasm". Check: the lines are there.

## 9. The switch-over

- [ ] 9.1 `git log <copy commit>..main` in `../horizon-idols`: each commit is here too, or the report says why not.
      Check: the list is in the report.
- [ ] 9.2 `../horizon-server/mods.toml`: `craftorio_idols` from `[[native]]` to `[[wasm]]`, `checkout =
      "../horizon-idols-wasm"` (design decision 5). Check: `horizon-mods-deps.py` prints nothing;
      `horizon-mods-list.py ../horizon-server/mods.toml wasm-client --checkouts` lists `../horizon-idols-wasm` and
      `native --checkouts` does not list `../horizon-idols`.
- [ ] 9.3 `../horizon-idols`: README and AGENTS.md lines "moved to horizon-idols-wasm"; its changes `idols-wasm` and
      `idols-core` get a note that this change replaces them. Check: `openspec validate --strict` there.
- [ ] 9.4 `../horizon-vanillaworld/README.md:32` and `PLAN.md`: the Idols row names this repository and "wasm". Check:
      the lines are there.

## 10. At the end

- [ ] 10.1 `make check`; `openspec validate idols-wasm-port --strict`. Check: both pass.
- [ ] 10.2 Remove the scratch homes and the spike folder in `../horizon-work/` (or `make horizon-clean`). Check: they
      are gone.

## Outside this change (the main session)

- Create the private GitHub repository `craftorio/horizon-idols-wasm`, add the remote, push.
- Add `horizon-idols-wasm` to `REPOS` in `../craftorio-launcher/scripts/agents-sync.sh` and run it with `--push`.
- Ship: one `make horizon-release` with the engine and the client without the native Idols and with the wasm `.hmod`;
  a check on the dev server with its world. Archive `craftorio/horizon-idols` on GitHub after it.
- Record the owner's answers in `../craftorio-launcher/docs/decisions.md`.
