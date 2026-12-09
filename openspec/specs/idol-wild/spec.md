# idol-wild Specification

## Purpose
TBD - created by archiving change surface-altar-sea-level. Update Purpose after archive.

## Requirements

### Requirement: A surface altar stands on open land

A wild altar of the surface (the Overworld's groups) SHALL stand on a floor at the sea level or over it. A floor of
the noise under the sea level SHALL NOT carry an altar, even where it is open to the sky.

#### Scenario: A cave that opens to the sky

- **WHEN** a spot of a desert is a pit of the noise, its floor 40 blocks under the sand round it and under the sea
  level
- **THEN** no altar stands there, and the chunk tries its other spots

#### Scenario: Land at the sea level

- **WHEN** a spot is dry land whose first free cell is at the sea level
- **THEN** an altar may stand there
