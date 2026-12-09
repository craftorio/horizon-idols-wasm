"""The stone of an idol against vanilla's block (design D7 of idols-biome-tint): the average colour of each material's
own surface beside that of the vanilla block it copies.

The tools never read the game's files, so the vanilla averages are a table of numbers, vanilla_tones.json, which this
script writes from a game's assets folder. A test (tests/test_tones.py) compares the materials with it.

Usage: python3 -I tools/tones.py <assets folder>   (writes tools/vanilla_tones.json; the folder has minecraft/textures)
       python3 -I tools/tones.py --table           (prints every material against its block)
"""
import json
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import geometry  # noqa: E402
import materials  # noqa: E402
import paint  # noqa: E402

FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "vanilla_tones.json")
# The vanilla block (its texture) that each material copies. Marble and the mobs' own looks copy none.
BLOCKS = {
    "stone": "stone", "cobblestone": "cobblestone", "smooth_stone": "smooth_stone", "andesite": "andesite",
    "deepslate": "deepslate", "deepslate_tiles": "deepslate_tiles", "dirt": "dirt", "cow": "stone",
    "sandstone": "sandstone", "smooth_sandstone": "sandstone_top", "terracotta": "terracotta",
    "copper": "copper_block", "oxidized_copper": "oxidized_copper", "iron": "iron_block", "gold": "gold_block",
    "diamond": "diamond_block", "calcite": "calcite", "sheep": "polished_diorite", "dripstone": "dripstone_block",
    "obsidian": "obsidian", "nether_bricks": "nether_bricks", "blackstone": "blackstone", "purpur": "purpur_block",
    "bone": "bone_block_side", "acacia": "stripped_acacia_log", "oak": "stripped_oak_log",
    "spruce": "stripped_spruce_log", "dark_oak": "stripped_dark_oak_log", "pale_oak": "stripped_pale_oak_log",
    "packed_ice": "packed_ice", "straw": "hay_block_side", "mud_bricks": "mud_bricks",
}
# Stone and earth: within 5 % of vanilla's block (the owner, 2026-12-06).
STONE_AND_EARTH = ["stone", "cobblestone", "smooth_stone", "andesite", "deepslate", "deepslate_tiles", "dirt", "cow",
                   "mud_bricks"]
# Off by more than that and kept as it is: the dragon's face must read on obsidian (the owner, 2026-12-06). Every other
# material is within 5 % too. A hat of wood is one tone lighter than its material (materials.of): the
# sample here is the material's own surface, without them.
KEEP = ["obsidian"]
# How close a material must be: its luminance, and each channel.
SHARE, CHANNEL = 0.05, 8
# The size of the sample, in pixels, and how many faces of it.
SIDE, FACES = 16, 24


def luminance(rgb):
    return 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]


def average(pixels):
    """The average RGB (and luminance) of opaque pixels."""
    seen = [p[:3] for p in pixels if len(p) < 4 or p[3] > 0]
    rgb = [round(sum(p[i] for p in seen) / len(seen), 1) for i in range(3)]
    return {"rgb": rgb, "luminance": round(luminance(rgb), 1)}


def sample(name):
    """The material's own surface (grain.py in its body tones, as an idol's plain faces have it): FACES faces of SIDE
    by SIDE pixels, without bevels, pits, faces or plants."""
    block = materials.of(name)
    e = geometry.box("sample", [0, 0, 0], [SIDE, SIDE, SIDE], "body", "plinth", outline=None)
    e.update(grain=block["grain"], colours=block["body"])
    pixels = []
    for i in range(FACES):
        grid = paint.surface(paint.rng("tones", name, i), e, "north", SIDE, SIDE)
        pixels += [c for row in paint.to_rgb(grid, e) for c in row]
    return pixels


def ours(name):
    return average(sample(name))


def vanilla():
    with open(FILE, encoding="utf-8") as f:
        return json.load(f)


def off(name, table=None):
    """How far the material is from its block: (share of luminance, the largest channel difference)."""
    mine, theirs = ours(name), (table or vanilla())[BLOCKS[name]]
    share = mine["luminance"] / theirs["luminance"] - 1
    return share, max(abs(a - b) for a, b in zip(mine["rgb"], theirs["rgb"]))


def write(assets):
    out = {}
    for block in sorted(set(BLOCKS.values())):
        with Image.open(os.path.join(assets, "minecraft", "textures", "block", block + ".png")) as image:
            frame = image.convert("RGBA").crop((0, 0, image.width, image.width))  # the first frame
            out[block] = average(list(frame.get_flattened_data()))
    with open(FILE, "w", encoding="utf-8") as f:
        f.write(json.dumps(out, indent=2) + "\n")


def table():
    rows = []
    for name, block in BLOCKS.items():
        share, channel = off(name)
        rows.append((name, ours(name)["luminance"], block, vanilla()[block]["luminance"], share, channel))
    for name, mine, block, theirs, share, channel in sorted(rows, key=lambda r: abs(r[4])):
        print(f"{name:18} {mine:6.1f}  {block:24} {theirs:6.1f}  {share * 100:+6.1f} %  channel {channel:5.1f}")


def main(argv):
    if argv[:1] == ["--table"]:
        table()
        return 0
    if not argv:
        print(__doc__)
        return 2
    write(argv[0])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
