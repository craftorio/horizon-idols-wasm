"""The totems (the OpenSpec change idols-totems): a doll of two sticks with a head on top, held in the hand.

The straw totem shows the head of the idol it is bound to: the head's own boxes and textures from that idol's item model,
moved down onto the cross, so a new look brings its totem with no new art. Unbound, it has a plain block of wood, a head not yet carved. The wither
totem has a black skull: the bone skeleton idol's skull, in dark tones (the owner, 2026-12-09). "pocket" in the names:
the art files call the idols themselves "totems".
"""
import json
import math
import random
import re

import wither_art  # noqa: E402

from PIL import Image

M = "craftorio_idols"
ITEMS = ("straw_totem", "wither_totem")
# The cross, as big as vanilla's torch (10 px tall in the 16 px box): an upright stick 2 px thick and an arm across it.
# The head's neck sits on the top of the stick. The owner (0.3.1): the head is at least 30% smaller than the idol's
# (SHRINK), no wider than HEAD, as a torch's flame; the arm is no longer than the head is wide.
TOP = 10
ARM_Y = (6, 7.5)
HEAD = 5.0
SHRINK = 0.7
# the unbound totem's block: as wide as a head made smaller (HEAD)
BLOCK = 5.0


def sticks(arm):
    """The stick and an arm `arm` px long, across the middle."""
    return [{"name": "stick", "from": [7, 0, 7], "to": [9, TOP, 9]},
            {"name": "arm", "from": [8 - arm / 2, ARM_Y[0], 7.25], "to": [8 + arm / 2, ARM_Y[1], 8.75]}]
# Where a look's own body is on its body texture: the sides of the idol's four pillars, side by side 16 x 10 px, with
# the body's spots, stripes and moss (0.3.3; a small patch of the band lost them: the cow's cross was plain). The base
# would be wrong: a creeper idol stands on grey stone, its body is green (the owner, 2026-12-09).
PILLARS = "pillar_"
# Looks whose cross stays wood: the straw idol's body is straw, its totem's cross is the stick (the owner, 0.3.2).
WOOD_CROSS = {"straw"}
# vanilla's torch: (rotation x, y, z) in each view, with the doll turned by TURN first (see display())
TURN = [0, 0, 0]
# in the hands the whole doll is as tall as this (a torch is 10 px)
GRIP_HEIGHT = 11.0
# first person: turned as the idol item is, so the face looks at the player (idols.FACE_TO_PLAYER; the engine mirrors
# the left hand). Third person: the doll lies along the hand's forward, and its face turns inward, to the body's middle
# (the owner, 2026-12-09); 90 turns it to the player's left in the right hand.
FIRST = [0, 145, 0]
THIRD = [0, 90, 0]
# in a slot the doll is at most this tall, in the middle, with a margin at the top
GUI_HEIGHT = 13.0
# The stick's tones, darkest first: our own, near vanilla's stick.
STICK = [(0x4A, 0x35, 0x12), (0x68, 0x4E, 0x1E), (0x89, 0x67, 0x27), (0x9C, 0x7A, 0x36)]
WITHER_FROM = "skeleton_bone"
TEX = f"{M}:item/pocket"
MODELS = f"assets/{M}/models/item"
PICTURES = f"assets/{M}/textures/item/pocket"
ITEM_MODEL = re.compile(rf"^{MODELS}/(.+)_idol\.json$")


def box(e, texture, uvs):
    """An element with each face from `uvs` (face: [u1, v1, u2, v2]) on `texture`."""
    return {"name": e["name"], "from": e["from"], "to": e["to"],
            "faces": {face: {"uv": uv, "texture": texture} for face, uv in uvs.items()}}


def cross(arm):
    """The two sticks of wood (the unbound totem). The cross texture has a light and a dark column for the sides and a
    cut end for the ends."""
    side = {"north": [0, 0, 2, 10], "south": [2, 0, 4, 10], "east": [4, 0, 6, 10], "west": [6, 0, 8, 10]}
    ends = {"up": [8, 0, 10, 2], "down": [8, 2, 10, 4]}
    parts = sticks(arm)
    stick = box(parts[0], "#cross", {**side, **ends})
    # the arm lies across: its long faces use the strips turned (rotation 90)
    arm = box(parts[1], "#cross", {"north": [0, 0, 1.5, arm], "south": [2, 0, 3.5, arm], "up": [4, 0, 5.5, arm],
                                   "down": [6, 0, 7.5, arm], "east": [8, 0, 9.5, 1.5], "west": [8, 2, 9.5, 3.5]})
    for face in ("north", "south", "up", "down"):
        arm["faces"][face]["rotation"] = 90
    return [stick, arm]


