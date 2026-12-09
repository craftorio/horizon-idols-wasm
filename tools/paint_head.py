"""Pixel art of the heads, after the idols of the concept art: the brow and the top lit, the light of the eyes on the
stone around them and under the brow, a muzzle with a dark nose, ears, horns and tusks.
"""
import skins
from paint import bevel, mix, surface, to_rgb


def side(f):
    return f in ("north", "south", "east", "west")


def tint(rows, cells, amount, e):
    """The light of the eyes on the given (row, column) cells; dark eyes give none."""
    if not e["eyes"]:
        return rows
    for y, x in cells:
        if 0 <= y < len(rows) and 0 <= x < len(rows[0]):
            rows[y][x] = mix(rows[y][x], e["eyes"][1], amount)
    return rows


def face(r, e, f, w, h):
    grid = bevel(surface(r, e, f, w, h, 4 if f == "north" else 3, 0.3), 0, -1, 0, -1 if f != "north" else 0)
    if f != "north":
        grid[0] = [v - 1 for v in grid[0]]  # under the brow
        return to_rgb(grid, e)
    marks = e.get("marks", [])
    for y in range(h if e["eyes"] and e["halo"] > 0.2 else 0):  # light stone round the eyes, as on the concept
        for c0, c1, _, r1 in marks:
            for x in range(max(0, c0 - 1), min(w, c1 + 1)):
                if y <= r1:
                    grid[y][x] = max(grid[y][x], 4)
    rows = to_rgb(grid, e)
    ring = set()
    for c0, c1, r0, r1 in marks:  # the eyes' blue light on the stone one texel round them
        ring |= {(y, x) for y in range(r0, r1 + 1) for x in (c0 - 1, c1)} | {(r1, x) for x in range(c0, c1)}
    if not e["eyes"]:  # eyes that do not glow: black sockets
        for c0, c1, r0, r1 in marks:
            for y in range(r0, r1):
                rows[y][c0:c1] = [e["dark"]] * (c1 - c0)
                rows[y][c0 - 1 if c0 < w / 2 else c1] = to_rgb([[0]], e)[0][0]  # a shadow on the outer side
    return tint(rows, ring, e["halo"], e)


def muzzle(r, e, f, w, h):
    if f == "up":
        return to_rgb(bevel(surface(r, e, f, w, h, 4), 1, -1, 0, 0), e)
    if f == "down":
        return to_rgb([[1] * w for _ in range(h)], e)
    grid = bevel(surface(r, e, f, w, h, 3, 0.2), 1, -1, 0, 0)
    if f != "north":
        return to_rgb(grid, e)
    rows = to_rgb(grid, e)
    mid = w // 2
    if e.get("nose") == "two":  # two nostrils apart, and the mouth's line
        rows[1][1] = rows[1][w - 2] = e["dark"]
        rows[h - 1][mid - 1] = rows[h - 1][mid] = to_rgb([[0]], e)[0][0]
        return rows
    rows[1][mid - 1] = rows[1][mid] = e["dark"]  # a small nose, and the mouth's line
    rows[h - 1][mid - 1] = rows[h - 1][mid] = to_rgb([[0]], e)[0][0]
    return rows


def brow(r, e, f, w, h):
    if f == "up":
        return to_rgb(bevel(surface(r, e, f, w, h, 4, 0.3), 1, 0, 1, 0), e)
    if f == "down":
        return tint(to_rgb(surface(r, e, f, w, h, 2, 0.2), e), {(y, x) for y in range(h) for x in range(w)}, 0.2, e)
    grid = surface(r, e, f, w, h, 4, 0.3)
    grid[0] = [v + 1 for v in grid[0]]
    return to_rgb(bevel(grid, 0, -1, 0, -1), e)


def cap(r, e, f, w, h):
    if f == "up":  # a lighter plate inset on the top, as on the concept
        grid = surface(r, e, f, w, h, 4, 0.3)
        for y in range(1, h - 1):
            for x in range(1, w - 1):
                grid[y][x] = 5 if (y in (1, h - 2) or x in (1, w - 2)) else grid[y][x]
        return to_rgb(grid, e)
    return to_rgb(bevel(surface(r, e, f, w, h, 3, 0.3), 0, -1, 0, -1), e)


def plate(r, e, f, w, h):
    if f == "up":
        return to_rgb(bevel(surface(r, e, f, w, h, 5, 0.25), 0, -1, 0, -1), e)
    return to_rgb(surface(r, e, f, w, h, 4, 0.2), e)


def ear(r, e, f, w, h):
    grid = bevel(surface(r, e, f, w, h, 4, 0.2), 1, 0, 0, -1)
    if f == "north" and w > 2:  # the dark inside of the ear
        for y in range(1, h):
            grid[y][w // 2] = 1
    return to_rgb(grid, e)


def horn(r, e, f, w, h):
    return to_rgb(bevel(surface(r, e, f, w, h, 4, 0.25), 1, -1 if h > 1 else 0, 0, 0), e)


PAINTERS = {"skin": skins.skin, "snout": skins.snout, "lip": skins.lip, "inside": skins.inside, "nostril": skins.nostril,
            "pupil": skins.pupil, "spark": skins.spark, "cast": skins.cast, "face": face, "muzzle": muzzle, "brow": brow, "cap": cap,
            "plate": plate, "ear": ear, "horn": horn}
