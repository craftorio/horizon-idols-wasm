## ADDED Requirements

### Requirement: Every feature of the native Idols is in the wasm Idols

The wasm Idols SHALL do all that the native Idols at the copy's commit does, with the same looks, texts, sounds,
particles, costs and settings. Nothing SHALL be left out. A difference found in the parity check SHALL be fixed, or
the owner SHALL accept it by name. Each scenario below is played on the native and on the wasm side with the same seed
and commands, with a screenshot of the same name on each side.

#### Scenario: Craft and place

- **WHEN** a player crafts a Straw Idol (an ender pearl, two emeralds, four wheat, two planks) and places it
- **THEN** one idol of two blocks stands, faces the player, and the creative tab has all 48 looks

#### Scenario: Learn and travel

- **WHEN** a player right-clicks two idols and clicks the second one in the first one's list
- **THEN** he stands in front of the second idol, the first idol's fuel goes down by 50 and 1 a block (at most 1000),
  and the portal particles and the sound play

#### Scenario: The list

- **WHEN** a player knows eight idols, two of them starred, one global, one in the Nether
- **THEN** the list shows the starred first, then the global, then the nearest of this dimension, then the Nether one
  with its cost of 3000; pages of 6; the cross asks before it forgets; the global idol's cross is a grey button

#### Scenario: Fuel with emeralds

- **WHEN** a player puts emeralds into the slot, right-clicks with emeralds in hand, or a hopper feeds an idol
- **THEN** each emerald gives 1000 energy, up to 64, and the heart shows the step: dark, blinking, three steps of light

#### Scenario: Fuel with experience

- **WHEN** the server has `fuel = "experience"` and a player of level 30 pours 5 levels
- **THEN** the chooser shows 485 points and 9700 energy, and the idol gets them

#### Scenario: Swap a look

- **WHEN** a player puts a goat idol into the swap slot of a straw idol with a name and 64 emeralds
- **THEN** the place is a goat idol with the same name, fuel and lists; the straw idol is in the other slot; 3 levels
  are paid

#### Scenario: Whose idol

- **WHEN** a player breaks his own idol, and then an idol of another player
- **THEN** his own drops with its emeralds; the other takes twice as long as obsidian, drops nothing, and its blast and
  wither hurt only him

#### Scenario: Explosions

- **WHEN** TNT, a creeper and a wither explode beside an idol
- **THEN** the idol stands

#### Scenario: Rename

- **WHEN** `rename_by` is `own`, `operators` and `anyone` in turn, and players of each kind rename an idol in its menu
  or with an anvil
- **THEN** only the allowed players rename it, and it stays in every list

#### Scenario: Names of places

- **WHEN** a client in English, one in Russian and one in Ukrainian open the same idol
- **THEN** each reads the place's name in his own language, and no name repeats in the world

#### Scenario: Village altars

- **WHEN** a new world is made with the seed of the baseline
- **THEN** the same villages of plains, desert, savanna, snowy and taiga have an altar at the same place, with the same
  look

#### Scenario: Wild altars

- **WHEN** `/locate structure` finds each of the 9 wild altars (plains, forest, swamp, mountain, snowy, desert, Nether,
  End, the dark End)
- **THEN** each stands at the same place with the same blocks, idol and fallen stones as on the native side

#### Scenario: Looks in the world

- **WHEN** idols of all 48 looks stand in a row by day and by night, and a pig idol stands in a savanna
- **THEN** the models, the ears and horns over the upper block, the biome's colour of the plants, the glowing eyes and
  hearts, the light level and each look's particles are as on the native side

#### Scenario: Admin commands

- **WHEN** an operator runs `/idols place global`, `/idols place departure`, `/idols list` and `/idols rename`
- **THEN** the results and the feedback lines are as on the native side, and jumps from a global or departure idol are
  free with `admin_idols_free = true`

#### Scenario: Settings

- **WHEN** each key of `craftorio_idols.toml` is set to a value other than its default
- **THEN** the game follows it as the native side does

#### Scenario: Other mods

- **WHEN** Grief Protection, Carry and Craftorio Spawn run on the same server
- **THEN** an idol in a claim belongs to the claimer, Carry does not pick up an idol, and the spawn's global idol is
  placed

### Requirement: A world of the native Idols loads

A world saved with the native Idols `0.1.0` SHALL load with the wasm Idols with its idols, their looks, fuel and names,
the players' learned and starred idols, the guard's records and the list in `horizon-mod-data/craftorio_idols/`. No
converter SHALL be needed.

#### Scenario: An old world

- **WHEN** a world with three placed idols (one learned, one renamed, one full of fuel) and a found wild altar is opened
  with the wasm build
- **THEN** the idols stand with their fuel and names, and the player's list shows the learned one as before
