# Installing Craftorio Idols

This page is written so that a person or an AI agent can follow it step by step. The player's page is
[README.md](../README.md); how to change the mod is in [DEVELOPING.md](DEVELOPING.md).

## What you need

- **Horizon**, the Minecraft Java Edition 26.3 client and server written in Rust
  ([horizon-rust/horizon](https://gitlab.com/horizon-rust/horizon)). The mod does not run on Fabric, NeoForge or
  Forge. Each release of the mod is built for one commit of upstream Horizon `main`: the release notes name it
  ("Built for Horizon 7fc2a3d3f2b (upstream main, 2026-12-09)"). A newer Horizon may need a new build.
- **One file**, `craftorio_idols.hmod` (mod id `craftorio_idols`). It is a WebAssembly mod: the same file works on
  every system, nothing is compiled on your machine, and the launcher asks no trust for native code. The menu's
  library, Craftorio UI, is built into it: install no other mod. The server and every client need the same file.

## A. Single player or a LAN host

1. Put `craftorio_idols.hmod` into `horizon-mods/` in the game folder (the folder that holds `options.txt`). Make the
   folder if it is not there.
2. Turn it on with a line in `horizon-mods.txt`, beside `options.txt`:

   ```
   mod.craftorio_idols:true
   ```
3. Start the game. The first start prepares the mod for a few seconds; later starts use a cache. The **Mods** screen of
   the game lists Craftorio Idols.

A LAN guest needs the same file in his own game folder, turned on the same way.

## B. A dedicated server

1. Put `craftorio_idols.hmod` into `horizon-mods/` of the server folder, and the line `mod.craftorio_idols:true` into
   `horizon-mods.txt` there.
2. Restart the server. The first start writes `config/craftorio_idols.toml` in the server folder (per world in
   `serverconfig/` when the world has one). Change what you need (the keys are in
   [README.md](../README.md#for-server-owners)) and restart.
3. Every player installs the same file (A). A player without it, or with another version, is refused at the join with
   the list of mods that differ.

## C. Building from source, for developers

The build needs two more checkouts beside this one: `horizon` (the game the mod is built for) and `horizon-ui`
(Craftorio UI, whose core is built in). `scripts/ci-sources.sh` fetches both at their pins: upstream Horizon at
`HORIZON_UPSTREAM_COMMIT` and Craftorio UI at `HORIZON_UI_COMMIT`. The release workflow runs the same steps:

```sh
git clone https://github.com/craftorio/horizon-idols-wasm
cd horizon-idols-wasm
scripts/ci-sources.sh   # fetches ../horizon and ../horizon-ui
make check
make wasm OUT=../out    # writes ../out/craftorio_idols.hmod
```

For another Horizon commit, check out `../horizon` at that commit yourself (the script then stops: it never changes
a checkout it did not make) and run `make check` and `make wasm`.

`make check` needs Rust (the Makefile picks the version) and Python 3. More in [DEVELOPING.md](DEVELOPING.md).

## Checks that it works

- The game's **Mods** screen lists Craftorio Idols with no red error line.
- In a new world, `/locate structure craftorio_idols:wild_plains` (or `wild_forest`, `wild_desert` and the others) finds a wild altar.
- A village made after the install has an idol altar.
- The creative tab **Idols** has every look.

## When something goes wrong

- **"Mods are missing" at a join:** the client and the server do not have the same mods at the same versions. Put
  the same `craftorio_idols.hmod` on both sides.
- **The game refuses the mod at the start:** the file was made for another Horizon version (the log names it). Use the
  release of the mod made for your Horizon.
- **Two mods with the id `craftorio_idols`:** the old native Craftorio Idols (`horizon-native-mods/craftorio_idols`)
  and this file cannot run together. Remove the native one.

Horizon's own guides: *Installing and using mods* and *WebAssembly mods* in its modding book, `docs/modding` of the
Horizon repository.
