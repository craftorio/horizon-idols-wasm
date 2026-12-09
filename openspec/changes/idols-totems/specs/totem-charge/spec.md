## ADDED Requirements

### Requirement: A totem keeps its own charge

A totem SHALL hold energy in the idols' unit, up to the energy of a full idol slot, and SHALL pay its jumps from it.
The charge SHALL NOT be taken back out.

#### Scenario: A jump pays

- **WHEN** a straw totem with a charge of 3000 takes its holder 400 blocks to its idol, with the default settings
- **THEN** its charge is 2550

### Requirement: The totem's menu

A right-click with a totem in the air or on a block that is not an idol SHALL open the totem's menu, with no block. It
SHALL show the charge and a way to charge the totem; the straw totem's bound idol, the price home and a go button; the
wither totem's home and the list of idols the holder can travel to, from where he stands. The menu SHALL close when the
totem leaves the hand.

#### Scenario: The straw totem's menu

- **WHEN** a player right-clicks the air with a straw totem bound to his base
- **THEN** the menu shows the base's head and name, the distance, the charge, the price of the jump and "Go home"

#### Scenario: Not enough charge

- **WHEN** the charge is less than the price
- **THEN** "Go home" is grey, and its tooltip says that the charge is short

### Requirement: Charge with the server's fuel

In emerald mode the menu SHALL take emeralds from the player's inventory into the totem by a chooser of how many. In
experience mode it SHALL take levels by the idols' levels chooser. A creative player SHALL fill the totem for free.

#### Scenario: Emeralds

- **WHEN** a player with 10 emeralds chooses 5 and confirms, in emerald mode
- **THEN** he has 5 emeralds and the totem has 5000 more energy

#### Scenario: Experience

- **WHEN** a player chooses 3 levels and confirms, in experience mode
- **THEN** he loses those levels and the totem gets their energy

### Requirement: The wither totem's list and price

The wither totem's list SHALL follow the rules of an idol's list: his marked idols first, then global idols, then the
nearest, all dimensions, never a departure idol. A jump SHALL cost the idols' price from the player's spot times
`wither_totem_price_factor`.

#### Scenario: Into the Nether

- **WHEN** a player in the Overworld picks a Nether idol of his list, with the default settings
- **THEN** the jump costs 9000

### Requirement: A short jump is free

A jump inside one dimension of at most `free_distance` blocks (48 by default, the straight way between the start and
the idol, up and down too, rounded up) SHALL cost nothing: from an idol, by straw totem and by wither totem (three
times nothing). A longer jump SHALL cost as before (50 and 1 a block, at most 1000; another dimension 3000).
`free_distance = 0` SHALL turn it off. The menus SHALL say "Free" in place of the price of such a jump (en, ru, uk).

#### Scenario: Near and far

- **WHEN** a player jumps 47 or 48 blocks from an idol, by straw totem or by wither totem
- **THEN** the jump costs nothing, and the list row or the straw totem's menu says "Free"
- **WHEN** the way is 49 blocks
- **THEN** it costs 99 (the wither totem 297)

#### Scenario: An empty totem near home

- **WHEN** a player holds the button with an empty straw totem within `free_distance` of its idol, or an empty wither
  totem within it of its home
- **THEN** the channel starts and the jump costs nothing
- **WHEN** he is farther away
- **THEN** the totem's menu opens, with the price and "Not enough charge"

