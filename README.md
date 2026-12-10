<!-- The player's page of Craftorio Idols. The same text and pictures go to CurseForge with the Java port later.
     Developer notes are in docs/DEVELOPING.md. The in-game pictures were taken with BSL Shaders by capttatsu. -->

# Craftorio Idols

![A cow idol of earth and moss on a grass block, in an old ruin of mossy stone bricks at sunset. Its heart glows white and its eyes blue.](docs/media/hero.webp)

*A Mossy Cow Idol in an old altar of the plains, at sunset. The glowing heart says that the idol has fuel and can
take you away.*

**Stone idols that take you across the world. Find them, learn them, travel between them.**

A new take on Waystones for [Horizon](https://playhorizon.dev) (Minecraft Java Edition 26.3).

Idols are old stone statues spread all over the world. Some stand in the middle of a village, some hide in forgotten
ruins in a forest or a desert, and a few wait deep underground, in the dark of the caves.

Every idol has a name and a place of its own, like "Old Mill" or "Snail's House". Find one, right-click it to learn
it, and it joins your list. From then on you can travel to it from any other idol. The more you explore, the more
places you can come back to.

Travel is not free: an idol needs fuel. Its glowing heart shows how much is left, and when it goes dark, the idol needs
to be charged again. Whoever charges it pays for everyone who travels from it.

## Contents

- [At a glance](#at-a-glance)
- [Installation](#installation)
- [Idols and their looks](#idols-and-their-looks)
- [A heart that glows](#a-heart-that-glows)
- [Altars of the world](#altars-of-the-world)
- [The menu](#the-menu)
- [Fuel: emeralds or experience](#fuel-emeralds-or-experience)
- [Swap a look in place](#swap-a-look-in-place)
- [Totems: an idol in your pocket](#totems-an-idol-in-your-pocket)
- [Whose idol is it?](#whose-idol-is-it)
- [For server owners](#for-server-owners)
- [What's new](#whats-new)
- [Compatibility, licence and credits](#compatibility-licence-and-credits)

## At a glance

- **Learn an idol** with a right-click, then travel to it from any other idol: one click in a list.
- **48 looks** made of real blocks, each one from its own land: pigs and cows of earth, a fox of acacia, a wolf of
  andesite, a frog of mud bricks, piglins, dragons, villagers, a creeper and more.
- **The idol pays, not the traveller.** Charge an idol with emeralds (or, on some servers, with experience levels),
  and everyone who uses it travels on that charge.
- **Altars in the world**: a small shrine in nearly every new village, and rare old ruins in the forests, swamps,
  plains, mountains, snow, deserts, the Nether and the End, and altars deep in the caves.
- **A clear list**: your starred idols first, then the nearest. Every row shows the cost and the distance.
- **Names of places**, such as "Old Mill" or "Snail's House", read in English, Russian or Ukrainian.
- **Safe**: no explosion breaks an idol, and an idol that is not yours fights back.

## Installation

Craftorio Idols is one WebAssembly file, `craftorio_idols.hmod`: the same file for every system, with nothing to
compile and no other mod to install. Put it on the server and on every client. The steps for single player, a server
and a build from source are in [docs/INSTALL.md](docs/INSTALL.md); they are written so that an AI agent can follow them
too.

**Which Horizon.** Each GitHub release is built for one commit of upstream Horizon
([horizon-rust/horizon](https://github.com/horizon-rust/horizon), branch `main`). The release notes name the commit
and its date: "Built for Horizon 7fc2a3d3f2b (upstream main, 2026-12-09)". A newer Horizon may refuse the file; then
take a newer release, or build the mod yourself ([docs/INSTALL.md](docs/INSTALL.md), part C).

## Idols and their looks

![Twenty-one idols drawn on a dark background in three rows: straw, pig, mossy cow, mossy sheep, goat, polar bear,
fox, wolf, frog, desert, Nether, blackstone, End, obsidian dragon, witch, creeper, bone skeleton, iron golem, oak
villager, stone smith and diamond villager.](docs/media/looks.webp)

*21 of the 48 looks, drawn without the game by the mod's own render tool. Each look is made of a vanilla block and
has that block's colours.*

![Thirteen idols in a row on a stone terrace at dusk: fox, wolf, frog, pig, mossy cow, mossy sheep, goat, polar bear,
witch, creeper, iron golem, oak villager and obsidian dragon.](docs/media/looks-row-dusk.webp)

*The same looks in the game at dusk, all of them full of fuel: fox, wolf, frog, pig, mossy cow, mossy sheep, goat,
polar bear, witch, creeper, iron golem, oak villager and obsidian dragon.*

An idol is two blocks tall: a head on a body with a glowing heart, on a base.

- **Animals of the land.** Pigs and cows of earth, a sheep of diorite, a goat and a polar bear of pale stone, a fox of
  acacia that drops falling orange leaves, a wolf of andesite with red eyes, and a frog of mud bricks.
- **Living plants.** The grass, moss and vines on an idol take the colour of the biome, as vanilla's grass and
  leaves do: a pig idol in a savanna has dry, yellow grass. In the hand and in the menu they have the plains' green.
- **The heart.** Each look has a heart of its own: water in the pig of earth and in the straw idol, milk in the
  cow, amber honey in the fox, blood in the wolf, froglight in the frog. The green creeper glows orange inside, as a
  lit fuse, and the iron golem's heart is as red as his eyes.
- **Villages and the depths.** Villagers and smiths of oak, spruce, pale oak, stone, sandstone, terracotta, copper and
  iron, and a rare diamond villager. A hat of wood is one tone lighter than the head. There are also piglins of nether
  brick and blackstone, dragons of purpur and obsidian, skeletons, an iron golem and a witch.
- **Craft** a Straw Idol: an ender pearl, two emeralds, four wheat and two planks give one. All other looks
  come from the world: the villages, the old altars of the wild and the altars deep in the caves. A few are for
  operators only (`/idols place`): the plain cow and sheep, and the admin Global and Departure idols. An idol keeps its look when its owner breaks it and places it again.

![The crafting table with the Straw Idol's recipe: wheat in the four side cells, an ender pearl on top, an emerald in the
middle and below it, a plank in each bottom corner, and two Straw Idols as the result.](docs/media/recipe.webp)

*The Straw Idol's recipe: an ender pearl above two emeralds, wheat on both sides of the upper two rows and a plank in
each bottom corner. It makes one idol.*

## A heart that glows

![Three idols by night on a stone floor: a witch with a purple heart, a green creeper whose face and heart glow orange,
and an iron golem with an orange heart and red eyes.](docs/media/creeper-night.webp)

*By night. The creeper idol's face and heart glow orange, as a fuse about to go off; beside it the witch glows purple
and the iron golem has red eyes. The idol gives a little light: enough to find it, not enough to light a room.*

The heart is a narrow glowing rhombus in the body, and many looks have glowing eyes. It shows the charge, so you see
from afar whether an idol can take you somewhere:

- **dark**: no fuel;
- **blinking**: almost empty (less than two emeralds' worth);
- **three steps of light**, brighter and brighter, up to a full idol.

![Five straw idols by night, from a dark empty one on the left to a bright full one on the right.](docs/media/charge-steps.webp)

*The steps of the charge in the game: no fuel, one emerald (it blinks, here caught dark), 10, 30 and 64 emeralds.*

## Altars of the world

![The ruin of a plains altar by day: broken pillars of mossy stone bricks, a floor of mossy bricks, and a cow idol on
a grass block in the middle.](docs/media/wild-plains.webp)

*An old altar of the plains by day. The ruins are built of the blocks of their land.*

![Three altars side by side: a fox idol of acacia on a block of stripped acacia in a forest, a wolf idol of andesite
with red eyes and a red heart among mossy cobblestone and spruce, and a frog idol of mud bricks with golden eyes in a
ruin of mud bricks.](docs/media/forest-swamp.webp)

*Left and middle: the fox and the wolf, who live in the altars of the forests and taigas. Right: the frog in its altar
of mud bricks in a swamp.*

![A blackstone piglin idol with orange eyes and heart on an altar of polished blackstone bricks, standing free on a
netherrack floor above a sea of lava.](docs/media/wild-nether.webp)

*A Nether altar on the floor of a great cave, with soul lanterns and a soul torch. Nether altars stand in open caves,
never buried in rock, and not in the basalt deltas.*

![A stone creeper idol with green eyes and heart on a block of chiseled deepslate, in a ruin of deepslate bricks on the
floor of a dark cave, between a hanging lantern and a lantern on the floor, with cobwebs.](docs/media/wild-deep.webp)

*An altar of the deep: a stone creeper in a ruin of deepslate, deep in a cave, lit by its two lanterns. Only these
altars have the creeper and the skeleton idols.*

<p>
<img src="docs/media/village.webp" width="49%" alt="A small roofed altar of oak planks at sunset, with a smooth stone villager idol on a chiseled stone brick block between two lanterns.">
<img src="docs/media/wild-end.webp" width="49%" alt="A purpur dragon idol with pink eyes and a pink heart on a ruin of purpur and end stone in the grey End fog.">
</p>

*Left: a village altar at sunset, with a villager of smooth stone. Right: a purpur dragon on the outer islands of the
End.*

- **Nearly every new village** gets a small altar beside a street, in its own style: plains, desert, savanna, snowy
  and taiga. The village tries the altar first at each place for a house, but does not force it: a village with no
  place big enough for it (5 by 3 blocks) has no altar. About one village idol in ten is an iron golem, and about
  one in ten is a rare villager or smith of the village's own material: oak in the plains, stone in the taigas,
  sandstone in the deserts, terracotta in the savannas. Copper and diamond villagers are rare too.
- **Old altars in the wild** are rare, and each land has its own: pigs, cows and sheep in the plains, a fox or a wolf
  in the forests and taigas, a frog or, one in four, a witch in the swamps, a goat in the mountains, a polar bear in the snow, a desert idol in
  the sand, piglins of netherrack and blackstone in the Nether and dragons in the End. Overworld altars keep away from the spawn and from villages.
- **Altars of the deep** stand on the floor of big caves, from y −40 to y 24, with two lanterns, and only there you
  find the creeper and the skeleton: a skeleton or a creeper of stone (the most common), a bone skeleton, and the rare
  plain skeleton and green creeper. Above y 0 the ruin is of cobblestone, below it of deepslate. They are rarer than
  the altars of the surface, never in water or lava, and not near the deep dark or the dripstone caves.
  Tip: `/locate structure craftorio_idols:wild_deep` gives the corner of the altar's chunk. The altar is on a cave
  floor below that point, 0 to 15 blocks to the east (+x) and to the south (+z).
- **Swamp altars** come after the trees grow, so a mangrove never stands in their yard. They have their own spacing,
  so a swamp is not left without one.
- **Idols of the world belong to nobody.** Everyone may use them, and they start with the energy of three emeralds.
- **Every idol has the name of a place**, picked from about 700 names for its kind of land. No name repeats in a
  world, and each player reads the names in his own language.

## The menu

![Two idol menus side by side. Left: page 1 of 4, a starred idol at the top, the global idol below it with a plain
grey button in place of its cross, and a row that asks "Forget this idol?". Right: page 4 of 4 of an idol with one
emerald: far idols cost up to 1000, and the End and Nether idols are grey at 3000.](docs/media/menu.webp)

*Left: the starred idol stands first; the global idol cannot be forgotten, so its cross is a plain grey button; a row
asks before it forgets an idol. Right: the far end of the list. Inside one dimension a jump costs at most 1000; the
End and the Nether cost 3000, more than this idol holds, so their rows are grey. A small block marks their dimension.*

**Right-click** an idol to learn it and to open its menu. The menu lists every idol you know; click one, and you
stand in front of it.

- **The order**: your starred idols first, then the global idols, then the idols of this dimension from the nearest,
  then the idols of other dimensions.
- **Each row** shows the look, the name, the cost, the distance and the place. Hover over a row for more.
- **Pages** of 6 idols: the list works with hundreds of idols.
- **The star** puts an idol among the first of your list.
- **The cross** forgets an idol. It asks first, in the row itself: the tick is yes. A right-click on the idol teaches
  it again. An admin's global idol cannot be forgotten.
- **The name field** at the top renames the idol, for the players who may (see below). An anvil names an idol item
  too.

## Fuel: emeralds or experience

<img src="docs/media/fuel.webp" width="300" align="right" alt="The second page of an idol's menu: 64 emeralds in the slot, energy 64000, a full green bar, the line 'An emerald gives 1000 energy' and the two slots of the swap.">

**The idol pays, not the traveller.** An idol holds a charge, and the idol you leave from pays for the jump. Anyone
who can open an idol can charge it, so friends share the cost of a road, and a new player can travel on a charged
idol.

- **Emeralds** are the fuel by default. Right-click an idol with emeralds in your hand, put them into the slot of its
  menu, or feed it with a hopper. An emerald gives 1000 energy, and an idol holds up to 64 of them.
- **A short jump is free**: up to 48 blocks (three chunks) inside one dimension, from an idol and by totem; the menus
  say "Free" (a setting).
- **A longer jump** costs 50 energy and 1 more for each block, at most 1000 (one emerald) inside one dimension. A jump
  into another dimension costs 3000.
- **Jumps from a global or a departure idol** of the server are free (a setting).
- Nothing is lost while an idol waits. When you break your own idol, the emeralds in its slot drop.

*Right: the fuel page of a full idol, 64 emeralds.*

<br clear="right">

<img src="docs/media/fuel-experience.webp" width="300" align="right" alt="The level chooser of an idol in experience mode: your level 30, a slider set to 5 levels, the buttons 1, 5, 10 and All, the line 'Levels: 5 = points: 485 = energy: 9700' and the Charge button.">

**Experience** is the other fuel, for servers that choose it. Then a bottle stands where the emerald slot was, and it
opens a level chooser:

- set how many levels to pour in with the slider, the buttons - and +, or 1, 5, 10 and All;
- the chooser shows the points and the energy before you press **Charge**;
- your top levels go first: from level 30, five levels are 485 points and 9700 energy (50 points give 1000);
- it offers only whole levels that fit into the idol. Experience never comes back out.

*Right: the level chooser, set to pour 5 of 30 levels into an empty idol.*

<br clear="right">

## Swap a look in place

![Left: the fuel page of an idol after a swap, with a straw idol in the right slot. Right: four straw idols on a stone
floor, and a goat idol in the place of the fifth.](docs/media/swap.webp)

*A goat idol went into the left slot; the straw idol that stood there came out on the right, and the place is a goat
now. The name ("Miner's Supper") and its 64 emeralds stayed.*

Found a look you like? Open an idol's fuel page and put another idol into the left of the two lower slots. The idol
takes the new look at once; the old idol lies in the right slot. The name, the fuel, and every player's list and stars
stay. A swap costs 3 experience levels (a setting). Who may take the fuel out of an idol may swap it.

## Totems: an idol in your pocket

Two items take you to an idol from anywhere, with no idol under your feet. Each one carries its own charge.

![First person in a clearing with three idols before a mossy wall, facing the camera: the right hand holds a Totem of
Teleportation with the head of a desert idol, glinting with its charge; the left hand holds a Wither Totem of
Teleportation with a dark grey skull.](docs/media/totem-hands.webp)

*Both totems in the hands: a bound straw totem (right) and a wither totem (left).*

- **The Totem of Teleportation** (the straw totem) is a cross of sticks with a plain block of wood on top, a head not
  yet carved. Craft it with wheat on top, sticks and an ender pearl below. Hold it and right-click an idol: a screen
  asks whether to bind the totem to it. A bound totem wears the head of its idol on a thin cross of the idol's body,
  with its spots and moss. It leads to that one idol only. In the hand a totem is as big as a torch.
- **The Wither Totem of Teleportation** is a Totem of Teleportation crafted with a nether star. It wears our own wither
  skull in dark greys, on a cross of soul sand, and starts empty. Its menu is the list of the idols you know, with a
  house beside each row: press a house to make that idol the totem's home, press it again to clear it. It jumps to any
  idol of the list, and into other dimensions too.

![Two crafter screens. Above: wheat in the top middle cell, a stick, an ender pearl and a stick in the middle row, a
stick below the pearl, and a Totem of Teleportation as the result. Below: a Totem of Teleportation and a nether star,
and a Wither Totem of Teleportation as the result.](docs/media/totem-recipes.webp)

*The recipes: the straw totem (above) and the wither totem (below, shapeless).*

![Nine item frames in a row on a mossy stone brick wall: an unbound totem with a plain wooden head, then totems with
the heads of a desert, creeper, oak villager, cow, fox, end and straw idol, each on a cross of its idol's body, and a
wither totem at the end.](docs/media/totem-row.webp)

*An unbound totem, seven bound looks and a wither totem.*

- **Charge** a totem in its menu: right-click in the air. The emerald button takes emeralds from your inventory (or, on
  experience servers, levels). The charge never comes out again. A charged totem glints.

![Two menus side by side. Left: the straw totem's menu with the idol Cat's Pyramid 7 m away, a charge of 5000, "The way
home is free" and a "Go home" button. Right: the wither totem's list, its home Cat's Pyramid, a charge of 9000, and four
idols with "Free" and the distance, each with a house button; the house of Cat's Pyramid is
lit.](docs/media/totem-menus.webp)

*The straw totem's menu (left) and the wither totem's list with the houses (right).*

- **Go**: press "Go home" in the menu, or hold the right button for four seconds (an empty totem holds too when its
  way is free). The view narrows, a bar fills and the totem shivers; a step, a hit or letting go cancels the jump, and
  a cancel costs nothing. The price is the idols' price from where you stand; the wither totem pays three times as
  much. After a jump the totem rests for 30 seconds.

![First person during a cast: the view is narrowed, the bar "To Cat's Pyramid" is half full in purple, and purple
particles rise; the totem is in the right hand.](docs/media/totem-cast.webp)

*Holding the button: the cast to the idol Cat's Pyramid, half done.*

- **Give it away**: a totem takes anyone who holds it to its idol or home, even one he never learned. Arriving teaches
  it to him.
- **A broken idol**: when the bound idol is broken, the straw totem is unbound and keeps its charge.

![Third person, from the front: a player in a clearing holds a totem in each hand, the heads turned inward, toward
him; the idols and the mossy wall are behind him.](docs/media/totem-third.webp)

*In third person the totems' faces turn inward.*

## Whose idol is it?

- **Your own idols** are the ones you placed, and every idol in your claim (with Grief Protection). You break them as
  any block, and they drop.
- **An idol that is not yours** takes twice as long to break as obsidian, drops nothing, and then **explodes**: the
  blast and a strong wither hurt only the player who broke it. No block and no other creature is hurt.
- **Nothing else breaks an idol**: no TNT, no creeper, no wither and no dragon.
- **Renaming** is a server setting, `rename_by`: `own` (the default: only the player who placed it), `operators`
  (operators may rename any idol) or `anyone`. A rename keeps the idol, so it stays in everyone's list and stars.
- A server may keep the idols of villages and of the wild for operators. Everyone can still travel with them.

## For server owners

### Settings

The settings are in `craftorio_idols.toml`: for each world in `serverconfig/`, else in `config/`. A change takes
effect after a restart.

| Key | Default | What it does |
|---|---|---|
| `emerald` | `1000` | The energy of one emerald. It is the unit of energy in both fuel modes. |
| `fuel` | `"emeralds"` | The fuel of all idols: `"emeralds"` (the slot) or `"experience"` (the level chooser). |
| `experience_per_emerald` | `50` | In experience mode: the points that give one emerald's energy (1 to 10 000). |
| `free_distance` | `48` | A jump in the same dimension of at most this many blocks (the straight way, up and down too) is free, from an idol and by totem; menus say "Free". 0 turns it off. |
| `base` | `50` | The base cost of a jump in the same dimension. |
| `per_block` | `1` | The extra cost for each block of distance. |
| `max_same` | `1000` | The most that a jump in the same dimension costs. |
| `other_dimension` | `3000` | The cost of a jump into another dimension. |
| `admin_idols_free` | `true` | Jumps from a global or a departure idol cost nothing. When false, they pay with their own fuel. |
| `village_idols_need_operator` | `false` | Only operators break, empty or swap village idols. |
| `wild_idols_need_operator` | `false` | The same for the idols of the wild. |
| `explosion_power` | `6.0` | The blast that hurts a player who destroys an idol that is not his (0 is none; a creeper is 3). |
| `wither_level` | `4` | The wither level after that blast (0 is none). |
| `wither_seconds` | `30` | How long that wither lasts. |
| `rename_by` | `"own"` | Who may rename an idol: `own`, `operators` or `anyone`. |
| `swap_levels` | `3` | The experience levels that a swap costs (0 is free; creative players pay nothing). |
| `totem_channel_seconds` | `4` | How long a totem's jump takes to charge up (1 to 60). |
| `totem_cancel_on_move` | `true` | A step of more than half a block cancels a totem's jump. |
| `totem_cancel_on_damage` | `true` | A hit cancels a totem's jump. |
| `straw_totem_cooldown_seconds` | `30` | How long a straw totem rests after a jump (0 to 3600). |
| `wither_totem_cooldown_seconds` | `30` | The same for the wither totem. |
| `wither_totem_price_factor` | `3` | The wither totem pays this many times the idols' price (1 to 100). |

A change of the fuel loses nothing. In experience mode the emeralds in idols stay fuel and can still be taken out, but
no new ones go in. Back in emerald mode the energy from experience stays and is spent first.

### Admin idols and commands

- **Global Idol** (a golden Steve): in every player's list. A jump to it costs as to any other idol, and jumps from
  it are free. **Departure Idol** (a golden Alex): players leave from it for free, and nobody travels to it. Both are
  in the creative tab "Idols", have no recipe, always glow, and their look does not change.
- `/idols` is for operators and the server console.
- `/idols place <player|global|departure> <x> <y> <z> <north|east|south|west> [style] [name key]` places an idol (the
  side is where its face looks). An operator puts an idol into an old village with
  `/idols place player <x> <y> <z> <side> village`.
- `/idols list` lists every idol of the world; `/idols rename <id> <name>` renames one, whatever `rename_by` says.
- The admin idols have no recipe, so they are in the item tag `c:hidden_from_recipe_viewers`: JEI and other recipe
  viewers that read it leave them out. They stay in the creative tab "Idols" for operators.
- The list of all idols is in `<world>/horizon-mod-data/craftorio_idols/idols.json`.
- A data pack can replace the structure sets `craftorio_idols:wild_overworld`, `wild_swamp`, `wild_nether`,
  `wild_end` and `wild_deep`.

## What's new

- **0.4.0**: altars of the deep: the creeper and the skeleton idols in big caves, with 38 new names of the depths.
  Only new chunks get them. Also in the world now: the oak, stone, sandstone and terracotta villagers and smiths
  (rare, about one village altar in ten), the witch in swamps (one in four) and the netherrack piglin in the Nether.
  The admin idols are hidden from JEI (tag `c:hidden_from_recipe_viewers`).
- **0.3.6**: the wooden cross and the unbound totem's block are light oak.
- **0.3.5**: the cross is four of the head's pixels thick (0.3.4 was far too thin).
- **0.3.4**: the cross is as thin as two of the head's pixels, so its pixels are as big as the head's.
- **0.3.3**: the totems are named as vanilla's Totem of Undying: the Totem of Teleportation and the Wither Totem of
  Teleportation (the item ids stay). An empty totem starts by holding the button when its way is free. The wither totem
  has a cross of soul sand and a skull in the dark greys of a wither skeleton's, with a lighter top.
- **0.3.2**: a jump of up to 48 blocks in one dimension is free (`free_distance`), and the menus say "Free". A totem
  bound to a straw idol has a wooden cross.
- **0.3.1**: the totems are as big as a torch and held like one; the heads are smaller and face you; the cross is of
  the idol's material, and an unbound totem has a block of wood on top. A totem shivers during a cast, and a charged
  one glints.
- **0.3.0**: the straw totem and the wither totem: jump to an idol from anywhere.

## Compatibility, licence and credits

- **Game:** Horizon for Minecraft Java Edition 26.3. The mod is needed on the server and on the client.
- **Needs:** no other mod. The menu's library, Craftorio UI, is built into the file.
- **Works with, all optional:** Grief Protection (an idol in a claim is the claim owner's), Carry (its default
  settings do not pick idols up; an older `craftorio_carry.toml` adds `"craftorio_idols:*"` to `deny`), Knockout (a
  player downed by an idol's wither can be helped up), Craftorio Spawn (puts a global idol on the spawn's pedestal),
  Craftorio Biomes (its forests, its bayou and its other lands get the altars that fit them).
- **Licence:** LGPL-3.0-or-later (`LICENSE`). The concept art, the shapes and the colours of the idols are by the Craftorio
  owner; the textures are drawn by our own scripts. No code, model, texture or text of another mod is used. See
  `NOTICE.md`.
- **Credits:** the idea of stones that players learn and travel between comes from Waystones by BlayTheNinth. The
  in-game pictures on this page were taken with [BSL Shaders](https://modrinth.com/shader/bsl-shaders) by capttatsu.

## For developers

How to build, test, add a look or add names: [docs/DEVELOPING.md](docs/DEVELOPING.md).
