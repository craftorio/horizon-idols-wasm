# Installing Craftorio Idols

This page is written so that a person or an AI agent can follow it step by step. The player's page is
[README.md](../README.md); how to change the mod is in [DEVELOPING.md](DEVELOPING.md).

## What you need

- **Horizon**, the Minecraft Java Edition 26.3 client and server written in Rust
  ([horizon-rust/horizon](https://github.com/horizon-rust/horizon)), with its launcher. The mod does not run on Fabric,
  NeoForge or Forge.
- **Two native mods.** Both go on the server and on every client, at the same versions:

| Mod | Mod id | Source | What it is |
|---|---|---|---|
| Craftorio UI | `craftorio_ui` | [craftorio/horizon-ui](https://github.com/craftorio/horizon-ui) | The library the menu is built with. Required |
| Craftorio Idols | `craftorio_idols` | [craftorio/horizon-idols](https://github.com/craftorio/horizon-idols) | This mod |

- **The right Horizon build.** A native mod is compiled against one exact Horizon build: `[native] horizon = "<commit>"`
  in each `horizon-mod.toml`. Both mods must name the same build, and the launcher must have that build's prebuilt
  game. If it does not, the build stops and names the commit it needs.
- **Trust in native code.** Native mods are Rust code that runs with your rights. The launcher asks once; on the
  command line it is `--trust-native-code`.

## A. Single player or a LAN host, from GitHub

1. Install Craftorio UI first, then Craftorio Idols:

   ```sh
   horizon-launcher mods add-github https://github.com/craftorio/horizon-ui --trust-native-code
   horizon-launcher mods add-github https://github.com/craftorio/horizon-idols --trust-native-code
   ```

   Or, in the launcher: **Mods > Add from GitHub**, once for each link. A link to a release
   (`.../releases/tag/TAG`) or a commit (`.../commit/SHA`) installs that exact version.
2. Turn both on, if the launcher did not: `horizon-launcher mods enable <project>`, or the switch on the **Mods** page.
3. Start the game. The launcher builds both mods the first time; this takes a few minutes. The **Mods** screen of the
   game lists Craftorio UI and Craftorio Idols.

## B. Single player, by hand

1. Get both mods as `.hmod` files, or as folders: a clone of each repository works, since a native mod's folder and
   its `.hmod` have the same layout.
2. Put both into `horizon-native-mods/` in the game folder (the folder that holds `options.txt`).
3. Turn them on with two lines in `horizon-mods.txt`, beside `options.txt`:

   ```
   mod.craftorio_ui:true
   mod.craftorio_idols:true
   ```
4. Start the game; the launcher builds them.

## C. A dedicated server

1. Put both mods into one folder (`MODS` below), as `.hmod` files or as folders.
2. Build a server engine with them. `HORIZON_TAG` is the Horizon release or nightly whose build the mods name; `OUT`
   must not exist yet:

   ```sh
   horizon-launcher native-build MODS --server-output OUT --version HORIZON_TAG --trust-native-code
   ```

   It prints the path of the engine it made.
3. Point the server at that engine and restart it:

   ```sh
   horizon-server --dir SERVER config set engine.path=/absolute/path/to/horizon-engine
   horizon-server --dir SERVER restart
   ```
4. The first start writes `config/craftorio_idols.toml` in the server folder. Change what you need (the keys are in
   [README.md](../README.md#settings)) and restart.
5. Every player installs the same two mods (A or B). A player without them, or with other versions, is refused at the
   join with the list of mods that differ.

## D. Building from source, for developers

The two repositories must stand side by side, because Craftorio Idols finds Craftorio UI at `../horizon-ui`:

```sh
git clone https://github.com/craftorio/horizon-ui
git clone https://github.com/craftorio/horizon-idols
cd horizon-idols
make check
```

`make check` needs Rust (the Makefile picks the version) and Python 3. More in [DEVELOPING.md](DEVELOPING.md).

## Checks that it works

- The game's **Mods** screen lists both mods with no red error line.
- In a new world, `/locate structure craftorio_idols:wild_plains` (or `wild_forest`, `wild_desert` and the others) finds a wild altar.
- A village made after the install has an idol altar.
- The creative tab **Idols** has every look.

## When something goes wrong

- **"Mods are missing" at a join:** the client and the server do not have the same mods at the same versions. Install
  the same two on both sides.
- **The build names a Horizon commit it cannot find:** the mods were made for another Horizon build. Use the Horizon
  release that the mods' release notes name, or a release of the mods made for your Horizon.
- **The menu does not open:** Craftorio UI is missing or off.

Horizon's own guides: *Installing and using mods* and *Native mods* (install from GitHub, standalone server export)
in its modding book, `docs/modding` of the Horizon repository.
