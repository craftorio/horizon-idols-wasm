"""The surfaces of vanilla's blocks, drawn as levels of light (our own pixels): how stone, sandstone and the others are
grained, laid or boarded. Each takes a face of w by h and the middle level, and draws in short runs of one tone.
"""

import random

import moss


def runs(r, w, h, base, weights, lengths):
    """Rows of short runs; weights: how often a run is 0, 1 darker, 1 lighter or 2 darker than the middle level."""
    grid = []
    for _ in range(h):
        row = []
        while len(row) < w:
            row += [base + r.choices((0, -1, 1, -2), weights)[0]] * r.choice(lengths)
        grid.append(row[:w])
    return grid


def stone(r, e, f, w, h, base):
    """Stone: flat streaks."""
    return runs(r, w, h, base, (46, 28, 20, 6), (1, 2, 2, 3, 4))


def smooth(r, e, f, w, h, base):
    """Smooth stone: the little grain that it has."""
    return runs(r, w, h, base, (58, 22, 20, 0), (1, 2, 3, 4))


def terracotta(r, e, f, w, h, base):
    """Terracotta: fine grains of burnt clay."""
    return runs(r, w, h, base, (34, 28, 24, 14), (1, 1, 2, 3))


def copper(r, e, f, w, h, base):
    """A copper block: slanting bands of light, which run on from part to part."""
    (x0, _, z0), (x1, top, z1) = e["from"], e["to"]
    grid = []
    for y in range(h):
        grid.append([])
        for x in range(w):
            u = {"north": x1 - x, "south": x0 + x + 1, "east": z1 - x, "west": z0 + x + 1}.get(f, x0 + x + 1)
            v = z0 + y if f in ("up", "down") else top - y
            grid[y].append(base + random.Random(f"{f} {int(u - v + 60) // 2}").choice((-1, 0, 0, 0, 1, 1)))
    return grid


def oxidized(r, e, f, w, h, base):
    """Old copper, as on a statue in a city: green, with streaks from above, and bare copper where the edges are worn."""
    grid = runs(r, w, h, base, (56, 22, 22, 0), (1, 2, 2, 3))
    if f in ("up", "down"):
        return grid
    for x in range(w):
        streak = r.randrange(h + 1) if r.random() < 0.35 else 0
        for y in range(h):
            worn = (x in (0, w - 1) and w > 2 and r.random() < 0.13) or (y == 0 and h > 1 and r.random() < 0.18)
            grid[y][x] = 20 if worn else grid[y][x] - (y < streak)
    return grid


def iron(r, e, f, w, h, base):
    """An iron block: smooth rows in three tones, which run on from part to part."""
    top = int(e["from"][2] if f in ("up", "down") else 60 - e["to"][1])
    return [[base + (1, 0, -1)[(top + y) % 3]] * w for y in range(h)]


def facets(r, e, f, w, h, base):
    """A cut gem: each face has four slanting sides, light above and on the left, round a flat middle."""
    grid = []
    for y in range(h):
        grid.append([])
        for x in range(w):
            near, light = min((y, 2), (x, 1), (w - 1 - x, -1), (h - 1 - y, -2))
            grid[y].append(base + (light if near < min(w, h) / 2 - 1.5 and near < 2 else 0) - (near == 1 and light > 0))
    return grid


def sandstone(r, e, f, w, h, base):
    """Sandstone: fine grains, and on a tall side a dark layer under the edge."""
    grid = runs(r, w, h, base, (46, 20, 18, 16), (1, 1, 2, 3))
    if h >= 5 and f not in ("up", "down"):
        grid[2] = [base - r.choice((2, 2, 1)) for _ in range(w)]
    return grid


def bricks(r, e, f, w, h, base):
    """Nether bricks: courses 4 high with a light upper edge and dark joints; a low part is one course."""
    if e["name"] in ("muzzle", "tusk_0", "tusk_1") or e["name"] == "face" and f == "north" and e["paint"] == "skin":
        # lighter and without joints: the features must show
        return runs(r, w, h, base + 1, (70, 30, 0, 0), (1, 2, 3))
    grid = runs(r, w, h, base, (60, 30, 10, 0), (1, 2, 3))
    for y in range(h):
        course, row = divmod(h - 1 - y, 4) if h >= 4 else (0, 1 + h - 1 - y)
        shift = 3 + 4 * ((course + int(e["from"][1])) % 2)
        for x in range(w):
            if (h >= 4 and row == 0) or (w >= 5 and x % 8 == shift):
                grid[y][x] = base - 3
            elif row == 3:
                grid[y][x] = base + (r.random() < 0.8)
    return grid


