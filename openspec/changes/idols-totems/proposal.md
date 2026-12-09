# Craftorio Idols: the straw totem and the wither totem

This change replaces the old plan `horizon-vanillaworld/openspec/changes/idols-totem/` (written for the native
`horizon-idols`). It keeps from it: the cast that movement and damage cancel, the jump of the idols with its arrival
fix-up, the binding by the idol's registry id, a totem that a player can give away, and the check that the bound idol
still stands. It drops: the 10-minute cooldown kept in an attachment, the free use, the mini idol of each look, and
the sneaking click. The owner's decisions of 2026-12-09 below win over the old plan.

Paths: `W/` is this repository, `V/` is `../horizon/crates/horizon-mod-vocab/src` at `HORIZON_COMMIT`
(`18bf2b72`), `U/` is `../horizon-ui` at `HORIZON_UI_COMMIT` (`2b8c6de0`).

## The owner's decisions (2026-12-09)

1. Two items.
   - **Straw totem**: a held doll, a cross of sticks with an idol head on top. Crafted from sticks, wheat and an
     ender pearl, unbound. Bound to one idol, it shows that idol's head. It is a "return home stone": it teleports
     only to its bound idol.
   - **Wither totem**: a straw totem and a nether star. It always shows a wither head on the cross. No binding: a
     pocket teleport to any idol of the player's list (the same rules as the idols' list). A jump costs three times
     the idols' price. An endgame item.
