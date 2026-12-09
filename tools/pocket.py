"""The totems (the OpenSpec change idols-totems): a doll of two sticks with a head on top, held in the hand.

The straw totem shows the head of the idol it is bound to: the head's own boxes and textures from that idol's item model,
moved down onto the cross, so a new look brings its totem with no new art. Unbound, it has a tuft of wheat. The wither
totem has a black skull: the bone skeleton idol's skull, in dark tones (the owner, 2026-12-09). "pocket" in the names:
the art files call the idols themselves "totems".
"""
import random
import re

from PIL import Image

M = "craftorio_idols"
ITEMS = ("straw_totem", "wither_totem")
# The cross: an upright stick and an arm, 2 px thick. The head's neck sits on the top of the stick.
TOP = 13
CROSS = [
    {"name": "stick", "from": [7, 0, 7], "to": [9, TOP, 9]},
    {"name": "arm", "from": [2, 8, 7], "to": [14, 10, 9]},
]
# The stick's tones, darkest first: our own, near vanilla's stick.
STICK = [(0x4A, 0x35, 0x12), (0x68, 0x4E, 0x1E), (0x89, 0x67, 0x27), (0x9C, 0x7A, 0x36)]
# The wheat's tones, darkest first.
WHEAT = [(0x8A, 0x6F, 0x2A), (0xB4, 0x97, 0x4A), (0xD5, 0xB8, 0x6B), (0xE6, 0xCF, 0x8A)]
# The wither skull's tones, darkest first: a soft charcoal with the grain of the bone skull, never pure black.
DARK = [(0x14, 0x14, 0x16), (0x1F, 0x1F, 0x22), (0x2C, 0x2C, 0x30), (0x3A, 0x3A, 0x3F), (0x48, 0x48, 0x4E)]
WITHER_FROM = "skeleton_bone"
TEX = f"{M}:item/pocket"
MODELS = f"assets/{M}/models/item"
PICTURES = f"assets/{M}/textures/item/pocket"
ITEM_MODEL = re.compile(rf"^{MODELS}/(.+)_idol\.json$")


def box(e, texture, uvs):
    """An element with each face from `uvs` (face: [u1, v1, u2, v2]) on `texture`."""
    return {"name": e["name"], "from": e["from"], "to": e["to"],
            "faces": {face: {"uv": uv, "texture": texture} for face, uv in uvs.items()}}


def cross():
    """The two sticks. The cross texture has a light and a dark column for the sides and a cut end for the ends."""
    side = {"north": [0, 0, 2, 16], "south": [2, 0, 4, 16], "east": [4, 0, 6, 16], "west": [6, 0, 8, 16]}
    ends = {"up": [8, 0, 10, 2], "down": [8, 2, 10, 4]}
    stick = box(CROSS[0], "#cross", {**side, **ends})
    # the arm lies across: its long faces use the strips turned (rotation 90)
    arm = box(CROSS[1], "#cross", {"north": [0, 0, 2, 12], "south": [2, 0, 4, 12], "up": [4, 0, 6, 12],
                                   "down": [6, 0, 8, 12], "east": [8, 0, 10, 2], "west": [8, 2, 10, 4]})
    for face in ("north", "south", "up", "down"):
        arm["faces"][face]["rotation"] = 90
    return [stick, arm]


def cross_picture():
    """The stick: a grain along its length, our own pixels; the ends are a cut with rings."""
    rnd = random.Random(7)
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for x in range(8):
        base = 1 + (x % 2)  # each strip has a lighter and a darker column
        for y in range(16):
            tone = min(3, max(0, base + rnd.choice((-1, 0, 0, 0, 1))))
            image.putpixel((x, y), STICK[tone] + (255,))
    for x in range(8, 10):
        for y in range(4):
            ring = (x + y) % 2
            image.putpixel((x, y), STICK[2 + ring] + (255,))
    return image


def tuft():
    """The unbound totem: two crossed planes of wheat stalks over the stick, and a band that ties them on."""
    planes = []
    for n, angle in enumerate((45, -45)):
        planes.append({"name": f"tuft_{n}", "from": [4, TOP - 1, 8], "to": [12, TOP + 7, 8],
                       "rotation": {"angle": angle, "axis": "y", "origin": [8, TOP, 8]},
                       "faces": {"north": {"uv": [0, 0, 8, 8], "texture": "#tuft"},
                                 "south": {"uv": [8, 0, 0, 8], "texture": "#tuft"}}})
    band = box({"name": "band", "from": [6.5, TOP - 2, 6.5], "to": [9.5, TOP, 9.5]}, "#tuft",
               {face: [8, 8, 11, 10] for face in ("north", "south", "east", "west", "up", "down")})
    return planes + [band]


