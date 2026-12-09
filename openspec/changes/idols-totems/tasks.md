# Tasks: the straw totem and the wither totem

Start after the owner answers the open questions of `proposal.md`; change the plan first where an answer changes it.
Each task ends with its check. `make check` passes after each task; files stay at most 400 lines; `cargo fmt`,
`cargo clippy --all-targets -- -D warnings` and the tests stay clean. Long shell work goes into a script in your own
scratchpad subfolder, run with a short `bash <file>`. `../horizon` stays clean.

"In game" is a scratch home under `../horizon-work/`, a native client from craftorio-launcher's
`scripts/horizon-native-client.sh` with `../horizon-ui` only and Idols' `.hmod` (`make wasm OUT=<folder>`) in
`horizon-mods/` (`AGENTS.md`, "Building and testing"). A **remote client** is a second client in its own home that joins
over LAN. After each launch and join check `horizon-ctl screen`; on `"missing-mods"` or a disconnect after the join, use
the same build on both sides or a fresh world, and stop with a message that names the mods. Screenshots go to
`../horizon-work/screenshots/<NN>-idols-totems/` (the next free `NN`).

## 1. Probes (before everything else)

- [ ] 1.1 A throwaway branch with a test item and no menus. Check each in game, with a remote client, and write the
      answers into `design.md` ("Horizon"):
      a) `use_duration` > 0 on our item: the remote client holds it for 80 ticks, `living_entity_use_item_tick` runs on
      the server, `living_entity_use_item_stop` comes at a release, with the ticks left;
      b) `living_release_using_item` on the server ends the use on the remote client too;
      c) `minecraft:custom_model_data` select shows two models on our item;
      d) `minecraft:composite` with a `minecraft:special` wither skeleton head draws in the hand, slot and on the ground;
      e) `compute_fov_modifier` reaches the WebAssembly mod and changes the view;
      f) `prepare_item_craft` can read the grid's straw totem.
      Each failure: take the way out of the table in design.md, or stop and report if it needs Horizon.

## 2. The items (spec `totem-item`)

- [ ] 2.1 `W/src/pocket/data.rs`: a stack's `charge`, `bound`, `home` in and out of `minecraft:custom_data`; the lore
      lines. Check: unit tests: an empty stack, each key, wrong types, round trips.
- [ ] 2.2 The two items, their recipes, the texts in en, ru, uk (`tools/lang.py`). Check: a test finds each key in the
      three files; in game: both crafts; a totem does not stack and does not burn in a furnace.
- [ ] 2.3 `W/tools/pocket.py` (and its tests in `tools/tests/`): the cross, the unbound tuft, a model for each look, the
      wither totem, `items/*.json`. Check: a test that each row of `looks.json` has its case and model and that the
      output is committed; in game: screenshots of the unbound totem, three bound looks and the wither totem in the
      slot, in both hands, in third person and on the ground.
- [ ] 2.4 The wither recipe keeps the charge (`W/src/game/pocket/craft.rs`), or the note of design D2 if probe 1.1f
      failed. Check in game: a charged straw totem gives a wither totem with that charge.

## 3. Binding and the menu (specs `totem-binding`, `totem-charge`)

- [ ] 3.1 `W/src/cost.rs`, `W/src/list.rs`: the start `From` (design D6). Check: the tests of the idols stay green; new
      tests: the price and the list from a spot, in the same and in another dimension, with the factor.
- [ ] 3.2 The confirm screen (`W/src/pocket/confirm.rs`, `W/src/game/pocket/bind.rs`, the branch in
      `W/src/game/block.rs`). Check: unit tests of what the screen shows (unbound, bound to another idol, the same
      idol, a departure idol); in game: bind, cancel, close, bind anew; a wither totem opens the idol's menu.
- [ ] 3.3 The menu without a block and its session (`W/src/game/pocket/menu.rs`, `W/src/pocket/view.rs`). Check: unit
      tests of the widgets of both totems; in game: open in the air and on a block, close when the totem leaves the
      hand; `menu_closed` ends the session.
- [ ] 3.4 Charging: the emerald chooser and the levels chooser (split of `W/src/pour.rs`). Check: unit tests of the
      room and the sums; in game in both modes and in creative; a write that fails gives back the emeralds or the
      levels (a unit test of the order).
- [ ] 3.5 The wither list with the house (design D10): the sprites, the row, the presses, the header and the hint.
      Check: unit tests of `card::pressed` with `home_<id>` and of the row widths (the card and the three small
      buttons fit `INNER`); in game: set, move, clear the home; a screenshot of the list in en, ru and uk; the idols'
      own list looks as before (a screenshot beside an old one).
- [ ] 3.6 A broken bound idol and a rename (design D3). Check in game: break it; the totem says the idol is gone, is
      unbound and keeps its charge; a rename shows in the tooltip within a second.

## 4. The cast (spec `totem-cast`)

- [ ] 4.1 `W/src/pocket/channel.rs`: the steps, the move and hurt rules, the click under 6 ticks. Check: unit tests for
      each cancel and for each setting off.
- [ ] 4.2 The split of `travel::go` (design D8) and the jump of a totem. Check: the idols' tests stay green; in game: a
      jump between idols as before; a straw jump in the same dimension, from the Nether, into a chunk that is not loaded.
- [ ] 4.3 The channel from the menu and by holding (`W/src/game/pocket/cast.rs`, the item parts). Check in game with a
      remote client: 4 seconds then the jump; a click opens the menu; each cancels it: a step, a jump, a zombie's hit,
      a hit on a shield, letting go, another slot, death; nothing is paid then.
- [ ] 4.4 The view, the bar, the sounds and particles (`W/src/game/pocket/fov.rs`, `with_hud()`, the forwards). Check:
      `src/tests/forwards.rs` finds the two new forwards; in game: screenshots of the start, the middle and a cancel
      (the view comes back, the bar goes).
- [ ] 4.5 The cooldown and the six settings. Check: `src/tests/config.rs` for each new key and its range; in game: a
      second straw totem waits, a wither totem does not; the settings file changes the time and the cancels.

## 5. Finish

- [ ] 5.1 README and `AGENTS.md` (the new files). `make check`; `openspec validate idols-totems --strict`.
- [ ] 5.2 With Knockout, Carry and Grief Protection on a test server: a downed player and full hands start nothing; a
      player who goes down during a channel stays; a home in another player's claim works. Then without the three mods.
- [ ] 5.3 Stop the games and the server; remove the test homes. Ship (the main session); then archive the change.
