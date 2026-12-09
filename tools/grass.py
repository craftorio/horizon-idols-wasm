"""Plants on an idol: vines on the iron golem (`vines`), and grass on the pig (`grass`), as on vanilla's grass block: all over
the head, hanging down at its sides, and in places on the steps. Each gives the pixels it covers, with a grey level;
plants.py puts them into an overlay that the game tints with the biome's colour: the grass colour for the grass, the
foliage colour for the vines, as vanilla's grass block and vines.
"""
import moss
import random

# The greys of vanilla's grass block top, in six groups of the same size, a little darker so that the top of an idol
# has its average (147).
GREY = [121, 130, 137, 145, 156, 172]
# The four greys of vanilla's vine.
VINE = [84, 107, 131, 170]
# Where it grows: element: (how much of the top, the longest blade at the sides).
PARTS = {"face": (1.0, 1), "foot_lip": (0.62, 2), "base": (0.55, 2)}


def cover(elements, places, tex):
    """The grass on the texture: {(x, y): grey}."""
    out = {}
    for e in elements:
        if e["tex"] != tex or e["name"] not in PARTS:
            continue
        share, long = PARTS[e["name"]]
        for (name, face), (left, top, w, h) in places.items():
            if name != e["name"] or face == "down" or (name, face) == ("face", "north"):
                continue
            for x in range(w):
                # the blades hang where grass grows on the edge above them
                px, py, pz = moss.point(e, face, x, 0)
                edge = moss.noise((px, py, pz), 2.8) < 0.25 + share / 2
                r = random.Random(f"{name} {face} {x}")
                rows = h if face == "up" else r.choice((1, 1, 2, 2, 3)) if edge else 0
                for y in range(min(rows, h if face == "up" else long)):
                    if face == "up" and moss.noise(moss.point(e, face, x, y), 2.8) > 0.25 + share / 2:
                        continue
                    tone = r.choice((1, 2, 3, 3, 4, 5)) if face == "up" or y == 0 else r.choice((0, 1, 2))
                    out[(left + x, top + y)] = GREY[tone]
    return out


def vines(elements, places, tex):
    """Thin vines that hang down the sides, not over the face: {(x, y): grey}."""
    out = {}
    for e in elements:
        if e["tex"] != tex or not e["name"].startswith(("face", "pillar", "foot_lip", "base")):
            continue
        for (name, face), (left, top, w, h) in places.items():
            if name != e["name"] or face in ("up", "down") or (name == "face" and face == "north"):
                continue
            for x in range(w):
                r = random.Random(f"vine {name} {face} {x}")
                if r.random() > 0.24:
                    continue
                for y in range(min(h, r.randrange(2, 8))):
                    out[(left + x, top + y)] = VINE[r.choice((1, 2, 3, 4)) - 1]
                    if 0 < x < w - 1 and r.random() < 0.3:
                        out[(left + x + r.choice((-1, 1)), top + y)] = VINE[1]
    return out
