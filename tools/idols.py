"""Write the idols of Craftorio Idols from art-source/ and the table of looks: models, textures, block states, item
models, the block declarations, loot tables, the creative tab, the pickaxe tag, the recipe and the language files.

A look (a row of assets/craftorio_idols/looks.json) is a head, colours, and its models and textures. The idol's block
has every look as its state `style`, and its charge as its state `charge` (charge.py): the strip gets brighter with it.
An idol is two blocks tall: the lower block draws all of it, and the upper block (TOP) is only its outline. Vanilla's
model boxes end at 32 pixels; what is higher (ears, horns) is drawn by the mod's model loader (src/tall.rs).

Usage: python3 -I tools/idols.py <folder>           (writes the files into the folder: the repository, or a temp one)
       python3 -I tools/idols.py --check <folder>   (compares with the files there; exit 1 on a change)
"""
import json
import os
import sys

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import charge  # noqa: E402
import flow  # noqa: E402
import geometry  # noqa: E402
import icons  # noqa: E402
import lang  # noqa: E402
import materials  # noqa: E402
import output  # noqa: E402
import paint  # noqa: E402
import particles  # noqa: E402
import plants  # noqa: E402
import pocket  # noqa: E402
import recipe  # noqa: E402
import spots  # noqa: E402
import strips  # noqa: E402
import styles  # noqa: E402
import turn  # noqa: E402
import variants  # noqa: E402
import village  # noqa: E402
import wild  # noqa: E402

M = "craftorio_idols"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ART = os.path.join(ROOT, "art-source")
with open(os.path.join(ROOT, "assets", M, "looks.json"), encoding="utf-8") as f:
    LOOKS = json.load(f)
# The admin idols: each block has one look, which no other idol has.
with open(os.path.join(ROOT, "assets", M, "admin.json"), encoding="utf-8") as f:
    ADMIN = json.load(f)
ROWS = LOOKS + ADMIN
with open(os.path.join(ROOT, "assets", M, "world.json"), encoding="utf-8") as f:
    WORLD = json.load(f)
# For each look: name of the art's files, head (heads.py), style and colours (styles.py and the light strip of
# art-source), proportions (variants.py). The first one is the fallback.
IDOLS = [(f"{look['id']}_idol", look["head"], look["id"], "A") for look in LOOKS]
ADMINS = {f["block"]: (f"{f['id']}_idol", f["head"], f["id"], "A") for f in ADMIN}
# The one that players craft.
CRAFTED = next(idol for idol in IDOLS if idol[2] == WORLD["crafted"])
# A look can be another one's head in another material (`material` in its row, materials.py): {look: the other one}. It
# has the other one's light and eyes, and their textures.
MATERIAL = {look["id"]: look["material"] for look in ROWS if "material" in look}
FIRST = {look["id"]: next(o["id"] for o in ROWS if o["head"] == look["head"]) for look in ROWS if look["id"] in MATERIAL}
# The second stone of a look, in patches (spots.py), where its row has `spots`.
SPOTS = {look["id"]: look["spots"] for look in ROWS if "spots" in look}
# The plants on a look (plants.py): moss (`moss` in its row), grass (`grass`) or vines (`vines`).
PLANTS = {look["id"]: plants.kind(look) for look in ROWS if plants.kind(look)}
# What a look is above the line (turn.py), where its row has `above`: the mob's own look, a material too.
ABOVE = {look["id"]: look["above"] for look in ROWS if "above" in look}
# The style of a look (styles.py): its own, or that of another one (`colours` in its row).
COLOURS = {look["id"]: look.get("colours", look["id"]) for look in ROWS}
COLOURS.update({look: COLOURS[first] for look, first in FIRST.items()})
# What is in the strip of a look (strips.py); None: lava.
STRIP = {look["id"]: look.get("strip") or materials.MATERIALS.get(look.get("material"), {}).get("strip")
         or styles.STYLES[COLOURS[look["id"]]].get("strip") for look in ROWS}