def tuft_picture():
    """8 stalks that fan out from the band, each with an ear at its top; the band's own tones below them."""
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for n, top in enumerate((3, 1, 0, 2, 0, 1, 3, 2)):
        for y in range(top, 8):
            tone = 3 if y < top + 3 else (2 if (y + n) % 3 else 1)
            image.putpixel((n, y), WHEAT[tone] + (255,))
    for x in range(8, 11):
        for y in range(8, 10):
            image.putpixel((x, y), WHEAT[(x + y) % 2] + (255,))
    return image


# The house of the wither totem's list (design D10): grey as the forget cross, yellow as a set star.
HOUSE = ["...##...", "..####..", ".######.", "########", ".#....#.", ".#.##.#.", ".#.##.#.", ".######."]
HOUSES = {"home": ((0xBF, 0xBF, 0xBF), (0x70, 0x70, 0x70)), "home_set": ((0xFF, 0xD6, 0x5A), (0x9C, 0x74, 0x10))}


def house(light, dark):
    """8 x 8: a roof, a wall and a door; the inside of the wall and the door in the dark tone."""
    image = Image.new("RGBA", (8, 8), (0, 0, 0, 0))
    for y, line in enumerate(HOUSE):
        for x, cell in enumerate(line):
            if cell == "#":
                image.putpixel((x, y), (dark if y >= 5 and 3 <= x <= 4 else light) + (255,))
            elif y >= 4 and 1 < x < 6:
                image.putpixel((x, y), dark + (255,))
    return image


def head(model):
    """The boxes of an idol model from its neck up, with no plants (they need the biome's tint), and the texture keys
    that they use."""
    elements = model["elements"]
    start = next(i for i, e in enumerate(elements) if e.get("name") == "neck")
    keep = [e for e in elements[start:] if not any("tintindex" in face for face in e["faces"].values())]
    down = elements[start]["from"][1] - TOP
    moved = [dict(e, **{k: [e[k][0], e[k][1] - down, e[k][2]] for k in ("from", "to")}) for e in keep]
    used = {face["texture"].lstrip("#") for e in moved for face in e["faces"].values()}
    return moved, used


def display(height):
    """Upright in the fist like a torch, a little turned in the slot, small on the ground. The face looks north."""
    scale = round(min(0.7, 0.6 * 32 / height), 4)
    down = round(-(height / 2 - 8) * scale, 4)
    hand = [0.55, 0.55, 0.55]
    return {
        "gui": {"rotation": [20, 200, 0], "translation": [0, down, 0], "scale": [scale, scale, scale]},
        "ground": {"rotation": [0, 0, 0], "translation": [0, 2, 0], "scale": [0.35, 0.35, 0.35]},
        "fixed": {"rotation": [0, 180, 0], "translation": [0, down, 0], "scale": [scale, scale, scale]},
        "head": {"rotation": [0, 180, 0], "translation": [0, 10, 0], "scale": [0.8, 0.8, 0.8]},
        "thirdperson_righthand": {"rotation": [0, 180, 0], "translation": [0, 2, 1], "scale": hand},
        "thirdperson_lefthand": {"rotation": [0, 180, 0], "translation": [0, 2, 1], "scale": hand},
        "firstperson_righthand": {"rotation": [0, 160, 0], "translation": [0, 1, 0], "scale": [0.5, 0.5, 0.5]},
        "firstperson_lefthand": {"rotation": [0, 200, 0], "translation": [0, 1, 0], "scale": [0.5, 0.5, 0.5]},
    }


def model(elements, textures):
    height = max(e["to"][1] for e in elements)
    textures = {"cross": f"{TEX}/cross", "particle": f"{TEX}/cross", **textures}
    return {"textures": textures, "elements": cross() + elements, "display": display(height)}


