# Design: the straw totem and the wither totem

`W/` is this repository, `V/` is `../horizon/crates/horizon-mod-vocab/src` at `HORIZON_COMMIT` (`18bf2b72`), `U/` is
`../horizon-ui` at `HORIZON_UI_COMMIT` (`2b8c6de0`). The design follows the owner's answers of the proposal (2026-12-09).

## Code layout

Several files are near the limit of 400 lines: `W/src/menu.rs` (369), `W/src/game/ui.rs` (368), `W/src/game/wild.rs`
(279), `W/src/lib.rs` (283), `W/tools/idols.py` (363). So the totems get files of their own and touch those only to call
in:

- `W/src/pocket/` (rules without the game, tested in `W/src/tests/`): `data.rs` (what a stack keeps), `price.rs`,
  `channel.rs` (the channel's steps and cancels), `view.rs` (the menu's widgets), `confirm.rs` (the binding screen).
- `W/src/game/pocket/` (the hooks' way): `item.rs` (the item parts), `menu.rs` (the menu without a block),
  `bind.rs`, `cast.rs` (the channel on the server), `fov.rs` (the client), `craft.rs`.
- `W/tools/pocket.py`: the item models.

"pocket", not "totem", in the code: the art files call the idols "totems" (`W/art-source/README.txt:1`,
`W/art-source/models/totem_body.json`).

## D1. The items and what a stack keeps

- Two items, each a file in `W/data/craftorio_idols/horizon/item/` as our other mods declare items
  (`horizon-artifacts/data/craftorio_artifacts/horizon/item/anglers_hat.json`: a template, `max_stack_size`, `rarity`).
  `straw_totem`: template `minecraft:stick`, `max_stack_size` 1, `!minecraft:cooking_fuel` (a stick burns; a charged
  totem must not). `wither_totem`: the same, `rarity` epic, `minecraft:damage_resistant` against fire and explosions
  (as the nether star).
- A stack keeps its state in `minecraft:custom_data` under the key `craftorio_idols`: `charge` (energy, an int),
  `bound` (straw: the idol's registry id, never used again for another idol, `W/src/registry.rs:67-69`), `home` (wither:
  the same kind of id). It is read and written as `W/src/look.rs:17-58` reads `minecraft:block_state`
  (`stack.components()` and a compound). `W/src/pocket/data.rs` turns a compound into a `Pocket` and back; a missing or
  wrong key reads as none.
- The look: `minecraft:custom_model_data` with one string, the look of the bound idol (`desert`, `creeper`, ... the
  rows of `W/assets/craftorio_idols/looks.json`). The mod writes it with the binding, and clears it when the binding goes.
- The tooltip: `minecraft:lore` lines, written by the server with each change of the stack: the bound idol's name (or
  "Not bound"), and the charge ("Charge: 2.5 emeralds" or "... experience", `W/src/charging.rs:120`). Lore needs no
  client hook, and it is translated on each client (`Text::translate`).
- The glint (0.3.1, the owner): a charged totem has `minecraft:enchantment_glint_override` true, an empty one has
  none. `data::patch` writes it with every write of the stack (charging, a paid jump); the inventory tick writes it
  on an old stack. A crafted totem is empty and has no glint.
- The idol's name in the lore follows a rename: the check of D3 writes it anew.

## D2. The recipes and the models

- `W/data/craftorio_idols/recipe/straw_totem.json`, shaped: ` W ` / `SPS` / ` S `, W `minecraft:wheat`, S
  `minecraft:stick`, P `minecraft:ender_pearl`. No vanilla recipe has this shape with these items.
- `wither_totem.json`, shapeless: `craftorio_idols:straw_totem` and `minecraft:nether_star`.
- The wither totem starts empty, with no home (answer 8): the recipe's plain result. Nothing reads the grid, and no
  menu warns that a straw totem's charge is lost in the craft.