def material_cross(uv, arm, texture="#body"):
    """The two sticks in a look's own body: the region `uv` of its body texture, read as 16 x 10 px (the idol's
    pillars side by side): the stick's four sides are four strips of 2 x 10 px, as the pillars show them, and the
    arm's long faces four strips of 1.5 px, turned."""
    u, v = uv[0], uv[1]
    k, kv = (uv[2] - uv[0]) / 16, (uv[3] - uv[1]) / 10

    def part(x, y, w, h):
        return [round(u + x * k, 4), round(v + y * kv, 4), round(u + (x + w) * k, 4), round(v + (y + h) * kv, 4)]
    parts = sticks(arm)
    stick = box(parts[0], texture, {"north": part(0, 0, 2, 10), "south": part(2, 0, 2, 10), "east": part(4, 0, 2, 10),
                                    "west": part(6, 0, 2, 10), "up": part(8, 8, 2, 2), "down": part(10, 8, 2, 2)})
    arm = box(parts[1], texture, {"north": part(8, 0, 1.5, arm), "south": part(10, 0, 1.5, arm),
                                  "up": part(12, 0, 1.5, arm), "down": part(14, 0, 1.5, arm),
                                  "east": part(12, 8, 1.5, 1.5), "west": part(14, 8, 1.5, 1.5)})
    for face in ("north", "south", "up", "down"):
        arm["faces"][face]["rotation"] = 90
    return [stick, arm]


def material(model):
    """The region (`uv` in 16ths) of a look's body on its body texture: all sides of its pillars."""
    faces = [f["uv"] for e in model["elements"] if e.get("name", "").startswith(PILLARS)
             for name, f in e["faces"].items() if name not in ("up", "down") and f.get("texture") == "#body"]
    return [min(min(f[0], f[2]) for f in faces), min(min(f[1], f[3]) for f in faces),
            max(max(f[0], f[2]) for f in faces), max(max(f[1], f[3]) for f in faces)]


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


def block():
    """The unbound totem: a plain block of wood on the stick, as big as a head; the head is not carved yet."""
    low, high = 8 - BLOCK / 2, 8 + BLOCK / 2
    side = [0, 0, BLOCK, BLOCK]
    end = [8, 0, 8 + BLOCK, BLOCK]
    return [box({"name": "block", "from": [low, TOP, low], "to": [high, TOP + BLOCK, high]}, "#block",
                {"north": side, "south": side, "east": side, "west": side, "up": end, "down": end})]


def block_picture():
    """The block: on the left its sides with a grain along the height, on the right its ends with rings; our own
    pixels in the stick's tones."""
    rnd = random.Random(11)
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for x in range(5):
        for y in range(5):
            tone = min(3, max(0, 1 + (x % 2) + rnd.choice((-1, 0, 0, 0, 1))))
            image.putpixel((x, y), STICK[tone] + (255,))
            ring = max(abs(x - 2), abs(y - 2))
            image.putpixel((8 + x, y), STICK[(2, 3, 1)[ring]] + (255,))
    return image


# The house of the wither totem's list (design D10): grey as the forget cross, yellow as a set star.
HOUSE = ["...##...", "..####..", ".######.", "########", ".#....#.", ".#.##.#.", ".#.##.#.", ".######."]
HOUSES = {"home": ((0xBF, 0xBF, 0xBF), (0x3F, 0x3F, 0x3F)), "home_set": ((0xFF, 0xD6, 0x5A), (0x6B, 0x4E, 0x08))}


def house(light, dark):
    """8 x 8: a roof and a solid wall in the light tone, the door in the dark one, as bold as the star and the cross."""
    image = Image.new("RGBA", (8, 8), (0, 0, 0, 0))
    for y, line in enumerate(HOUSE):
        for x, cell in enumerate(line):
            door = y >= 5 and 3 <= x <= 4
            if cell == "#" or (y >= 4 and 1 < x < 6):
                image.putpixel((x, y), (dark if door else light) + (255,))
    return image


