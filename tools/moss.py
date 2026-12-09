"""Moss on an idol: the pixels of the body and head textures that it covers, each with a grey level. plants.py puts them
into an overlay that the game tints with the biome's grass colour, as vanilla's grass. The moss grows on the base, on the
tops of its steps and a little on the cap, in patches that run over the edges; never on the face, the muzzle or the
light strip.
"""
import math
import random

# The greys of the moss, the dark edge of a patch to its light middle. Tinted with the grass colour of the plains
# (#91BD59) they have the lightness of the greens of vanilla's mossy blocks, the moss's colours before it took the
# biome's; the green of the plains is a little more saturated.
GREY = [129, 148, 165, 184, 198]
# Where it grows: element: (on its top, on its sides: less with each pixel down).
PARTS = {"base": (0.50, 0.40), "foot_lip": (0.48, 0.34), "brow": (0.26, 0.14),
         "cap": (0.30, 0.10), "plate": (0.26, 0.0), "face": (0.46, 0.0)}
# The textures that plants grow on.
TEXTURES = ("body", "head")

_random = random.Random(11)
LATTICE = {(x, y, z): _random.random() for x in range(-2, 20) for y in range(-2, 40) for z in range(-2, 20)}


def noise(point, size):
    """Soft noise in space, 0 to 1, with patches of the given size in pixels."""
    cell, part = [], []
    for v in (p / size for p in point):
        cell.append(math.floor(v))
        t = v - cell[-1]
        part.append(t * t * (3 - 2 * t))
    total = 0.0
    for corner in range(8):
        bits = (corner >> 2 & 1, corner >> 1 & 1, corner & 1)
        share = math.prod(p if b else 1 - p for p, b in zip(part, bits))
        total += share * LATTICE[tuple(c + b for c, b in zip(cell, bits))]
    return total


def point(e, face, x, y):
    """The middle of a texel of the face, in the model."""
    (x0, y0, z0), (x1, y1, z1) = e["from"], e["to"]
    x, y = x + 0.5, y + 0.5
    return {"north": (x1 - x, y1 - y, z0), "south": (x0 + x, y1 - y, z1), "east": (x1, y1 - y, z1 - x),
            "west": (x0, y1 - y, z0 + x), "up": (x0 + x, y1, z0 + y)}[face]


def grow(elements, places, tex):
    """The moss on the texture: {(x, y): grey}."""
    out = {}
    for e in elements:
        if e["tex"] != tex or e["name"] not in PARTS:
            continue
        top, sides = PARTS[e["name"]]
        for (name, face), (left, upper, w, h) in places.items():
            if name != e["name"] or face == "down":
                continue
            for y in range(h):
                amount = top if face == "up" else sides - 0.05 * y
                for x in range(w):
                    p = point(e, face, x, y)
                    over = 0.75 * noise(p, 2.6) + 0.25 * noise(p, 1.2) - (1 - amount)
                    if amount > 0 and over > 0:
                        out[(left + x, upper + y)] = GREY[min(4, int(over * 22 + noise(p, 0.9) * 1.6))]
    return out