# A mossy look has the stone of its clean one (`moss` in its row).
CLEAN = {look["id"]: look["moss"] for look in ROWS if "moss" in look}
# The block state properties that are an idol's look, which its item keeps (src/look.rs has the same list).
LOOK = ["style"]
# The player idol first, then the admin idols (no recipe).
BLOCKS = ["idol", "global_idol", "departure_idol"]
TOP = "idol_top"
# The model's front looks north.
TURN = {"north": 0, "east": 90, "south": 180, "west": 270}


# The turn about y in first person that points a head's face (its north side) at the camera: an item in the right hand
# is right of and below the eye, so the face turns back and a little inward. The engine mirrors the left hand
# (rotation y and z, translation x), so the same number serves both hands. 225 and 45 (before 0.3.1) turned the face
# aside in the right hand and away in the left.
FACE_TO_PLAYER = 145

def art(rel):
    with open(os.path.join(ART, rel)) as f:
        return json.load(f)


def build(idol):
    """The elements, the texture places and the textures of one idol."""
    block, head, look, variant = idol[:4]
    biome = COLOURS[look]
    elements = styles.colour(variants.idol(variant, head), biome, MATERIAL.get(look))
    glow = materials.MATERIALS.get(MATERIAL.get(look), {}).get("glow")
    for e in elements if glow else ():
        if not e["glow"]:
            e["light"] = glow
    used = {e["tex"] for e in elements}  # a style whose eyes do not glow has no eye texture
    widths = {t: w for t, w in {"body": 64, "head": 32, "core": 32, "eye": 16}.items() if t in used}
    places, sides = {}, {}
    for tex, width in widths.items():
        places[tex], sides[tex] = geometry.pack(elements, tex, width)
    folder = f"{CLEAN[look]}_idol" if look in CLEAN else block
    textures = {tex: f"{M}:block/{folder}/{tex}" for tex in widths}
    if look in FIRST:
        textures.update({tex: f"{M}:block/{FIRST[look]}_idol/{tex}" for tex in ("core", "eye")
                         if tex in textures and (tex == "eye" or STRIP[look] == STRIP[FIRST[look]])})
    if look in PLANTS:
        plants.add(places, sides, textures, f"{M}:block/{block}")
    return elements, places, sides, textures


def images(idol, elements, places, sides, textures):
    """{texture id: PIL image}: the textures at full charge, and the core of each lower step."""
    biome = COLOURS[idol[2]]
    style = {**styles.STYLES[biome], **strips.STRIPS.get(STRIP[idol[2]], {})}
    colour = style.get("light") or art("manifest.json")["light_strip"]["colors"][biome]
    glow = paint.glow_palette(colour, style.get("deep"), style.get("hot"))
    above = styles.colour([dict(e) for e in elements], biome, ABOVE[idol[2]]) if idol[2] in ABOVE else None
    other = styles.colour([dict(e) for e in elements], biome, SPOTS[idol[2]]) if idol[2] in SPOTS else None
    out, plant = {}, PLANTS.get(idol[2])
    for tex, tid in ((t, i) for t, i in textures.items() if t in places and not t.startswith("plants_")):
        for step in range(len(charge.STEPS)) if tex == "core" else [charge.FULL]:
            image = Image.new("RGBA", (sides[tex], sides[tex]), (0, 0, 0, 0))
            paint.draw(image, elements, places[tex], tex, charge.glow(glow, step), tid)
            if other and tex in plants.TEXTURES:
                second = Image.new("RGBA", image.size, (0, 0, 0, 0))
                paint.draw(second, other, places[tex], tex, glow, tid)
                image = spots.mix(image, second, elements, places[tex], tex)
            covered = set()
            if above and tex in plants.TEXTURES:
                mob = Image.new("RGBA", image.size, (0, 0, 0, 0))
                # the mob's grain keeps the key of the texture it had when the moss was painted into it
                paint.draw(mob, above, places[tex], tex, glow, tid + ("_mossy" if plant == "moss" else ""))
                covered = turn.above(elements, places[tex], tex)
                image = turn.mix(image, mob, covered)
            if plant and tex in plants.TEXTURES:
                found = plants.pixels(plant, elements, places[tex], tex, covered)
                if found:
                    out[textures[plants.key(tex)]] = plants.overlay(sides[tex], found)
            out[tid + charge.suffix(step)] = image
        if tex == "eye":
            if above:  # the light behind the mob's own face
                paint.draw(out[tid], above, places[tex], tex, glow, tid)
            out[tid + charge.suffix(0)] = charge.dull(out[tid])
    return out