def head(model):
    """The boxes of an idol model from its neck up, with no plants (they need the biome's tint), made small about the
    neck (no wider than HEAD) and set on the top of the stick; and the texture keys that they use."""
    elements = model["elements"]
    start = next(i for i, e in enumerate(elements) if e.get("name") == "neck")
    keep = [e for e in elements[start:] if not any("tintindex" in face for face in e["faces"].values())]
    wide = max(max(e["to"][a] for e in keep) - min(e["from"][a] for e in keep) for a in (0, 2))
    size = min(SHRINK, HEAD / wide)
    neck = [8, elements[start]["from"][1], 8]

    def at(point):
        return [round(8 + (point[0] - 8) * size, 4), round(TOP + (point[1] - neck[1]) * size, 4),
                round(8 + (point[2] - 8) * size, 4)]
    moved = []
    for e in keep:
        e = dict(e, **{"from": at(e["from"]), "to": at(e["to"])})
        if "rotation" in e:
            e["rotation"] = dict(e["rotation"], origin=at(e["rotation"]["origin"]))
        moved.append(e)
    used = {face["texture"].lstrip("#") for e in moved for face in e["faces"].values()}
    return moved, used


def gripped(rotation, translation, scale, height, grip=GRIP_HEIGHT):
    """A hand's transform of the torch for a doll `height` px tall: made smaller to GRIP_HEIGHT, as tall as a torch, and
    moved so that the foot of the stick stays where the torch's foot is. Vanilla turns X, then Y, then Z, about the
    model's middle, after the translation."""
    size = min(1.0, grip / height)
    a, b, c = (math.radians(v) for v in rotation)
    rx = [[1, 0, 0], [0, math.cos(a), -math.sin(a)], [0, math.sin(a), math.cos(a)]]
    ry = [[math.cos(b), 0, math.sin(b)], [0, 1, 0], [-math.sin(b), 0, math.cos(b)]]
    rz = [[math.cos(c), -math.sin(c), 0], [math.sin(c), math.cos(c), 0], [0, 0, 1]]

    def times(m, n):
        return [[sum(m[i][k] * n[k][j] for k in range(3)) for j in range(3)] for i in range(3)]
    turn = times(times(rx, ry), rz)
    foot = [0, -8 * scale * (1 - size), 0]
    moved = [translation[i] + sum(turn[i][j] * foot[j] for j in range(3)) for i in range(3)]
    return {"rotation": rotation, "translation": [round(v, 4) for v in moved],
            "scale": [round(scale * size, 4)] * 3}


def display(height):
    """Vanilla's torch (`item/generated`): its place and size in both hands, on the ground and in a frame. In first
    person the doll is turned as the idol item, with its face to the player, and made as tall as the torch
    (`gripped`); in a slot it is at most GUI_HEIGHT tall, in the middle."""
    first = gripped(FIRST, [1.13, 3.2, 1.13], 0.68, height)
    # third person: the whole doll at the torch's size, so that it reads above the fist
    third = gripped(THIRD, [0, 3, 1], 0.55, height, height)
    size = min(1.0, GUI_HEIGHT / height)
    return {
        "gui": {"rotation": [15, 200, 0], "translation": [0, round(-(height / 2 - 8) * size, 4), 0],
                "scale": [round(size, 4)] * 3},
        "ground": {"rotation": TURN, "translation": [0, 2, 0], "scale": [0.5, 0.5, 0.5]},
        # a frame shows the face, as it shows an idol's (the torch's 180 is for a flat picture)
        "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [1, 1, 1]},
        "head": {"rotation": [0, 180, 0], "translation": [0, 13, 7], "scale": [1, 1, 1]},
        "thirdperson_righthand": third,
        "thirdperson_lefthand": third,
        "firstperson_righthand": first,
        "firstperson_lefthand": first,
    }


def head_wide(elements):
    """How wide a head is across (x), the arm's most."""
    return max(e["to"][0] for e in elements) - min(e["from"][0] for e in elements)


def model(elements, textures, uv=None, cross_texture="body"):
    """A totem: the cross (wood, or of the look's material at `uv`) and `elements` on it; the arm is as long as the
    head is wide."""
    textures = {"cross": f"{TEX}/cross", "particle": f"{TEX}/cross", **textures}
    if uv is None:
        parts = cross(round(head_wide(elements), 4))
    else:
        parts = material_cross(uv, round(head_wide(elements), 4), f"#{cross_texture}")
        textures["particle"] = textures[cross_texture]
    height = max(e["to"][1] for e in parts + elements)
    return {"textures": textures, "elements": parts + elements, "display": display(height)}