def tiles(r, e, f, w, h, base):
    """Deepslate tiles: 8 wide and 4 high with dark joints, which run on from part to part; none in a face."""
    grid = runs(r, w, h, base, (56, 24, 20, 0), (1, 2, 3))
    (x0, _, z0), (x1, top, z1) = e["from"], e["to"]
    if e["tex"] == "head" and f == "north":
        return grid
    for y in range(h):
        course, row = divmod(int(z0 + y if f in ("up", "down") else 60 - top + y), 4)
        for x in range(w):
            u = int({"north": x1 - x, "south": x0 + x + 1, "east": z1 - x, "west": z0 + x + 1}.get(f, x0 + x + 1)) - 1
            if row == 3 or (u + 4 * (course % 2)) % 8 == 1:
                grid[y][x] = base - 3
            elif row == 0:
                grid[y][x] += 1
    return grid


def speckled(r, e, f, w, h, base):
    """Andesite: light and dark specks."""
    return runs(r, w, h, base, (36, 26, 26, 12), (1, 1, 2))


def purpur(r, e, f, w, h, base):
    """Purpur: smooth tiles, 8 high and at most 8 wide, with a light and a dark edge."""
    grid = runs(r, w, h, base, (74, 16, 10, 0), (1, 2, 2, 3))
    if e["tex"] == "head" and f not in ("up", "down"):  # no joint down the middle of a face
        return runs(r, w, h, base, (40, 28, 22, 10), (1, 2, 2))
    for y in range(h):
        for x in range(w):
            if (h > 8 and (h - 1 - y) % 8 == 7) or (w >= 9 and x == w // 2 - 1):
                grid[y][x] = base - 2
            elif w >= 9 and x == w // 2:
                grid[y][x] = base + 1
    return grid


def planks(r, e, f, w, h, base):
    """Planks: boards 4 high with a dark seam; a post (a tall, narrow face) has its grain upright."""
    if h > 2 * w:
        return [list(row) for row in zip(*runs(r, h, w, base, (56, 24, 20, 0), (2, 3, 4, 5)))]
    grid = runs(r, w, h, base, (56, 24, 20, 0), (2, 3, 4, 5))
    for y in range(3, h, 4):
        grid[y] = [base - r.choice((2, 2, 3)) for _ in range(w)]
    return grid


# The parts of a carved post, from the column up to the nose.
POST = ("pillar", "ledge", "band", "neck", "jaw", "face", "muzzle")


def carved(r, e, f, w, h, base):
    """One post of upright boards, which run on through the column, the neck and the head. The rest is planks."""
    if f in ("up", "down") or not e["name"].startswith(POST):
        return planks(r, e, f, w, h, base)
    (x0, _, z0), (x1, top, z1) = e["from"], e["to"]
    grid = [[base] * w for _ in range(h)]
    for x in range(w):
        across = {"north": x1 - x - 0.5, "south": x0 + x + 0.5, "east": z1 - x - 0.5, "west": z0 + x + 0.5}[f]
        line = random.Random(f"{f} {int(across)}")  # the same line of wood in every part at this place
        tones = []
        while len(tones) < 48:
            tones += [line.choices((0, -1, 1), (50, 28, 22))[0]] * line.choice((2, 3, 4, 5))
        seam = int(across) in (5, 10)
        for y in range(h):
            grid[y][x] += min(0, tones[int(top - y - 0.5)]) - 2 if seam else tones[int(top - y - 0.5)]
            if e["name"] == "neck":  # only a little shadow under the head
                grid[y][x] += 1
    return grid


def cobble(r, e, f, w, h, base):
    """Cobblestone: round stones with dark gaps, which run on from part to part."""
    (x0, _, z0), (x1, top, z1) = e["from"], e["to"]
    grid = []
    for y in range(h):
        grid.append([])
        for x in range(w):
            u = {"north": x1 - x, "south": x0 + x + 1, "east": z1 - x, "west": z0 + x + 1}.get(f, x0 + x + 1) - 0.5
            v = z0 + y + 0.5 if f in ("up", "down") else top - y - 0.5
            stones = []
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    a, b = int(u // 4) + i, int(v // 3) + j
                    one = random.Random(f"{f} {a} {b}")
                    place = (a + one.uniform(0.25, 0.75)) * 4 - u, (b + one.uniform(0.25, 0.75)) * 3 - v
                    stones.append((place[0] ** 2 * 0.6 + place[1] ** 2, one.choice((-1, 0, 0, 1)), place[1]))
            near, second = sorted(stones)[:2]
            gap = second[0] ** 0.5 - near[0] ** 0.5 < 0.45
            grid[-1].append(base - 2 if gap else base + near[1] + (near[2] < -0.6))
    return grid


def bone(r, e, f, w, h, base):
    """Bone block: upright ridges with fine dark grooves, which run on from part to part; smooth on top."""
    grid = runs(r, w, h, base, (70, 16, 14, 0), (1, 2, 2, 3))
    if f in ("up", "down"):
        return grid
    (x0, _, z0), (x1, _, z1) = e["from"], e["to"]
    for x in range(w):
        across = int({"north": x1 - x, "south": x0 + x + 1, "east": z1 - x, "west": z0 + x + 1}[f] - 0.5)
        for y in range(h):
            grid[y][x] += {0: -2, 1: 1}.get(across % 5, 0)
    return grid


def skin(r, e, f, w, h, base):
    """Skin and bone: smooth, with a spot now and then."""
    return runs(r, w, h, base, (50, 26, 18, 6), (1, 2, 2, 3))


def soft(e, f):
    """Whether the specks must be soft, so that the features of a face show."""
    return e.get("calm") and (f == "north" or e["name"] != "face")


def specks(r, w, h, weights):
    """Single specks of the five tones that a material lists for them (materials.specks). They take no light on the edges and
    no shadows, which would hide them."""
    return [[r.choices((12, 19, 26, 33, 40), weights)[0] for _ in range(w)] for _ in range(h)]


def dirt(r, e, f, w, h, base):
    """Dirt: its four browns side by side, and a grey pebble here and there."""
    return specks(r, w, h, (8, 43, 36, 13, 0) if soft(e, f) else (15, 38, 25, 19, 3))


def veins(r, e, f, w, h, base):
    """Calcite: grey veins that run on through the light rock from part to part."""
    out = []
    for y in range(h):
        row = []
        for x in range(w):
            px, py, pz = moss.point(e, f, x, y) if f != "down" else (x, 0, y)
            vein = abs((px + pz + py * 0.8 + 5 * moss.noise((px, py, pz), 4.5)) / 6.5 % 1 - 0.5)
            row.append((12, 19, 26, 33, 40)[sum(vein > edge for edge in (0.05, 0.11, 0.2, 0.36))])
        out.append(row)
    return out


def polished(r, e, f, w, h, base):
    """Polished diorite: its grains, with a light edge above and a dark one below and on the right."""
    grid = specks(r, w, h, (0, 10, 22, 36, 32))
    if w >= 4 and h >= 3:
        for row in grid:
            row[-1] = 19
        grid[0] = [40 if x % 5 else 33 for x in range(w)]
        grid[-1] = [12] * w
    return grid


def calcite(r, e, f, w, h, base):
    """Calcite: soft clouds of light and darker rock, without veins."""
    out = []
    for y in range(h):
        row = []
        for x in range(w):
            place = moss.point(e, f, x, y) if f != "down" else (x, 0, y)
            cloud = 0.7 * moss.noise(place, 2.3) + 0.3 * r.random()
            row.append((19, 26, 33, 40)[sum(cloud > edge for edge in (0.3, 0.43, 0.6))])
        out.append(row)
    return out


# The surfaces whose specks must not be changed by the light on an edge.
FLECKED = (dirt, veins, polished, calcite)
# Metal and gems are smooth; nothing else is (the owner, 2026-12-05).
METAL = (copper, oxidized, iron, facets)


def leaves(r, e, f, w, h, base):
    """A creeper: greens of every tone side by side (nine levels, not six)."""
    return [[r.choices(range(9), (1, 3, 4, 6, 6, 5, 4, 3, 2))[0] + base - (4 if f in ("north", "up") else 3) for _ in range(w)]
            for _ in range(h)]


def hay(r, e, f, w, h, base):
    """A hay bale: upright straws, which run on from part to part, and a red twine round each part."""
    if f in ("up", "down"):
        return runs(r, w, h, base, (46, 28, 26, 0), (1, 1, 2))
    (x0, _, z0), (x1, _, z1) = e["from"], e["to"]
    grid = []
    for y in range(h):
        grid.append([])
        for x in range(w):
            across = int({"north": x1 - x, "south": x0 + x + 1, "east": z1 - x, "west": z0 + x + 1}[f] - 0.5)
            grid[y].append(base + (-2, 1, -1, 0, 1, -2, 0)[across % 7] + (r.random() < 0.15))
    if h >= 3 and not e["name"].startswith("ledge"):
        grid[1] = [20] * w
    if e["name"].startswith("pillar"):
        grid[h - 2] = [20] * w
    return grid