def grown(idol, elements, places, found):
    """The elements and the copies of those with plants (plants.py)."""
    plant = PLANTS.get(idol[2])
    return elements + plants.copies(elements, places, found, plants.INDEX[plant]) if plant else elements


def block_models(idol, elements, places, sides, textures, found):
    """The idol at each step of the charge."""
    out = {}
    for step in range(len(charge.STEPS)):
        low, tips = [], []
        for e in grown(idol, charge.at(elements, step), places, found):
            a, b = geometry.split(e, 32)
            low += [a] if a else []
            tips += [b] if b else []
        eye = {"eye": textures["eye"] + charge.suffix(0)} if "eye" in textures and step == 0 else {}
        tex = {**textures, "core": textures["core"] + charge.suffix(step), **eye}
        model = geometry.model(low, places, sides, tex, textures["body"])
        if tips:
            model["loader"] = f"{M}:tall"
            model["quads"] = geometry.quads(tips, places, sides)
            model["textures"].update({e["tex"]: tex[e["tex"]] for e in tips})
        out[f"assets/{M}/models/block/{idol[0]}{charge.suffix(step)}.json"] = model
    return out


def item_model(idol, elements, places, sides, textures, found):
    """The whole idol. A model's boxes end at 32 px: an idol with ears or horns above that stands lower."""
    height = max(e["to"][1] for e in elements)
    lower = max(0, height - 32)
    moved = [dict(e, **{k: [e[k][0], e[k][1] - lower, e[k][2]] for k in ("from", "to")}) for e in elements]
    item = geometry.model(grown(idol, charge.at(moved, charge.FULL), places, found), places, sides, textures,
                          textures["body"])
    # In the slot the idol is scaled to fit and moved down by half of what it has over one block.
    scale = geometry.num(min(0.625, 0.45 * 32 / height))
    down = geometry.num(-(height / 2 - lower - 8) * scale)
    item["display"] = {
        "gui": {"rotation": [30, 225, 0], "translation": [0, down, 0], "scale": [scale, scale, scale]},
        "ground": {"rotation": [0, 0, 0], "translation": [0, 1, 0], "scale": [0.25, 0.25, 0.25]},
        "fixed": {"rotation": [0, 0, 0], "translation": [0, down, 0], "scale": [scale, scale, scale]},
        "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 1, 0], "scale": [0.3, 0.3, 0.3]},
        # in first person the face looks at the player (the owner, 2026-12-06 and 2026-12-09): FACE_TO_PLAYER
        "firstperson_righthand": {"rotation": [0, FACE_TO_PLAYER, 0], "translation": [0, -3, 0], "scale": [0.4] * 3},
        "firstperson_lefthand": {"rotation": [0, FACE_TO_PLAYER, 0], "translation": [0, -3, 0], "scale": [0.4] * 3},
    }
    return item


