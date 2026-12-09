## ADDED Requirements

### Requirement: The teleport is a channel

A jump by totem SHALL come after a channel of `totem_channel_seconds` (4 by default). During it the player's view SHALL
narrow, a progress bar SHALL show under the crosshair, and portal particles and a quiet portal sound SHALL play. At the
end the player SHALL arrive on a free spot in front of the idol, as after a jump between idols, with the same effects.

#### Scenario: Home from the menu

- **WHEN** a player presses "Go home" and stands still for 4 seconds
- **THEN** he stands in front of his straw totem's idol, the charge paid the price, and the idol is in his list

### Requirement: Hold the button to cast

Holding the use button with a totem that can cast SHALL start the same channel: the straw totem to its idol, the
wither totem to its home. A use shorter than 6 ticks SHALL open the menu. Letting go during the channel SHALL cancel
it. A totem that cannot cast SHALL open the menu at once.

#### Scenario: A held wither totem

- **WHEN** a player holds the button with a charged wither totem whose home is the Village Idol
- **THEN** after 4 seconds he stands at the Village Idol

#### Scenario: A short click

- **WHEN** he clicks the button with the same totem
- **THEN** the list opens, and no bar showed

#### Scenario: No home

- **WHEN** he holds the button with a wither totem that has no home
- **THEN** the list opens at once with a hint about the house buttons

### Requirement: Movement and damage cancel

When `totem_cancel_on_move` is on, moving more than half a block SHALL cancel the channel. When
`totem_cancel_on_damage` is on, a hit SHALL cancel it. Changing the slot, dying or leaving SHALL always cancel it. A
cancelled channel SHALL cost no charge and start no cooldown.

#### Scenario: A zombie

- **WHEN** a zombie hits the player in the third second
- **THEN** he stays, reads that the teleport was cancelled, his view and the bar are back to normal, and he can start
  again at once

#### Scenario: Cancels off

- **WHEN** the server sets `totem_cancel_on_move = false` and the player walks during the channel
- **THEN** the channel goes on and he jumps from where he is at its end

### Requirement: A cooldown after a jump

After a jump the player's totems of that kind SHALL wait `straw_totem_cooldown_seconds` or
`wither_totem_cooldown_seconds` (30 by default), shown on the items as vanilla shows a cooldown.

#### Scenario: A second straw totem

- **WHEN** a player jumped with a straw totem 10 seconds ago and right-clicks another straw totem
- **THEN** nothing happens and both show the cooldown; his wither totem works