- The models, written by `W/tools/pocket.py` (called from `make declare`, beside `W/tools/idols.py`):
  - `items/straw_totem.json`: `minecraft:select` on `minecraft:custom_model_data` (index 0), one case for each look,
    the fallback the unbound model. Vanilla's own property; the idol item proves `minecraft:select` with a property of
    a component (`W/assets/craftorio_idols/items/idol.json`). If the probe of task 1.1 shows a problem with it on our
    item, `minecraft:block_state` with `style` is the fallback, as that file uses.
  - `models/item/pocket/<look>.json`: the cross (three stick elements of 2 x 2 pixels in vanilla's stick colours,
    our own texture `item/pocket/cross`) and the head of the look: the elements of the idol's generated model
    from the neck up (`W/assets/craftorio_idols/models/item/<look>_idol.json`: `neck`, `face` and the head's own boxes),
    moved down onto the cross, with the idol's own head texture (`block/<look>_idol/head`). A new row of
    `looks.json` brings its totem model with no new art.
  - `models/item/pocket/unbound.json`: the cross with a plain block of wood, 5 px, as big as a head (our own
    texture `block.png`, in the stick's tones; 0.3.1, the owner: it was a tuft of wheat).
  - `items/wither_totem.json` and `models/item/pocket/wither.json`: the cross with our own wither head (answer 12):
    a black skull of 8 x 8 x 8 pixels like a wither skeleton's, made as the idol heads are (`W/art-source/models/heads/`,
    the same scale and texture style: whole pixels, a face of vanilla's 8 x 8 layout, the grain of its material), with
    dark eye holes. Its texture is painted by `W/tools/pocket.py`, not vanilla's skull item. 0.3.3 (the owner): the
    skull is the bone skeleton idol's, its lightness stretched over seven dark greys as dark as a wither skeleton's
    skull, so that the sockets, the nose and the teeth read; the eye holes are black and the top faces two steps
    lighter (`W/tools/wither_art.py`). The cross is of vanilla's soul sand (`minecraft:block/soul_sand`), the wither's
    own block.
  - `display` for each: upright in the fist like a torch, tilted in the slot, small on the ground.
  A test checks that every row of `looks.json` has its case and its model, and that the output is committed (as
  `W/src/tests/generated.rs` does for the idols).

## D3. Binding the straw totem

- A right-click on an idol with any item comes to the idol block's `use_item_on`; the item's own use is off there
  (`W/src/game/bare.rs:15-31` sets `use_item` to false on both sides). `W/src/game/block.rs:59-64` treats every item but
  emeralds as an empty hand. A new branch there: a straw totem in the hand learns the idol (as `block.rs:38`) and asks
  to bind it (`W/src/game/pocket/bind.rs`); the idol's menu does not open. A wither totem acts as an empty hand.
- Only an idol a player can travel to: a player idol or a global idol (`W/src/list.rs:55-59`). A departure idol
  says "Nobody travels to this idol" on the action bar.
- The confirm screen: a menu without a block (D5) with two cards side by side, as the swap shows two slots
  (`W/src/menu.rs:112`): "Now" with the head icon and name of the bound idol (or the unbound totem and "Not bound"),
  an arrow, "New" with this idol's. Under them the comment "The totem will lead to this idol only." and, when bound,
  "It forgets <old idol>." Two buttons: "Bind" and "Cancel". The head icons are the list's sprites
  (`W/src/card.rs:233`).
- The same idol again: the action bar says "Already bound to this idol"; no screen.
- On "Bind" the server checks anew: the same totem is still in that hand (the item and its `bound`), the idol
  stands, the player is within reach (as `W/src/game/travel.rs:139-151`). Then it writes `bound`, the look and the lore
  into the stack in the hand, and plays `minecraft:block.respawn_anchor.set_spawn` quietly.
- The bound idol is gone: `W/src/game/travel.rs:128-137` (`stands`) removes an entry whose block is gone. The totem
  learns it when it is used (the menu or a cast) and, for the held slot, once a second in `inventory_tick`
  (`V/hooks/inventory_tick.rs:5-14`): `bound` points to no idol of the registry, so the stack loses `bound`, its look and
  gets the unbound lore; the charge stays (answer 5). The same check writes the lore anew after a rename.

## D4. The charge

- A totem holds energy, the unit of the idols (`W/src/fuel.rs:17-21`, 1000 for an emerald by default). At most
  `64 x emerald` (the energy of a full idol slot, `W/src/fuel.rs:7`).
- **Emerald mode**: the menu has an emerald chooser: buttons 1, 5, 16 and "All that fit", and the line "N emeralds =
  E energy". The confirm takes the emeralds from the player's inventory first and then writes the charge; when the
  write fails the emeralds come back. A creative player fills the totem for free (as the idol's charge button does, `W/src/game/experience.rs:40` and `105-107`).
- **Experience mode**: the levels chooser of the idol (`W/src/pour.rs:73-119`, `W/src/experience.rs:52-69`), with the
  totem's room in place of the idol's. `pour.rs` builds from a `View` of an idol; the totem's view passes the numbers
  only (player, room, levels), so `chooser` is split into a part that takes those numbers and the idol's wrapper.
- No way out (answer 6): the menu says "The charge stays in the totem" as the idol's chooser does
  (`W/src/pour.rs:106-112`).

## D5. The menu without a block

- `player_open_mod_menu` opens a mod menu with `pos` None (`V/host/players.rs:891-915`); the idol list already opens the
  menu `craftorio_idols:list` this way, with its pos (`W/src/game/ui.rs:133-138`). The totem menu uses the same menu
  type and panel (`W/src/lib.rs:192-197` draws its background) with no pos. Its container slots are empty and give
  nothing (`W/src/game/block.rs:208-216`).
- The idol `Session` is tied to an idol's place (`W/src/game/ui.rs:22-47`) and the idol code closes a list whose player
  walks away (`W/src/game/ui.rs:108-123`). The totem has its own session in the state (`W/src/game/state.rs:16-51`, one
  new map `pockets`): the player, the hand, the totem's kind, the window, the CUI token, the page of the list, the
  chooser. Its widgets get their own handler (as `W/src/game/ui.rs:194-196`). `menu_closed` (`W/src/lib.rs:157-160`)
  also ends a totem session by its window.
- The menu closes when the totem leaves that hand (checked each level tick).
- **Straw**: the header (the bound idol's head and name, or "Not bound"; its dimension and distance), the charge bar
  with "Charge: ..." (`W/src/menu.rs:214`), the chooser (D4), the price of the jump home, and "Go home" (grey with the
  reason: not bound, not enough charge).
- **Wither**: the header ("Wither Totem"), the charge bar, a "Charge" button that opens the chooser in the room of the
  list (as the idol's opener, `W/src/charging.rs:68`), and the list: the idols' cards (`W/src/card.rs:211`) with the
  price x `wither_totem_price_factor`, greyed when the charge is short; the star and the forget cross work as in an
  idol's list (`W/src/game/row.rs:13-40`); the house of D10.

## D6. The price and the list from the player's spot

- `W/src/cost.rs:7-22` and `W/src/list.rs:52-79` take an `Idol` to leave from. A totem leaves from the player's spot.
  A small `From { dimension, pos, kind }` is the start of both; `cost` and `entries` take it, and the idols build it from
  their `Idol` (no change for them). For a totem `kind` is `Player` (never free, `W/src/config.rs:152-154`), and `pos`
  is the block under the player's feet. `entries` excludes no idol for a totem (the idol excludes itself, `list.rs:54`).
- Straw: `cost(from, idol)` (answer 1). Wither: that cost x `wither_totem_price_factor` (3), saturating.
- A short jump is free (0.3.2, the owner): in one dimension, a way of at most `free_distance` blocks (48, three chunks;
  0 turns it off) costs 0, from an idol and by totem. The way is the one `cost.rs` measures: straight in 3D, rounded
  up (`blocks_from`). A row whose price is 0 says "Free" (`menu.free`), as do the idols of the server; the straw
  totem's menu says "The way home is free" (`menu.totem_free`). An empty totem starts by holding too (0.3.3, the owner):
  `use_duration` sees the stack only, so once a second the inventory tick writes `near` into the held totem's data
  when its way costs nothing from where the player stands (`cast::free_way`), and `can_hold` takes some charge or
  `near`. Far away the press opens the menu with the price and the reason. A stale `near` is cleared at once when the
  server refuses the jump. Only the totem in the main hand is checked, as for the rest of that tick.

## D7. The channel

- One `Channel` per player in the state: the kind, the target id, the hand and slot, the start tick, the start
  position, held or from the menu, and a hurt flag.
- **From the menu**: "Go" (straw) or an idol's card (wither) checks the charge, closes the menu and starts the channel.
- **By holding the button**: a totem that can cast (straw: bound and some charge; wither: a home and some charge)
  answers `use_duration` (`V/hooks/use_duration.rs:4-24`) with 72000, as a bow, so the game makes it an item used
  over time; `use_duration` is asked from the stack alone, which is why the binding, the home and the charge live on
  the stack. Its `use_item` part answers none, so vanilla's use starts. Any other totem answers 0, and its `use_item`
  opens the menu at once.
- **Click or hold**: `living_entity_use_item_stop` (`V/hooks/living_entity_use_item_stop.rs:5-12`) tells when the
  button is let go. Under 6 ticks (answer 10) it is a click: the menu opens. From tick 6 a channel runs; letting
  go cancels it. The level's tick drives the held channel (the probe: the item's tick has no entity on the server). The
  mod never ends the use itself: the server's `living_release_using_item` does not reach a remote client (task 1.1), so
  the use lasts until the player lets go, and a channel that ended does nothing more.
- **Each tick** (the level's tick, where the player is): cancel when `totem_cancel_on_move` and the player is more than
  0.5 blocks from where he started (a knockback counts); when `totem_cancel_on_damage` and a hit came
  (`living_damage_post`, `V/hooks/living_damage_post.rs:4-13`, sets the flag; also a hit that took no health, as a hit
  on a shield is still a hit); when the totem is no longer in that hand and slot; when the player died or left; when he
  opens another menu. A cancel says "The teleport was cancelled" on the action bar, plays
  `minecraft:block.fire.extinguish` quietly, removes the bar, and costs nothing: no charge, no cooldown.
- **The view**: the channel is a synced attachment `craftorio_idols:channel` (start tick and length; `sync: true` as
  `W/src/game/known.rs:9-20`, not saved). The client's `compute_fov_modifier` (`V/hooks/compute_fov_modifier.rs:4-13`;
  the client calls it with the player, the base and the modifier, `horizon-client/src/game/interface/fov.rs:109`)
  narrows the view smoothly to 0.85 of the base at the end, as a drawn bow does. The attachment goes at the end or the
  cancel, and the view comes back.
- **The bar**: CUI's HUD (`U/src/hud.rs:42`, `Hud::progress`, under the crosshair), sent once at the start with a rate
  of 1 / ticks so it moves on its own, a ttl of the ticks left + 10, and removed (`U/src/server.rs:200`, `hud_remove`) at a
  cancel. This needs `cui_ids()` with `with_hud()` (`W/src/lib.rs:64-66`, `U/src/ids.rs:56`) and the forwards of
  `register_gui_layers` and `gui_layer_draw` (`U/src/hooks.rs:177-191`), with `W/src/tests/forwards.rs` checking them.
- **Sounds and particles** (close to Minecraft): at the start `minecraft:block.portal.trigger` at a low volume; each
  10 ticks a few `minecraft:portal` particles round the player (`W/src/game/travel.rs:15`); at the jump the idols'
  effects at both ends (`travel.rs:153-161`).

## D8. The jump

- `W/src/game/travel.rs:77-125` (`go`) checks the idol of a session, pays from its fuel and teleports. It is split: the
  idol's part keeps its checks and payment; the shared part (`travel::jump`) teleports to a free spot (`spot`,
  `travel.rs:61-74`), plays the effects at both ends and queues the `Arrival` fix-up (`travel.rs:117-124`,
  `travel.rs:165-193`). A jump between idols stays as it is (its tests stay green).
- At the end of a channel the server checks anew: the target stands (`stands`, `travel.rs:128-137`; "The idol is gone"
  else, and a straw totem loses its binding, D3), the charge pays the price from where the player stands now, and the
  totem is still in the hand. Then it writes the new charge into the stack, jumps, and starts the cooldown.
- The arrival teaches the idol (`W/src/game/known.rs:57-70`, answer 3).
- A wither totem's target must still be in the holder's list (a player idol he knows, or a global one), except its
  home (answer 2).

## D9. The cooldown

- `player_set_item_cooldown(player, group, ticks)` (`V/host/players.rs:1041-1045`) with the item's id as the group:
  one cooldown for all straw totems of a player, another for his wither totems.
  `straw_totem_cooldown_seconds` and `wither_totem_cooldown_seconds`, 30 each; 0 is none.
- Vanilla draws it on the items and skips a use of an item in cooldown (`V/hooks/use_item.rs:15`), so the menu does not
  open then (answer 13). It is not saved: a relog ends it. Only a jump starts it.

## D10. The wither totem's home

- The home is the stack's `home` (D1; answer 14). A held cast goes there (D7). No home, or its idol is gone: the
  totem answers `use_duration` 0, and a click opens the list with the hint "Press the house beside an idol to make it
  home".
- **The row.** An idol's row is a 24-pixel card and, to its right, a column 12 pixels wide with two small buttons of 12
  x 12: the star over the forget cross (`W/src/card.rs:36`, `card.rs:257-262`; a global idol has a blank in place of the
  cross, `card.rs:132-138`). The wither list adds one more column of 12 pixels: one button 12 x 24 with the house in
  its middle, so it is easy to hit. The card gets 12 pixels narrower (`card.rs:249`, `wide - SIDE`; the text room, `card.rs:109`); the name and the
  second line are cut to the width they get (`W/src/fit.rs`), as now. The idols' own list does not change.
- **The house**: a sprite of 8 x 8 pixels as `W/assets/craftorio_idols/textures/gui/sprites/energy.png`, in two
  files: `home.png` (grey, as the cross, `card.rs:23`) and `home_set.png` (yellow, as a set star, `card.rs:21`). A
  roof, a wall and a door, our own pixels. The tooltip: "Make this the totem's home" or "The totem's home: press to
  clear".
- **A press** (`home_<id>`, beside `star_<id>` and `cross_<id>` in `card::pressed`, `card.rs:53-62`): on another idol
  the home moves there; on the home it clears (answer 15). The server writes the stack in the hand and redraws
  the list. A row that asks whether to forget its idol (`card.rs:76-86`) treats the house as "no", as the go button.
- Forgetting the home idol from the list clears nothing: the home is the totem's. The header of the wither menu shows
  the home ("Home: <name>" or "No home").

## Settings

Six new keys in `W/src/config.rs`, each in four places (the text of `DEFAULT`, `config.rs:9-45`; the field,
`config.rs:102-121`; `FALLBACK`, `config.rs:125-141`; the check in `parse`, `config.rs:157-173`): `totem_channel_seconds`
(1 to 60), `totem_cancel_on_move`, `totem_cancel_on_damage`, `straw_totem_cooldown_seconds` and
`wither_totem_cooldown_seconds` (0 to 3600), `wither_totem_price_factor` (1 to 100).

## Knockout, Carry, Grief Protection

No code. A downed player, his rescuer and his carrier use no item, and full hands use none (the old plan:
`horizon-knockout/src/game/limits.rs:32-62`, `horizon-carry/src/lib.rs:121-143`). A player who goes down during a
channel was hurt: it is cancelled. Everybody may use an idol in a claim, so arriving at one in a claim works. Task 5.2
checks each of them alone and the mod without them.

## Horizon

No change is needed. The probes of task 1.1 (2026-12-09, a throwaway branch, a host and a remote client over LAN,
screenshots in `horizon-work/screenshots/183-idols-totems/probe/`) answered each risk:

| Risk | Probe | What the mod does |
|---|---|---|
| A mod item used over time, seen by a remote client | Works. `use_duration` 72000 on our item: the remote client used it as long as the button was down (`horizon-ctl state`: `using` 31 ticks); the server's `use_item`, the item's `on_use_tick` each tick, and at the release `living_entity_use_item_stop` with the ticks left and `release_using` | The held cast as planned. The item's `on_use_tick` has no entity on the server (`entity` is None), so the mod drives the channel from the level's tick and finds the player by the acting player at the start and the stop |
| `living_release_using_item` on the server ends the client's use too | Fails. From the item's tick it changes nothing (no entity there); from the level's tick it returns true and ends the server's use, but the remote client still used the item 20 ticks later, until the button went up (as vanilla's local player, which keeps its own use) | The mod never ends a use. `use_duration` is 72000; the channel is the server's own state; a held use whose channel ended (a jump or a cancel) does nothing more until the player lets go. So after a cancel he must let go and press again |
| `minecraft:custom_model_data` select on our item | Works: a stack with `strings: ["release"]` drew its case's model, a plain one the fallback | As planned |
| `compute_fov_modifier` reaches a WebAssembly mod | Works: the remote client's `fov_modifier` was 0.7 while the hook asked for it | As planned, from the synced attachment |

Nothing went into `craftorio-launcher/docs/horizon-fork.md`: no Horizon change was made or put off.

## Found in game (2026-12-09)

- After a jump to another dimension the client drops a cooldown that the server set at the jump: its new player
  comes after the packet. The server sets the cooldown again 10 ticks later for the rest of its time (`cast::Later`).
  No Horizon change.
- The binding screen's texts are wrapped between words (`fit::wrap`), as CUI has no wrapped label.
- The straw totem's charge 0 shows the go button grey with its reason; the wither list's house is a solid sprite (the
  first, an outline, was too faint on the button).
- The holder reads "The idol of this totem is gone" when the once-a-second refresh unbinds a straw totem.


## 0.3.1: torch size, the look's material, the shiver (the owner, 2026-12-09)

- The cross is as tall as vanilla's torch (10 px) and is held with the torch's display transforms (`item/generated`):
  first person at `[1.13, 3.2, 1.13]`, 0.68; third person `[0, 3, 1]`, 0.55; the ground 0.5; a frame as the torch. In
  first person the doll and the idol item are turned by y 145 in both hands (the engine mirrors the left hand), so the
  head's face looks at the player; the idol item's 225 and 45 turned it aside and away (`tools/idols.py`,
  `FACE_TO_PLAYER`). In third person the whole doll is at the torch's 0.55, so it shows above the fist, and turned by y
  90: its face looks inward, to the body's middle. In a slot it is at most 13 px tall and in the middle, with a margin
  at the top. The head is the idol's head made smaller by `min(0.7, 5 / its width)`; the arm is as long as the head is
  wide (the unbound block: 5 px). In the hands the whole doll (stick and head) is made 11 px tall in first person, with
  its foot where the torch's foot is (`tools/pocket.py`, `gripped`).
- The wood of the unbound totem and of the straw look's cross is light oak: our own pixels in four tones of vanilla's
  oak planks, #967441 to #C29D62 (0.3.6, the owner: the old tones near vanilla's stick were too dark).
- The cross is four of the head's pixels thick and shows four whole pixels across (0.3.5, the owner: two were far too
  thin; he chose four from 2, 3 and 4 side by side, `TOTEM_ACROSS` makes the others for a comparison). Before, as
  thin as two of the head's pixels (0.3.4, the owner: a 2 px stick showed 2 pixels of texture, as wide as about 4 of the
  shrunk head's). One pixel of the cross is one pixel of the head: `d`, the model px of a pixel on the head's front
  faces (0.31 to 0.63), makes the bars ACROSS d thick (4 d since 0.3.5), and each face shows ACROSS pixels across and
  length / d along, square. A bar longer than its strip (10 px of the body, 12 of wood, 16 of soul sand) is cut into
  pieces that show the strip again (`tools/totem_cross.py`). The unbound totem takes d = 0.5, and its block's picture is
  32 px so that the block's pixels match. The arm stays as long as the head is wide.
- The cross of a bound straw totem is of its look's body: its sides are the sides of the idol's four pillars, side by
  side 16 x 10 px of the body texture, as the idol shows them, with the body's spots, stripes and moss (0.3.3, the
  owner: a 6 x 6 patch of the band under the neck made the cow's cross plain). Not the base: a creeper idol stands on
  grey stone, and its body is green. Every look has that region, opaque (checked for all 48). The wither totem's
  cross is of soul sand (0.3.3; it was its dark body texture); the unbound one stays wood, and so does the cross of the
  straw look (0.3.2, the owner: the straw idol's body is straw; `WOOD_CROSS`).
- The shiver during a cast, with no Horizon change. The server writes a level into the held totem's
  `custom_model_data` floats while the channel runs: 1 at the start, 2 after a third, 3 after two thirds
  (`cast::shiver`), and takes it away when the channel ends in any way (`cast::clear`, `stack::still_slot`). Horizon
  keeps the use going: a change of the components of the item in use does not stop it. The item definition picks by
  that level (`minecraft:custom_model_data` range dispatch) and then by `minecraft:time` with the source `random`
  (a new value each tick) one of 8 poses turned by 1.5, 3 or 5 degrees about the foot of the hand (`transformation`
  of the model node). Level 0 is the still model.

## Later idea: a totem that twitches now and then (not done)

The owner asked also for a held totem that twitches now and then when nobody casts. It is optional and left for later.
A special item renderer cannot do it (Horizon draws its first answer while the stack is unchanged). It can be done
like the shiver, with no engine change: `minecraft:local_time` with the pattern `ss` picks a few seconds of each
minute in which the random poses play.