def art_files(idol):
    """The files of one style: {relative path: JSON value} and {relative path: image}."""
    parts = elements, places, sides, textures = build(idol)
    drawn = images(idol, *parts)
    found = plants.found_in(drawn, textures)
    out = block_models(idol, *parts, found)
    out[f"assets/{M}/models/item/{idol[0]}.json"] = item_model(idol, *parts, found)
    pictures = {f"assets/{M}/textures/{tid.split(':')[1]}.png": image for tid, image in drawn.items()}
    icon = icons.head(elements, places, plants.in_plains(drawn, textures, PLANTS.get(idol[2])), textures)
    pictures[f"assets/{M}/textures/gui/sprites/style/{idol[2]}.png"] = icon
    return out, pictures


def block_state(facing, idol, step):
    v = {"model": f"{M}:block/{idol[0]}{charge.suffix(step)}"}
    if TURN[facing]:
        v["y"] = TURN[facing]
    return v


# A block that turns to the player who places it, with no states but `facing`. Other blocks find the template's support at an
# idol: this one has none on its sides and on top, so nothing is attached there.
TEMPLATE = "minecraft:stonecutter"
PROPERTIES = {
    "hardness": 1.5,
    # as bedrock: an idol is never blown up (it would drop, and whoever did it would pay nothing)
    "explosion_resistance": 3600000.0,
    "requires_tool": True,
    "sounds": "minecraft:stone",
    "map_color": 11,
    "push_reaction": "IMMOVEABLE",
    "occludes": False,
}


def top_files():
    """The upper block: only an outline. It has no item and drops nothing."""
    elements, _, _, textures = build(IDOLS[0])
    model = f"{M}:block/{TOP}"
    return {
        f"data/{M}/horizon/block/{TOP}.json": {
            "template": TEMPLATE,
            "properties": PROPERTIES,
            "item": False,
            "shapes": {"default": geometry.shapes(elements, 16, 32)},
        },
        f"data/{M}/loot_table/blocks/{TOP}.json": {"type": "minecraft:block", "random_sequence": f"{M}:blocks/{TOP}"},
        f"assets/{M}/blockstates/{TOP}.json": {"variants": {"": {"model": model}}},
        f"assets/{M}/models/block/{TOP}.json": {"textures": {"particle": textures["body"]}},
    }


def item_of(idol):
    """The item model of a look; plants in the colours of the plains (plants.py), as vanilla's item tints give them."""
    out = {"type": "minecraft:model", "model": f"{M}:item/{idol[0]}"}
    if idol[2] in PLANTS:
        out["tints"] = plants.ITEM_TINTS
    return out


def keeps_look():
    """What the drop of an idol keeps: its look, and the name of the style. The crafted idol is the plain item."""
    out = []
    for idol in IDOLS:
        if idol is CRAFTED:
            continue
        look = {"condition": {"type": "minecraft:match_block", "blocks": f"{M}:{BLOCKS[0]}",
                              "state": {"style": idol[2]}}}
        out.append({"type": "minecraft:copy_state", "block": f"{M}:{BLOCKS[0]}", "properties": LOOK, **look})
        name = {"translate": f"{M}.look.{idol[2]}"}
        out.append({"type": "minecraft:set_name", "target": "item_name", "name": name, **look})
    return out


