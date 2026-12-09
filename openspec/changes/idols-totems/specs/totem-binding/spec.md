## ADDED Requirements

### Requirement: Bind a straw totem through a confirm

A right-click on an idol with a straw totem SHALL learn the idol and open a confirm screen, not the idol's menu. The
screen SHALL show the binding now and this idol, a comment, and the buttons to bind and to cancel. Only the confirm
SHALL change the binding. A departure idol SHALL NOT be bound.

#### Scenario: The first binding

- **WHEN** a player right-clicks his idol with an unbound straw totem and presses "Bind"
- **THEN** the totem is bound to that idol and shows its head

#### Scenario: A stray click

- **WHEN** he right-clicks another idol with a bound straw totem and presses "Cancel" or closes the screen
- **THEN** the totem keeps its first idol

#### Scenario: Bind anew

- **WHEN** he presses "Bind" on the screen of another idol
- **THEN** the totem leads to the new idol only, and the screen had said which idol it forgets

#### Scenario: The same idol

- **WHEN** he right-clicks the idol his totem is bound to
- **THEN** no screen opens and the action bar says that the totem is bound to this idol already

#### Scenario: A wither totem on an idol

- **WHEN** he right-clicks an idol with a wither totem
- **THEN** the idol's menu opens as with an empty hand

### Requirement: The bound idol is gone

When the bound idol is gone, the straw totem SHALL become unbound and keep its charge.

#### Scenario: A broken idol

- **WHEN** someone breaks the idol of a straw totem and the holder tries the totem
- **THEN** he reads that its idol is gone, the totem is unbound, and its charge is the same

### Requirement: The wither totem has one home

Each row of the wither totem's list SHALL have a house button beside the star and the forget cross, with a tooltip. A
press SHALL make that idol the totem's only home; a press on the home SHALL clear it. The home SHALL go with the totem.

#### Scenario: Set a home

- **WHEN** a player presses the house of the Village Idol in his wither totem's list
- **THEN** that house turns yellow, any other house is grey, and the header says "Home: Village Idol"

#### Scenario: Move the home

- **WHEN** he presses the house of another idol
- **THEN** that idol is the home and the Village Idol is not

#### Scenario: Clear the home

- **WHEN** he presses the yellow house
- **THEN** the totem has no home
