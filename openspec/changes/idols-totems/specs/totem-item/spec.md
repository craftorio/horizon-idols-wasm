## ADDED Requirements

### Requirement: Two totems, each with a reason

The mod SHALL add the straw totem and the wither totem, one item in a stack each. The straw totem SHALL be the way home
to one idol that a player chose, from anywhere. The wither totem SHALL be the idols' list without an idol, at three
times the price, for the late game.

#### Scenario: Craft a straw totem

- **WHEN** a player puts a wheat over a stick, an ender pearl and a stick in a row, and a stick under the pearl, in a
  crafting grid
- **THEN** he gets one unbound straw totem with no charge

#### Scenario: Craft a wither totem

- **WHEN** he puts a straw totem with a charge of 5000 and a nether star into a crafting grid
- **THEN** he gets one wither totem with no charge and no home

#### Scenario: Totems do not stack

- **WHEN** he picks up a second straw totem
- **THEN** it takes a slot of its own

### Requirement: The look of a totem

A totem SHALL be a cross of sticks with a head on top. A bound straw totem SHALL show the head of its idol's look, for
every look of the idols, without art of its own, on a cross of that look's body material. An unbound straw totem SHALL
show a plain block of wood, as big as a head and with no face, on a wooden cross: a head not yet carved. A wither totem
SHALL always show our own black wither skull, drawn as the idol heads are.

#### Scenario: Bound to a desert idol

- **WHEN** a player binds a straw totem to a desert idol
- **THEN** the totem in his hand, in the slot and on the ground shows the desert idol's jackal head on the cross

#### Scenario: A new look

- **WHEN** an update adds a row to the idols' looks
- **THEN** a straw totem bound to such an idol shows that row's head

### Requirement: The tooltip says what the totem holds

The tooltip of a totem SHALL show its charge in the server's fuel, the straw totem's bound idol or "Not bound", and the
wither totem's home or "No home", in the player's language.

#### Scenario: A renamed idol

- **WHEN** the owner of the bound idol renames it
- **THEN** the totem's tooltip shows the new name within a second while the totem is in the hand

### Requirement: The totems' names

In the game the straw totem SHALL be named "Totem of Teleportation" (ru "Тотем телепортации", uk "Тотем
телепортації") and the wither totem "Wither Totem of Teleportation" (ru "Тотем телепортации иссушителя", uk "Тотем
телепортації візера"), as vanilla's Totem of Undying. The item ids SHALL stay `straw_totem` and `wither_totem`.

#### Scenario: An old stack

- **WHEN** a player has a straw totem from 0.3.2
- **THEN** it is the same item, named "Totem of Teleportation", with its charge and its idol
