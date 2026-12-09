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

1. **Two items** `craftorio_idols:straw_totem` ("Straw Totem", «Соломенный тотем», «Солом'яний тотем») and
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
- Taking the charge back out of a totem (open question 6 below).
- Teleporting others, pets or a mount; a combat timer for the server.
- A cooldown that outlives a relog (vanilla's item cooldown is not saved; at 30 seconds this does not matter).
- New art for each look: a bound straw totem reuses the idol's head model and texture.
- Changes to Horizon (none are needed; the risks and their workarounds are in design.md, "Horizon").

## Open questions for the owner

Each with the recommended answer first.

1. **The straw totem's price.** *Recommended: the idols' formula from the player's spot to the idol* (`W/src/cost.rs:7-22`:
   50 + 1 per block, at most 1000 in one dimension, 3000 from another one). A far trip costs more, as by idol. The
   other choice: a flat price (for example 1000 = one emerald) that does not depend on the distance.
2. **Can a totem be given to another player?** *Recommended: yes.* Whoever holds a straw totem goes to its idol, also a
   player who never learned it (the owner's rule of 2026-12-06 in the old plan). A wither totem's list is its holder's;
   its home goes with the totem (question 14), and a held cast takes the holder there too.
3. **Does arriving teach the idol?** *Recommended: yes*, as in the old plan: the idol goes into the holder's list, as if
   he had clicked it. It matters only for a given straw totem; a wither totem goes only to idols the holder knows.
4. **The look of an unbound straw totem.** *Recommended: the cross of sticks with a tuft of wheat on top, no head.* The
   straw head is the look of the straw idol, the idol every player crafts, so a blank with the straw head would look
   the same as a totem bound to a straw idol.
5. **The bound idol is broken.** *Recommended: the totem becomes unbound and keeps its charge.* The holder reads "The
   idol of this totem is gone" when he tries it, and binds it again. Forgetting the idol from one's list changes
   nothing: the totem does not need the list.
6. **Can the charge be taken back out?** *Recommended: no*, as the experience put into an idol stays there
   (`W/src/pour.rs:106-112`, the line "charge_kept"). The menu says so before the confirm.
7. **The wither totem across dimensions.** *Recommended: yes*, as the idols: the list shows idols of all dimensions,
   and a jump into another one costs `other_dimension` x 3 (9000, nine emeralds).
8. **The recipes.** *Recommended:* straw totem, shaped: ` W ` / `SPS` / ` S ` (W wheat on top as the head, S a stick,
   P an ender pearl at the heart): a cross of sticks. Wither totem, shapeless: a straw totem and a nether star. The
   wither totem gets the straw totem's charge (design D2; when the game cannot read the grid, the charge is lost and
   the straw totem's menu says so).
9. **One in a stack.** *Recommended: yes.* Each totem keeps its own charge and binding.
10. **Short click and hold.** *Recommended: a use shorter than 6 ticks (0.3 s) is a click and opens the menu on
    release; 6 ticks or more is a cast.* The channel time counts from the press, so a held cast also takes 4 seconds.
    The bar and the view change start at tick 6, so a click shows nothing.
11. **Holding a wither totem without a home** (none set, or its idol is gone). *Recommended: it is not a use over time
    then: the click opens the list at once, with the hint "Press the house beside an idol to make it home".*
12. **The wither head.** *Recommended: vanilla's wither skeleton skull on the cross* (an item model of vanilla's own
    parts, no new art). The other choice: our own wither head after `docs/art-from-reference.md`, with a reference
    from the owner.
13. **The menu during the cooldown.** *Recommended: it does not open*, as vanilla greys every item in cooldown (the
    game skips a use of an item in cooldown, `V/hooks/use_item.rs:15`). Thirty seconds is short. The other choice is a
    cooldown of our own, which needs more code.
14. **Where the wither totem's home is kept.** *Recommended: on the totem* (its `minecraft:custom_data`, as the straw
    totem's binding), so it moves with the item. A held use must know from the stack alone whether it is a cast: the
    game asks `use_duration` with no player (`V/hooks/use_duration.rs:12-14`), so a home kept for the player could not
    be read there. "One home" then means one home for each wither totem; a player has one in practice. The other
    choice: one home for each player (an attachment), the same for all his wither totems; a hold then always starts,
    and the server ends it at once when he has no home.
15. **A press on the house of the idol that is home now.** *Recommended: it clears the home* (the house goes grey). A
    press on another idol's house moves the home there, with no question: the list shows the new home at once, and
    the old one is one press away.
