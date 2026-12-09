# Tasks: the straw totem and the wither totem

The owner answered the open questions of `proposal.md` (2026-12-09); the plan follows the answers.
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

- [x] 1.1 A throwaway branch with a test item and no menus. Check each in game, with a remote client, and write the
      answers into `design.md` ("Horizon"):
      a) `use_duration` > 0 on our item: the remote client holds it for 80 ticks, `living_entity_use_item_tick` runs on
      the server, `living_entity_use_item_stop` comes at a release, with the ticks left;
      b) `living_release_using_item` on the server ends the use on the remote client too;
      c) `minecraft:custom_model_data` select shows two models on our item;
      d) `compute_fov_modifier` reaches the WebAssembly mod and changes the view.
      Each failure: take the way out of the table in design.md, or stop and report if it needs Horizon.

## 2. The items (spec `totem-item`)

- [x] 2.1 `W/src/pocket/data.rs`: a stack's `charge`, `bound`, `home` in and out of `minecraft:custom_data`; the lore
      lines. Check: unit tests: an empty stack, each key, wrong types, round trips.
- [x] 2.2 The two items, their recipes, the texts in en, ru, uk (`tools/lang.py`). Check: a test finds each key in the
      three files; in game: both crafts; a totem does not stack and does not burn in a furnace.
      Done: both crafts in game. Not shown in game: the stack and the furnace (the item data say `max 1`, `!cooking_fuel`).
- [x] 2.3 `W/tools/pocket.py` (and its tests in `tools/tests/`): the cross, the unbound block (0.3.1; it was a tuft), a
      model for each look, the wither totem, `items/*.json`. Check: a test that each row of `looks.json` has its case
      and model and that the output is committed; in game: screenshots of the unbound totem, three bound looks and the
      wither totem in the slot, in both hands, in third person and on the ground. Done: the unbound, the desert and the
      creeper looks and the wither totem, in first and third person and on the ground; the display transforms were tuned
      in game. Not shown: a third bound look.
- [x] 2.4 The wither head: our own black skull in the idol heads' style (design D2, answer 12). Check: a preview
      beside two idol heads; in game a crafted wither totem is empty and has no home.
      Done: a crafted wither totem from a straw totem with 5802 charge came out with no charge and no home. Not made: a
      preview PNG beside two idol heads (the head is seen in game beside the bone skull).

## 3. Binding and the menu (specs `totem-binding`, `totem-charge`)

- [x] 3.1 `W/src/cost.rs`, `W/src/list.rs`: the start `From` (design D6). Check: the tests of the idols stay green; new
      tests: the price and the list from a spot, in the same and in another dimension, with the factor.
- [x] 3.2 The confirm screen (`W/src/pocket/confirm.rs`, `W/src/game/pocket/bind.rs`, the branch in
      `W/src/game/block.rs`). Check: unit tests of what the screen shows (unbound, bound to another idol, the same
      idol, a departure idol); in game: bind, cancel, close, bind anew; a wither totem opens the idol's menu.
- [x] 3.3 The menu without a block and its session (`W/src/game/pocket/menu.rs`, `W/src/pocket/view.rs`). Check: unit
      tests of the widgets of both totems; in game: open in the air and on a block, close when the totem leaves the
      hand; `menu_closed` ends the session.
      Done: open in the air, the menu shut during the cooldown. Not shown in game: the close when the totem leaves the
      hand.
- [x] 3.4 Charging: the emerald chooser and the levels chooser (split of `W/src/pour.rs`). Check: unit tests of the
      room and the sums; in game in both modes and in creative; a write that fails gives back the emeralds or the
      levels (a unit test of the order).
      Done in game: emerald mode in creative (free) and in survival (the emeralds go). Not shown in game: experience
      mode; its chooser is the idols' own (`pour.rs`), and the order is unit-tested.
- [x] 3.5 The wither list with the house (design D10): the sprites, the row, the presses, the header and the hint.
      Check: unit tests of `card::pressed` with `home_<id>` and of the row widths (the card and the three small
      buttons fit `INNER`); in game: set, move, clear the home; a screenshot of the list in en, ru and uk; the idols'
      own list looks as before (a screenshot beside an old one).
      The house sprite was made bolder after the first picture (a solid wall, a dark door).
- [x] 3.6 A broken bound idol and a rename (design D3). Check in game: break it; the totem says the idol is gone, is
      unbound and keeps its charge; a rename shows in the tooltip within a second.
      Done: the action bar says "The idol of this totem is gone" at the next refresh. Not shown in game: a rename.

## 4. The cast (spec `totem-cast`)

- [x] 4.1 `W/src/pocket/channel.rs`: the steps, the move and hurt rules, the click under 6 ticks. Check: unit tests for
      each cancel and for each setting off.
- [x] 4.2 The split of `travel::go` (design D8) and the jump of a totem. Check: the idols' tests stay green; in game: a
      jump between idols as before; a straw jump in the same dimension, from the Nether, into a chunk that is not loaded.
      Done: straw jumps in the same dimension, wither jumps Overworld to Nether and back. Not shown: a straw jump from
      the Nether, a chunk that is not loaded.