def block_files(block):
    """The files of one block. Only the player idol has looks."""
    looks = IDOLS if block == BLOCKS[0] else [ADMINS[block]]
    many = len(looks) > 1
    model = item_of(CRAFTED if many else looks[0])
    if many:
        model = {
            "type": "minecraft:select",
            "property": "minecraft:block_state",
            "block_state_property": "style",
            "cases": [{"when": idol[2], "model": item_of(idol)} for idol in IDOLS if idol is not CRAFTED],
            "fallback": model,
        }
    out = {f"assets/{M}/items/{block}.json": {"model": model}}
    out[f"assets/{M}/blockstates/{block}.json"] = {"variants": {
        f"charge={name},facing={facing}" + (f",style={idol[2]}" if many else ""): block_state(facing, idol, step)
        for facing in TURN for idol in looks for step, name in enumerate(charge.STEPS)
    }}
    states = {"charge": {"type": "enum", "values": charge.STEPS}}
    default = {"charge": charge.STEPS[0]}
    shapes = {"default": geometry.shapes(build(looks[0])[0], 0, 16)}
    if many:
        states["style"] = {"type": "enum", "values": [idol[2] for idol in looks]}
        default["style"] = looks[0][2]
    out[f"data/{M}/horizon/block/{block}.json"] = {
        "template": TEMPLATE,
        "state_properties": states,
        "default_state": default,
        "properties": PROPERTIES,
        "state_light": {"properties": ["charge"],
                        "values": dict(zip(charge.STEPS, charge.LIGHT if many else charge.GOLDEN_LIGHT))},
        # Every look has the same body.
        "shapes": shapes,
    }
    # The loot format of 26.3, as vanilla's.
    entry = {"type": "minecraft:item", "name": f"{M}:{block}"}
    if many:
        entry["modifier"] = keeps_look()
    out[f"data/{M}/loot_table/blocks/{block}.json"] = {
        "type": "minecraft:block",
        "pools": [{"condition": {"type": "minecraft:survives_explosion"}, "entries": [entry], "rolls": 1}],
        "random_sequence": f"{M}:blocks/{block}",
    }
    return out


def common():
    """The files of the whole mod: creative tab, tag, recipe, languages."""
    ids = [f"{M}:{block}" for block in BLOCKS]
    return {
        f"data/{M}/horizon/creative_tab/idols.json": {"title": f"itemGroup.{M}", "icon": ids[0],
                                                     "items": ids[:1] + [f"{M}:{item}" for item in pocket.ITEMS]},
        # the two admin idols have no recipe: recipe viewers (JEI) leave them out; the creative tab keeps them
        "data/c/tags/item/hidden_from_recipe_viewers.json": {"values": [f"{M}:global_idol", f"{M}:departure_idol"]},
        "data/c/tags/block/upper_halves.json": {"values": [f"{M}:{TOP}"]},  # its box is the one of the lower half
        "data/minecraft/tags/block/wither_immune.json": {"values": ids + [f"{M}:{TOP}"]},
        "data/minecraft/tags/block/dragon_immune.json": {"values": ids + [f"{M}:{TOP}"]},
        "data/minecraft/tags/block/mineable/pickaxe.json": {"values": ids + [f"{M}:{TOP}"]},
        f"data/{M}/horizon/menu/idol.json": {"slots": 3},
        f"data/{M}/horizon/menu/list.json": {"slots": 9},
        **recipe.files(WORLD["crafted_count"]),
        **lang.files(LOOKS, WORLD["crafted"]),
        **top_files(),
        f"data/{M}/damage_type/idol.json": {"message_id": f"{M}.idol", "exhaustion": 0.1, "scaling": "always"},
        "data/minecraft/tags/damage_type/is_explosion.json": {"values": [f"{M}:idol"]},
        **village.files(WORLD["villages"]),
        **wild.files(WORLD["wild"]),
    }


def everything():
    out = common()
    pictures = {f"assets/{M}/textures/gui/sprites/{name}.png": image for name, image in icons.marks().items()}
    small, sprites = particles.files()
    out.update(small)
    pictures.update(sprites)
    for block in BLOCKS:
        out.update(block_files(block))
    for idol in [*IDOLS, *ADMINS.values()]:
        o, p = art_files(idol)
        out.update(o)
        pictures.update(p)
    flow.animate(out, pictures, {f"{look}_idol": strips.STRIPS.get(name, {}).get("moves") for look, name in STRIP.items()})
    totems, drawn = pocket.files(out, pictures)
    out.update(totems)
    pictures.update(drawn)
    return out, pictures


def main(argv):
    if argv[:1] == ["--check"]:
        return 0 if output.check(everything(), argv[1] if len(argv) > 1 else ".") else 1
    if not argv:
        print(__doc__)
        return 2
    output.write(everything(), argv[0])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