2. Both burn the idols' fuel (emeralds, or experience in the experience mode); the totem keeps its own charge. A
   right-click with a totem (in the air or on a block that is not an idol) opens a menu without a block: where it is
   bound (straw), the charge and a way to charge it (as the idol's fuel and levels chooser), and the go button
   (straw) or the list (wither).
3. A straw totem is bound by a right-click on an idol: a confirm screen shows the binding now and this idol, with a
   comment and a confirm. No new slot in the idol menu. A new binding goes the same way.
4. The teleport is a channel: 4 seconds by default; the client's field of view changes during it and a progress bar
   shows. Moving or being hurt cancels it. The time and the two cancel rules are server settings.
5. A cooldown after a jump, 30 seconds by default, a setting for each kind.
6. Close to Minecraft: the sounds and particles of the idols' jump.
7. (Added the same day.) A held right button is a second way to cast. Holding it with a charged totem starts the same
   channel (straw: its bound idol; wither: its home, item 8), and letting go cancels it. A short click opens the menu.
   The same view, bar, cancel rules and cooldown as the menu's cast.
8. (Added the same day; it replaces "no home" in item 1.) The wither totem has one home. Each row of its list gets a
   third small button, a house, beside the star and the forget cross. A press makes that idol the home; there is only
   one home. Holding the button sends the totem home. The short click still opens the list, to any idol. The straw
   totem does not change: its binding is its home.

## Why

An idol needs an idol at both ends. A player far out in the land has no idol near him, and there is no `/home`,
`/sethome` or `/back` (`craftorio-launcher/docs/decisions.md:829`, as the old plan says). The straw totem is the way
home that every player can craft early. The wither totem is the late reward: the whole list from anywhere, at a high
price.

**What each gives that nothing else does.** Straw: one way back to one chosen place, from anywhere. Wither: the
idols' list without an idol. Neither is a new kind of travel: both are the idols' own jump, paid with the idols'
own fuel.

**Overlap.** Idols (need an idol to leave from), the ender pearl (short throw, no target), vanilla's respawn at a bed
(only by dying), the totem of undying (a vanilla item with "totem" in its name: other use, no clash in ids). The wither
totem overlaps the straw one for a player who has both: it costs three times more and needs a nether star, so the
straw one stays the everyday item.

## What changes

1. **Two items** (0.3.3: named "Totem of Teleportation" and "Wither Totem of Teleportation", see the spec
   totem-item) `craftorio_idols:straw_totem` ("Straw Totem", «Соломенный тотем», «Солом'яний тотем») and
   `craftorio_idols:wither_totem` ("Wither Totem", «Тотем иссушителя», «Тотем візера»); one in a stack; their
   recipes; their models: a cross of sticks with a head (spec `totem-item`, design D1, D2).
2. **Binding** of the straw totem at an idol, through a confirm screen (spec `totem-binding`, design D3).
3. **The charge** in the totem, and its menu without a block (spec `totem-charge`, design D4, D5). The wither totem's
   list has a house button in each row, and the totem keeps one home (spec `totem-binding`, design D10).
4. **The cast**: the channel, from the menu or by holding the button; the view, the bar, the cancels, the cooldown,
   the jump (spec `totem-cast`, design D6 to D9).
5. **Settings** in `craftorio_idols.toml`: `totem_channel_seconds = 4`, `totem_cancel_on_move = true`,
   `totem_cancel_on_damage = true`, `straw_totem_cooldown_seconds = 30`, `wither_totem_cooldown_seconds = 30`,
   `wither_totem_price_factor = 3`.
6. **Texts** in en, ru and uk (`W/tools/lang.py`).

The names in the code are `pocket` (`W/src/pocket/`, `W/src/game/pocket/`, `W/tools/pocket.py`): the art files
already call the idols "totems" (`W/art-source/README.txt:1`, `W/art-source/models/totem_body.json`), so "totem" in
code would mix the two up. Players see "totem".

## Non-goals

- A totem with more than one binding; a list in the straw totem; marks or names of its own.
- Taking the charge back out of a totem (answer 6).
- Carrying a straw totem's charge into the wither totem crafted from it (answer 8).
- Teleporting others, pets or a mount; a combat timer for the server.
- A cooldown that outlives a relog (vanilla's item cooldown is not saved; at 30 seconds this does not matter).
- New art for each look: a bound straw totem reuses the idol's head model and texture.
- Changes to Horizon (none are needed; the risks and their workarounds are in design.md, "Horizon").

## The owner's answers (2026-12-09, second round)

The open questions of the first draft, answered by the owner. The design follows them.

1. **The straw totem's price**: the idols' formula from the player's spot to the idol (`W/src/cost.rs:7-22`: 50 + 1
   per block, at most 1000 in one dimension, 3000 from another one), as an idol.
2. **A totem can be given to another player.** Whoever holds a straw totem goes to its idol, also a player who never
   learned it. The wither totem's home goes with the totem (item 14), and a held cast takes the holder there too.
3. **Arriving teaches the idol**: it goes into the holder's list, as if he had clicked it.
4. **An unbound straw totem** is the cross of sticks with a plain block of wood on top: a head not yet carved.
5. **The bound idol is broken**: the totem becomes unbound and keeps its charge. The holder reads "The idol of this
   totem is gone". Forgetting the idol from one's list does nothing.
6. **The charge cannot be taken back out.** The menu says so before the confirm.
7. **The wither totem crosses dimensions**, as the idols: a jump into another one costs `other_dimension` x 3 (9000).
8. **The recipes**: straw totem, shaped ` W ` / `SPS` / ` S `; wither totem, shapeless: a straw totem and a nether
   star. **The wither totem starts empty**: the straw totem's charge does not go on. No code reads the crafting grid,
   and no menu warns about it.
9. **One in a stack.**
10. **Short click and hold**: a use shorter than 6 ticks is a click and opens the menu; 6 ticks or more is a cast.
11. **Holding a wither totem without a home** opens the list at once, with the hint "Press the house beside an idol to
    make it home".
12. **The wither head is our own**: a simple black skull like a wither skeleton's, drawn in the same style, model
    scale and texture style as the idol heads of `W/art-source/models/heads/`. Not vanilla's skull item.
13. **The menu does not open during the cooldown**, as vanilla skips the use of an item in cooldown.
14. **The wither totem's home is kept on the totem** (its `minecraft:custom_data`), so it moves with the item.
15. **A press on the house of the home** clears it; a press on another idol's house moves the home there.
