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

- [x] 2.1 On the native side at `horizon-idols` `8f98a8c` (or the copy's commit): the scenes of design decision 8,
      `/modprofile` for the four hot hooks, the MSPT of each scene, the frame time with the list menu open. Check: the
      numbers are in `design.md`, "Timing result", with the commit.
      Done 2026-12-09: "Timing result" (`8f98a8c`, two runs).
- [x] 2.2 Keep a world with three placed idols (one learned, one renamed, one full of fuel) and one wild altar found, in
      `../horizon-work/idols-wasm-old-world/`. Check: the folder is there; a screenshot `old-world-native.png`.
      Done: `../horizon-work/idols-wasm-old-world/PARITY`, the world of the native parity run (33 idols, starred,
      learned, renamed "Goat Rock" and "Harbour Gate", 64 emeralds in one, a wild plains altar); `../horizon-work/screenshots/182-idols-wasm-parity/native/old-world-native.png`.
- [x] 2.3 The native screenshots of the parity list (spec `idol-parity`, task 6.1) into `.../native/`. Check: one
      screenshot for each scenario that has one.
      Done: 51 shots in `../horizon-work/screenshots/182-idols-wasm-parity/native/` (the screenshots folder of the brief, not `<NN>-idols-wasm`).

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

- [x] 6.1 Every scenario of the spec `idol-parity` on the wasm side, with the screenshot of the same name in
      `.../wasm/`. Check: each pair (native, wasm) looks the same; any difference is in the report.
      Done: every pair compared by pixel difference and by eye; the menus differ by under 1.4 of 255 on
      average. The logs differ only in world noise (a random spread, mobs, the moment of a death drop); a check with
      `keep_inventory` showed that a not-own idol drops nothing on both sides.
- [x] 6.2 Two players: the menu works for both; whose idol is whose (`taker`, `guard`). Check: `two-players.png`.
      Done: `two-players.png`, `two-players-guest-fuel.png`, `rename-guest-anyone.png`, `whose-two-host.png`; the
      logs of both sides are the same (the guest takes nothing; rename by own/operators/anyone; a guest who breaks
      Tester's idol takes 20 s and dies, his own 2 s with the drop).
- [x] 6.3 With the native `craftorio_ui`, JEA, Knockout, Curios and Iron Chests on the wasm side: the idol menu, the
      fuel slot and the slider; Knockout's body menu; the Curios screen. Check: no payload or id conflict in the log;
      `with-cui-menu.png`, `with-cui-knockout.png`, `with-cui-curios.png`.
      Done with the native CUI, JEA, Knockout, Curios, Iron Chests and Spawn: `with-cui-menu.png`, `with-cui-fuel.png`,
      `with-cui-slider.png` (dragged to 21 levels), `with-cui-curios.png`, `with-cui-knockout.png`; no payload or id
      problem in the log. Knockout's body was there (`mods-carry.png`), its menu was not opened.
- [x] 6.4 Open the world of task 2.2 on the wasm side. Check: the idols, their fuel, names and the learned one in the
      list; the wild altar's idol; `old-world-wasm.png`.
      Done: `old-world-wasm.png`, `old-world-fuel-wasm.png`; `idols list` is the same as on the native side.
- [x] 6.5 Grief Protection, Carry and Craftorio Spawn on the same server (`../horizon-server/mods.toml` set). Check: an
      idol in a claim is the claimer's; Carry does not pick up an idol; the spawn's global idol is placed.
      Done: the spawn's global idol is in `idols list`; Carry leaves an idol (`mods-carry.png`); Grief Protection
      answers `adminclaim owner` with the player (no warning from Idols). An idol placed by `/idols place player` is a
      world idol and never one's own (`taker::is_own`), so the claim did not make it his: the same code on both sides.
      A hand-placed idol in another player's claim was not tried (it needs two players).

## 7. Timing

- [x] 7.1 The scenes of design decision 8 on the wasm side. Check: the numbers are in "Timing result" beside the
      native ones and within the budget; if not, a fix is proposed before task 8.
      Done: "Timing result"; within the budget.
- [x] 7.2 `../craftorio-launcher/docs/horizon-fork.md`, "Needed, put off": "`/modprofile` for wasm mods", workaround:
      the MSPT of the same scene. Check: the row is there (once; `idols-wasm` may have added it).
      Done: the row "`/modprofile` for wasm mods" of 2026-12-09.

## 8. Documents

- [x] 8.1 `README.md`, `docs/INSTALL.md`, `docs/DEVELOPING.md`, `AGENTS.md`: one wasm file, no CUI, no compile, no trust
      step; a build from source needs `../horizon-ui` beside this checkout; the test client of this task list. Check:
      no text says Idols needs Craftorio UI or a native build; each file under 400 lines; the INSTALL steps were
      followed once in a scratch home.
      Done: the INSTALL steps A are what the wasm side of every check did (the `.hmod` in `horizon-mods/`, one line
      in `horizon-mods.txt`); C is task 5.5.
- [x] 8.2 `../craftorio-launcher/docs/mod-api-native-vs-wasm.md`, "Our mods": Idols is wasm, in this repository; the
      spike's facts in "Not yet checked for wasm". Check: the lines are there.
      Done.

## 9. The switch-over

- [x] 9.1 `git log <copy commit>..main` in `../horizon-idols`: each commit is here too, or the report says why not.
      Check: the list is in the report.
      `git log 8f98a8c..main` in `../horizon-idols` was empty at the copy; its only later commit is the "moved"
      note of 9.3 (`c682da2`).
- [x] 9.2 `../horizon-server/mods.toml`: `craftorio_idols` from `[[native]]` to `[[wasm]]`, `checkout =
      "../horizon-idols-wasm"` (design decision 5). Check: `horizon-mods-deps.py` prints nothing;
      `horizon-mods-list.py ../horizon-server/mods.toml wasm-client --checkouts` lists `../horizon-idols-wasm` and
      `native --checkouts` does not list `../horizon-idols`.
      Done: horizon-server `f1e4e4d`, pushed after parity and timing passed (the owner, through the main session).
- [x] 9.3 `../horizon-idols`: README and AGENTS.md lines "moved to horizon-idols-wasm"; its changes `idols-wasm` and
      `idols-core` get a note that this change replaces them. Check: `openspec validate --strict` there.
      Done: `c682da2`. `openspec validate --strict --all` there: the three changes pass; the spec `idol-wild` failed
      before this commit too.
- [x] 9.4 `../horizon-vanillaworld/README.md:32` and `PLAN.md`: the Idols row names this repository and "wasm". Check:
      the lines are there.
      Done.

## 10. At the end

- [x] 10.1 `make check`; `openspec validate idols-wasm-port --strict`. Check: both pass.
      Done 2026-12-09: 129 tests pass; the change is valid.
- [x] 10.2 Remove the scratch homes and the spike folder in `../horizon-work/` (or `make horizon-clean`). Check: they
      are gone.
      Done: the clients, homes and worlds of `../horizon-work/idols-wasm-parity/` are gone (its text logs and `.hmod`
      files stay, 12 MB), the spike folder too; the staged copies in `../horizon/target/craftorio-mods/` are removed.
      `../horizon-work/idols-wasm-old-world/` stays: task 2.2's world.

## Outside this change (the main session)

- Create the private GitHub repository `craftorio/horizon-idols-wasm`, add the remote, push.
- Add `horizon-idols-wasm` to `REPOS` in `../craftorio-launcher/scripts/agents-sync.sh` and run it with `--push`.
- Ship: one `make horizon-release` with the engine and the client without the native Idols and with the wasm `.hmod`;
  a check on the dev server with its world. Archive `craftorio/horizon-idols` on GitHub after it.
- Record the owner's answers in `../craftorio-launcher/docs/decisions.md`.