def darker(picture):
    """A picture of the bone skull in the wither's charcoal: the same grain, by lightness."""
    out = Image.new("RGBA", picture.size, (0, 0, 0, 0))
    for x in range(picture.size[0]):
        for y in range(picture.size[1]):
            r, g, b, a = picture.getpixel((x, y))
            if a:
                light = (r * 299 + g * 587 + b * 114) / 255000
                out.putpixel((x, y), DARK[min(4, int(light * 5))] + (a,))
    return out


def looks(out):
    """{look: its idol's item model} for every look and the two admin ones."""
    return {m.group(1): value for rel, value in out.items() if (m := ITEM_MODEL.match(rel))}


def selector(names):
    """The straw totem's item: the case of its bound look (`minecraft:custom_model_data`, set by the server), else the
    unbound one."""
    def ref(name):
        return {"type": "minecraft:model", "model": f"{M}:item/pocket/{name}"}
    return {"model": {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 0,
                      "cases": [{"when": name, "model": ref(name)} for name in names], "fallback": ref("unbound")}}


def declarations():
    """The items, their recipes and the advancements that unlock them."""
    straw = {"template": "minecraft:stick", "max_stack_size": 1, "components": {"!minecraft:cooking_fuel": {}}}
    wither = {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "epic",
              "components": {"!minecraft:cooking_fuel": {},
                             "minecraft:damage_resistant": {"types": "#minecraft:is_explosion"}}}
    recipes = {
        "straw_totem": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" W ", "SPS", " S "],
                        "key": {"W": "minecraft:wheat", "S": "minecraft:stick", "P": "minecraft:ender_pearl"},
                        "result": {"id": f"{M}:straw_totem", "count": 1}},
        "wither_totem": {"type": "minecraft:crafting_shapeless", "category": "misc",
                         "ingredients": [f"{M}:straw_totem", "minecraft:nether_star"],
                         "result": {"id": f"{M}:wither_totem", "count": 1}},
    }
    needs = {"straw_totem": "minecraft:ender_pearl", "wither_totem": "minecraft:nether_star"}
    out = {f"data/{M}/horizon/item/straw_totem.json": straw, f"data/{M}/horizon/item/wither_totem.json": wither}
    for name, recipe in recipes.items():
        out[f"data/{M}/recipe/{name}.json"] = recipe
        out[f"data/{M}/advancement/recipes/misc/{name}.json"] = {
            "parent": "minecraft:recipes/root",
            "criteria": {"has_item": {"conditions": {"items": [{"items": needs[name]}]},
                                      "trigger": "minecraft:inventory_changed"},
                         "has_the_recipe": {"conditions": {"recipes": f"{M}:{name}"},
                                            "trigger": "minecraft:recipe_unlocked"}},
            "requirements": [["has_the_recipe", "has_item"]],
            "rewards": {"recipes": [f"{M}:{name}"]},
        }
    return out


def files(made, made_pictures):
    """{path: JSON} and {path: image} of the totems, from the idols' own files that idols.py made."""
    out, pictures = declarations(), {f"{PICTURES}/cross.png": cross_picture(), f"{PICTURES}/tuft.png": tuft_picture()}
    for name, (light, dark) in HOUSES.items():
        pictures[f"assets/{M}/textures/gui/sprites/{name}.png"] = house(light, dark)
    found = looks(made)
    for name, idol in sorted(found.items()):
        elements, used = head(idol)
        out[f"{MODELS}/pocket/{name}.json"] = model(elements, {key: idol["textures"][key] for key in sorted(used)})
    out[f"{MODELS}/pocket/unbound.json"] = model(tuft(), {"tuft": f"{TEX}/tuft"})
    skull, _ = head(found[WITHER_FROM])
    out[f"{MODELS}/pocket/wither.json"] = model(skull, {key: f"{TEX}/wither_{key}" for key in ("body", "head", "eye")})
    source = found[WITHER_FROM]["textures"]
    for key in ("body", "head", "eye"):
        rel = "assets/{}/textures/{}.png".format(*source[key].split(":"))
        picture = made_pictures[rel]
        # the wither's eyes are dark holes; the skeleton's glow
        eyes = Image.new("RGBA", picture.size, DARK[0] + (255,))
        pictures[f"{PICTURES}/wither_{key}.png"] = eyes if key == "eye" else darker(picture)
    out[f"assets/{M}/items/straw_totem.json"] = selector(sorted(found))
    out[f"assets/{M}/items/wither_totem.json"] = {"model": {"type": "minecraft:model", "model": f"{M}:item/pocket/wither"}}
    return out, pictures
