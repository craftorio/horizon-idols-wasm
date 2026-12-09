"""Pixel art of the idols: each face of each element is drawn into its texture, one texel to a model pixel.

The look follows the concept art and vanilla stone: a few greys, light on the top edge, shadow on the bottom edge,
some noise fixed by a seed (the same pictures on every run). The light strip and the eyes are flat bright colours:
they glow in the game.
"""
import random
import zlib


def rng(*key):
    return random.Random(zlib.crc32("/".join(map(str, key)).encode()))


def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def glow_palette(colour, deep=None, hot=None):
    """The strip's colours from the biome colour of art-source: dark edge, edge, colour, hot centre. deep: the dark
    edge, for a colour whose edge is not a darker orange. hot: the middle, where a nearly white one does not fit."""
    c = tuple(colour)
    deep = deep or (min(255, round(c[0] * 0.9)), round(c[1] * 0.55), round(c[2] * 0.35))
    return [deep, mix(deep, c, 0.5), c, hot or mix(c, (255, 255, 240), 0.55)]


def stone(r, w, h, base=3, spread=0.35):
    """A grid of grey levels: the base level with blotches one level darker or lighter, as vanilla stone has."""
    grid = [[base] * w for _ in range(h)]
    for _ in range(round(w * h * spread / 2.5)):
        bw, bh = r.choice([(1, 1), (2, 1), (2, 1), (3, 1), (1, 2), (2, 2)])
        x0, y0 = r.randrange(w), r.randrange(h)
        level = base + (1 if r.random() < 0.45 else -1)
        for y in range(y0, min(h, y0 + bh)):
            for x in range(x0, min(w, x0 + bw)):
                grid[y][x] = level
    return grid


def surface(r, e, f, w, h, base=3, spread=0.35):
    """The surface of the element's block (grain.py), or plain blotches where a style has none."""
    return e["grain"](r, e, f, w, h, base) if e["grain"] else stone(r, w, h, base, spread)


def bevel(grid, top=1, bottom=-1, left=0, right=0):
    h, w = len(grid), len(grid[0])
    for x in range(w):
        grid[0][x] += top
        if h > 1:
            grid[h - 1][x] += bottom
    for y in range(h):
        grid[y][0] += left
        if w > 1:
            grid[y][w - 1] += right
    return grid


def to_rgb(grid, e):
    """The grid's levels (0 dark to 5 light) in the element's own colours (styles.py)."""
    return [[e["colours"][max(0, min(len(e["colours"]) - 1, v))] for v in row] for row in grid]


def side(face):
    return face in ("north", "south", "east", "west")


def inner(element, face):
    """A pillar's face that looks into the recess of the light strip."""
    (x0, _, z0), (x1, _, z1) = element["from"], element["to"]
    cx, cz = (x0 + x1) / 2, (z0 + z1) / 2
    return {"east": cx < 8, "west": cx > 8, "south": cz < 8, "north": cz > 8}.get(face, False)


def plinth(r, e, f, w, h):
    if not side(f):
        return to_rgb(bevel(surface(r, e, f, w, h, 3), 1, 0, 1, 0) if f == "up" else surface(r, e, f, w, h, 1, 0.3), e)
    grid = bevel(surface(r, e, f, w, h, 3), 1, -2, 0, -1)
    # two square pits on each side, as on the concept's plinth; a bale of hay has its twine there
    for px in (2, w - 4) if min(grid[1]) < 10 else ():
        for y in range(1, min(3, h - 1)):
            for x in (px, px + 1):
                grid[y][x] = 1 if y == 1 else 2
    return to_rgb(grid, e)


def slab(r, e, f, w, h):
    if not side(f):
        return to_rgb(bevel(surface(r, e, f, w, h, 4, 0.25), 0, 0, 0, 0), e)
    return to_rgb(bevel(surface(r, e, f, w, h, 3), 1, -1), e)


def band(r, e, f, w, h):
    grid = surface(r, e, f, w, h, 3, 0.3)
    if side(f):
        grid = bevel(grid, 1, -1, 0, -1)
    return to_rgb(grid, e)


def pillar(r, e, f, w, h):
    grid = bevel(surface(r, e, f, w, h, 3, 0.3), 1, -1, 0, 0)
    if not inner(e, f):
        # the light edge of a pillar's corner and a crack now and then
        for y in range(h):
            grid[y][0] += 1
        y = r.randrange(2, max(3, h - 2))
        grid[y][w - 1] -= 1
        return to_rgb(grid, e)
    # the walls of the recess: the body's own material, a little darker for depth
    return to_rgb([[v - 1 for v in row] for row in grid], e)


def core(r, e, f, w, h, glow):
    """The light: the hot middle, brightest half way up, the edges darker."""
    out = []
    for y in range(h):
        row = []
        for x in range(w):
            edge = min(x, w - 1 - x)  # 0: the edge of the strip, 1: the middle
            level = 1 if edge == 0 else 3
            if level == 3 and (y in (0, h - 1) or abs(y - h / 2) > h / 3):
                level = 2
            row.append(glow[level])
        out.append(row)
    return out


def collar(r, e, f, w, h):
    if f == "down":
        return to_rgb(surface(r, e, f, w, h, 1, 0.3), e)
    if f == "up":
        return to_rgb(surface(r, e, f, w, h, 4, 0.3), e)
    return to_rgb(bevel(surface(r, e, f, w, h, 3), 1, -2, 0, -1), e)


def neck(r, e, f, w, h):
    return to_rgb(surface(r, e, f, w, h, 1, 0.3), e)


def eye(r, e, f, w, h):
    if f != "north":
        return [[e["eyes"][0]] * w for _ in range(h)]
    out = [[e["eyes"][1]] * w for _ in range(h)]
    out[0][0] = e["eyes"][2]
    return out


PAINTERS = {"plinth": plinth, "slab": slab, "band": band, "collar": collar, "neck": neck, "eye": eye, "pillar": pillar}
WITH_GLOW = {"core": core}


def face(element, f, w, h, glow, key):
    """The picture of one face: h rows of w colours."""
    r = rng(key, element["name"], f)
    if element["paint"] in WITH_GLOW:
        return WITH_GLOW[element["paint"]](r, element, f, w, h, glow)
    import paint_head  # the head's painters use the helpers above

    painter = PAINTERS.get(element["paint"]) or paint_head.PAINTERS[element["paint"]]
    return painter(r, element, f, w, h)


def draw(image, elements, places, tex, glow, key):
    """Draws every face of the texture tex into the PIL image."""
    for e in elements:
        if e["tex"] != tex:
            continue
        for (name, f), (x, y, w, h) in places.items():
            if name != e["name"]:
                continue
            for dy, row in enumerate(face(e, f, w, h, glow, key)):
                for dx, colour in enumerate(row):
                    image.putpixel((x + dx, y + dy), (*colour, 255))
