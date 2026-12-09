## ADDED Requirements

### Requirement: Idols is one WebAssembly mod in this repository

Craftorio Idols SHALL be built from this repository as one WebAssembly mod with the id `craftorio_idols`, the name
"Craftorio Idols", the version `0.2.0` and `side = "both"`. Its manifest SHALL have no `[native]` table and no
`[dependencies]`. A player and a server SHALL need only its `.hmod` file, with no other mod, no compile and no consent
for native code.

#### Scenario: A server with Idols only

- **WHEN** a server and a client have only `craftorio_idols.hmod` in `horizon-mods/`
- **THEN** the client joins, and a player crafts an idol, fuels it, learns it and travels to a second idol

#### Scenario: A client of the old native release

- **WHEN** a client with the native Idols `0.1.0` joins a server with the wasm Idols `0.2.0`
- **THEN** the join is refused with a message that names `craftorio_idols` and both versions

### Requirement: The native and the wasm Idols are never loaded together

The server's mod list SHALL name `craftorio_idols` once. A test client of the wasm mod SHALL be built without the
native Idols. The check of `mods.toml` SHALL refuse a mod id that is listed twice.

#### Scenario: Both in mods.toml

- **WHEN** `mods.toml` lists `craftorio_idols` in `[[native]]` and in `[[wasm]]`
- **THEN** `horizon-mods-deps.py` prints a line that names `craftorio_idols` and exits with status 1, and the release
  stops

### Requirement: The CUI core is built in under Idols' name

Idols SHALL build in the CUI core with no features (no command, no HUD, no demo) and with the ids of
`craftorio_idols`: the payload channels `craftorio_idols:cui_s2c` and `craftorio_idols:cui_c2s`. Idols SHALL forward
every hook that the core lists in `hooks::FORWARDS`. In a hook that Idols also uses for its own work, the core's call
SHALL come first.

#### Scenario: The idol menu

- **WHEN** a player opens a fuelled idol
- **THEN** the menu shows the list, the fuel slot and the charge slider, and each widget reacts to a click, a drag
  and the scroll wheel

#### Scenario: A missed forward

- **WHEN** a hook of `hooks::FORWARDS` has no forward in Idols
- **THEN** `cargo test` fails and names the hook

### Requirement: Idols runs beside the native CUI

Idols SHALL work on a server and a client that also run the native `craftorio_ui` and its dependents. Idols SHALL
register nothing in the namespace `craftorio_ui`. A click on a widget of one copy SHALL reach only that copy.

#### Scenario: Idols with Knockout and Curios

- **WHEN** a server and its clients run `craftorio_ui`, Knockout, Curios and the wasm Idols
- **THEN** the idol menu works, Knockout's body menu works, and the Curios screen works, each as alone

### Requirement: The texts of the core are in Idols' lang files

Idols' lang files (en, ru, uk) SHALL have each key of the CUI core with the core's text.

#### Scenario: A core key in Russian

- **WHEN** the test reads Idols' `ru_ru.json`
- **THEN** it has `craftorio_ui.checked` with the same text as CUI's `ru_ru.json`, and the same for each core key
  and language

### Requirement: The art is made in this repository

`tools/` and `art-source/` SHALL be in this repository, and `make check` SHALL fail when the committed `assets/` and
`data/` differ from what `tools/idols.py` writes.

#### Scenario: A texture changed by hand

- **WHEN** a texture in `assets/craftorio_idols/textures/` differs from the generator's output
- **THEN** `make check` fails and names the file

### Requirement: The hot hooks stay within the budget

On wasm, the hooks `block_break_progress_update`, `level_tick_post`, `server_tick` and `player_break_speed` SHALL NOT
add more than 0.5 ms to the server's mean tick time, and SHALL NOT bring a tick over 50 ms that the native build does
not have, against the native build in the same scene.

#### Scenario: Mining beside an idol

- **WHEN** a player mines stone beside an idol for 60 seconds, once with the native and once with the wasm build
- **THEN** the wasm build's mean tick time is at most 0.5 ms over the native one