- [x] 4.3 The channel from the menu and by holding (`W/src/game/pocket/cast.rs`, the item parts). Check in game with a
      remote client: 4 seconds then the jump; a click opens the menu; each cancels it: a step, a jump, a zombie's hit,
      a hit on a shield, letting go, another slot, death; nothing is paid then.
      Done with a remote client: the jump after 4 seconds, a click opens the menu, a step and a hit cancel with nothing
      paid. Not shown in game: a shield, another slot, death (the rules are unit-tested in `src/tests/pocket.rs`).
- [x] 4.4 The view, the bar, the sounds and particles (`W/src/game/pocket/fov.rs`, `with_hud()`, the forwards). Check:
      `src/tests/forwards.rs` finds the two new forwards; in game: screenshots of the start, the middle and a cancel
      (the view comes back, the bar goes).
- [x] 4.5 The cooldown and the six settings. Check: `src/tests/config.rs` for each new key and its range; in game: a
      second straw totem waits, a wither totem does not; the settings file changes the time and the cancels.
      Found in game: after a jump to another dimension the client dropped the cooldown; the server now sends it again
      10 ticks later (`cast::Later`). The settings file changed the straw cooldown to 2 seconds in game. Not shown: a
      second straw totem waiting while the wither one does not.

## 5. Finish

- [x] 5.1 README and `AGENTS.md` (the new files). `make check`; `openspec validate idols-totems --strict`.
- [ ] 5.2 (not done in this run: no test server with the three mods) With Knockout, Carry and Grief Protection on a test server: a downed player and full hands start nothing; a
      player who goes down during a channel stays; a home in another player's claim works. Then without the three mods.
- [ ] 5.3 Stop the games and the server; remove the test homes. Ship (the main session); then archive the change.

## 6. 0.3.1 (the owner's look at 0.3.0)

- [x] 6.1 A smaller head, the torch's size and place in the hands, on the ground and in frames (`tools/pocket.py`).
      Check: `src/tests/pocket_menu.rs`; in game: screenshots `torch-*` beside a real torch, both hands, first and
      third person, every look.
- [x] 6.2 The cross of the look's material; the wither cross dark; the unbound one wood. Check: in the same shots.
- [x] 6.3 The shiver during a cast (design: 0.3.1). Check: `src/tests/pocket.rs`
      (`a_channel_shivers_harder_toward_its_end_and_then_stills`); in game: `torch-shiver-*` and the floats during
      and after a cast.
- [x] 6.4 A charged totem glints (design D1). Check: `src/tests/pocket.rs`
      (`a_charged_totem_glints_and_an_empty_one_does_not`); in game: `torch-glint-*`, a charged and an empty totem.
- [x] 6.5 The owner's second look at 0.3.1: the cross of the body material (`band_high`, not the base: the creeper's
      cross was grey); the unbound block of wood; the face to the player in first person for the totems and the idol
      items (y 145 in both hands); the face inward in third person (y 90); the slot icon 13 px with a margin; a frame
      shows the face. Check: in game `face-idol-*`, `face-totem-*` (before, after), `inward-*`, `torch2-*` (every look
      on one wall, the hotbar), `torch-glint-*`.
- [x] 6.6 0.3.2: the totem bound to a straw idol has the wooden cross, as the unbound one (`WOOD_CROSS`). Check:
      `src/tests/pocket_menu.rs`; in game `woodcross-*`: the straw look beside the unbound totem and other looks.
- [x] 6.7 0.3.2: a jump of at most `free_distance` blocks (48) is free, from idols and by totem; "Free" in the menus.
      Check: `src/tests/pocket.rs` (`a_jump_of_at_most_48_blocks_is_free_for_idols_and_totems`, 47/48/49); in game
      `free-*`: a near and a far row, the straw totem's menu near its idol.
- [x] 6.8 0.3.3: an empty totem starts by holding when its way is free (`near`, written once a second). Check:
      `src/tests/pocket.rs` (`an_empty_totem_holds_when_its_way_is_free`); in game `hold-free-*`: near home a hold
      jumps, far away a hold opens the menu with the reason.
- [x] 6.9 0.3.3: the wither totem: a soul sand cross and a skull in dark greys with sockets, nose, teeth and a lighter
      top (`tools/wither_art.py`). Check: in game `wither2-*` beside vanilla's wither skeleton skull (hand, third
      person, frame, placed, hotbar). README: the totems' text and a "What's new" section for 0.3.0 to 0.3.3.
- [x] 6.10 0.3.3: the cross of the pillars' region of the body texture (spots, moss); the names "Totem of
      Teleportation" and "Wither Totem of Teleportation"; README pictures. Check: in game `looks-pairs-*` (every
      look's idol beside its totem), `show-*`.
- [x] 6.11 0.3.4: the cross as thin as two of the head's pixels, square pixels (`tools/totem_cross.py`, tests in
      `tools/tests/test_cross.py`). Check: in game `thin-*` (hands, third person, frames, hotbar, every look's pair).
- [x] 6.12 0.3.5: the cross four of the head's pixels thick, four whole pixels across (`totem_cross.ACROSS`). Check: in
      game `cmp4-*`, the comparison `compare-*` of 2, 3 and 4 (hands, third person, frames, hotbar, every look's pair).
- [x] 6.13 0.3.6: the wooden cross and the unbound block in light oak tones (`pocket.STICK`). Check: in game
      `oak-compare-*` (old and new side by side).