def looks(out):
    """{look: its idol's item model} for every look and the two admin ones."""
    return {m.group(1): value for rel, value in out.items() if (m := ITEM_MODEL.match(rel))}


# The shiver during a channel (the owner, 0.3.1): the server sets the item model's first float to 1, 2 or 3 as the
# channel goes on; each step turns the doll through POSES small poses of SHIVER degrees, picked by vanilla's random
# needle (`minecraft:time`, source random, with wobble: it moves once a tick), about a point low on the stick.
SHIVER = (1.5, 3.0, 5.0)
POSES = 8
PIVOT = (0.5, 0.2, 0.5)


def turned(axis, degrees):
    """A row-major 4 x 4 transform that turns `degrees` about `axis` ("x" or "z") through PIVOT (in blocks)."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    r = [[1, 0, 0], [0, c, -s], [0, s, c]] if axis == "x" else [[c, -s, 0], [s, c, 0], [0, 0, 1]]
    move = [PIVOT[i] - sum(r[i][j] * PIVOT[j] for j in range(3)) for i in range(3)]
    rows = [r[i] + [move[i]] for i in range(3)] + [[0, 0, 0, 1]]
    return [round(v, 6) for row in rows for v in row]


def shivering(leaf):
    """`leaf` still, or shivering at the server's step."""
    def step(degrees):
        poses = []
        for n in range(POSES):
            sign = 1 if (n // 2) % 2 == 0 else -1
            poses.append({"threshold": n / POSES,
                          "model": dict(leaf, transformation=turned("z" if n % 2 == 0 else "x", sign * degrees))})
        return {"type": "minecraft:range_dispatch", "property": "minecraft:time", "source": "random",
                "wobble": True, "entries": poses, "fallback": leaf}
    return {"type": "minecraft:range_dispatch", "property": "minecraft:custom_model_data", "index": 0,
            "entries": [{"threshold": n + 0.5, "model": step(degrees)} for n, degrees in enumerate(SHIVER)],
            "fallback": leaf}


def compact(value):
    return (json.dumps(value, separators=(",", ":"), ensure_ascii=False) + "\n").encode()


def leaf(name):
    return {"type": "minecraft:model", "model": f"{M}:item/pocket/{name}"}


def selector(names):
    """The straw totem's item: the case of its bound look (`minecraft:custom_model_data`, set by the server), else the
    unbound one; each shivers during a channel."""
    return {"model": {"type": "minecraft:select", "property": "minecraft:custom_model_data", "index": 0,
                      "cases": [{"when": name, "model": shivering(leaf(name))} for name in names],
                      "fallback": shivering(leaf("unbound"))}}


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
    out, pictures = declarations(), {f"{PICTURES}/cross.png": cross_picture(), f"{PICTURES}/block.png": block_picture()}
    for name, (light, dark) in HOUSES.items():
        pictures[f"assets/{M}/textures/gui/sprites/{name}.png"] = house(light, dark)
    found = looks(made)
    for name, idol in sorted(found.items()):
        elements, used = head(idol)
        keys = {key: idol["textures"][key] for key in sorted(used | {"body"})}
        out[f"{MODELS}/pocket/{name}.json"] = model(elements, keys, None if name in WOOD_CROSS else material(idol))
    out[f"{MODELS}/pocket/unbound.json"] = model(block(), {"block": f"{TEX}/block"})
    skull, _ = head(found[WITHER_FROM])
    dark = {key: f"{TEX}/wither_{key}" for key in ("body", "head", "eye")} | {"soul": wither_art.SOUL}
    out[f"{MODELS}/pocket/wither.json"] = model(skull, dark, wither_art.SOUL_UV, "soul")
    source = found[WITHER_FROM]["textures"]
    for key in ("body", "head", "eye"):
        rel = "assets/{}/textures/{}.png".format(*source[key].split(":"))
        picture = made_pictures[rel]
        # the wither's eyes are dark holes; the skeleton's glow
        top = wither_art.tops(skull, key, picture.size[0])
        pictures[f"{PICTURES}/wither_{key}.png"] = (wither_art.holes(picture.size) if key == "eye"
                                                    else wither_art.darker(picture, top))
    # compact: each look's model repeats in every pose
    out[f"assets/{M}/items/straw_totem.json"] = compact(selector(sorted(found)))
    out[f"assets/{M}/items/wither_totem.json"] = compact({"model": shivering(leaf("wither"))})
    return out, pictures
