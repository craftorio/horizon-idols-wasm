"""The drawings of the mobs' heads: where the eyes, the mouth and the rest are, in our own pixels, for any material.

A drawing has a side's rows from the top, as one sees it from outside (the idol looks north). `.` is the material, 1 to 4
the material so many levels darker, and a letter one of the inks.
"""
import materials
from grain import FLECKED, METAL
from paint import mix, surface, to_rgb

BLANK = ["........"] * 10
DRAWINGS = {
    "villager": {  # H: the crown of the hat
        "north": ["HHHHHHHH", "HHHHHHHH", "........", "........", "........", ".bbbbbb.", ".wg..gw.", "2......2", "2.mmmm.2",
                  "2......2"],
        "east": ["HHHHHHHH"] * 2 + BLANK[2:], "west": ["HHHHHHHH"] * 2 + BLANK[2:],
        "south": ["HHHHHHHH"] * 2 + BLANK[2:], "up": ["HHHHHHHH"] * 8},
    "witch": {
        "north": ["HHHHHHHH", "HHHHHHHH", "........", "........", "........", ".bbbbbb.", ".wu..uw.", "2......2", "2.mmmm.2",
                  "2......2"],
        "east": ["HHHHHHHH"] * 2 + BLANK[2:], "west": ["HHHHHHHH"] * 2 + BLANK[2:],
        "south": ["HHHHHHHH"] * 2 + BLANK[2:], "up": ["HHHHHHHH"] * 8},
    "weaponsmith": {
        "north": ["........", "........", "........", "SS......", "..SS....", ".bbbSPP.", ".wg.PPPP", "2....PP2", "2.mmmm.2",
                  "2......2"],
        "east": BLANK[:3] + ["SSSSSSSS"] + BLANK[4:], "west": BLANK[:5] + ["......SS", "SSSSSS.."] + BLANK[7:],
        "south": BLANK[:3] + ["..SSSSSS", "SS......"] + BLANK[5:]},
    "piglin": {
        "north": ["..........", "..........", "..........", "11..11..11"[:10], "..244442..", "1214444121", "1244444421",
                  "2444444442"],
        "east": BLANK[:6] + ["11111111"] * 2, "west": BLANK[:6] + ["11111111"] * 2,
        "south": ["..........", "..........", "..........", "..........", "..........", "..........", "1111111111",
                  "1111111111"]},
    "straw": {"north": ["........"] * 4 + [".wp..pw.", "...33...", "..b44b..", "..bbbb.."]},
    "creeper": {
        "north": ["........", "........", ".dd..dd.", ".dk..kd.", "...dd...", "..dkkd..", "..kkkk..", "..d..d.."]},
    "skeleton": {
        "north": ["........", "........", "........", "........", ".EE..EE.", "1..44..1", "4bbbbbb4", "........"],
        "east": BLANK[:4] + ["1......."] + ["11111111"] * 2 + ["2222...."],
        "west": BLANK[:4] + [".......1"] + ["11111111"] * 2 + ["....2222"],
        "south": BLANK[:3] + ["11111111"] * 2 + ["22222222"] * 2 + ["33333333"]},
    "cow": {"north": ["DD....DD", "DDD..DDD", "DD....DD", "wDD..DDw", "DDDDDDDD", "DDDDDDDD", "DDDDDDDD", "DDDDDDDD"],
            "east": ["DDDDDDDD"] * 2 + ["DDDD..DD", "DDD...DD", "DDD..DDD"] + ["DDDDDDDD"] * 3, "west": ["DDDDDDDD"] * 8,
            "south": ["DDDDDDDD", "DD..DDDD", "D....DDD", "D...DDDD"] + ["DDDDDDDD"] * 4,
            "up": ["DD....DD"] * 4 + ["DDD..DDD", "DDDDDDDD", "DDDDDDDD", "DDDDDDDD"]},
    "cow_muzzle": {"north": ["......", ".p11p.", "122221"]},
    "pig": {"north": ["........", "........", "........", "kW....Wk", "........", "........", "........", "11111111"]},
    "pig_snout": {"north": ["....", "p..p", "...."]},
    "sheep": {},
    "sheep_face": {"north": ["......", ".W..W.", "......", "..NN..", "1.22.1"]},
    "goat": {"north": ["...22...", "...22...", "...22...", ".w.22.w.", "...22...", "........", "........", "11111111"]},
    "goat_nose": {"north": ["....", ".11.", "p..p", "1111"]},
    "polar_bear": {"north": ["........", "........", "........", "211..112", "..1..1..", "........", "........", "........"]},
    "bear_nose": {"north": [".2222.", "2pppp2", "pppppp"]},
    "iron_golem": {
        "north": ["........", "1......1", "22111122", "1......1", "bbbbbbbb", ".bb..bb.", ".bb..bb.", ".33..33.", "........",
                  "........"],
        "east": BLANK[:2] + ["......22", ".....2..", "....2..b", "....2...", "...2....", "222.....", "1.......", "........"],
        "west": BLANK[:2] + ["22......", "..2.....", "b..2....", "...2....", "....2...", ".....222", ".......1", "........"]},
    # T: the lighter tones of the material, as a tusk has them (the fox's cheeks, the frog's belly)
    "fox": {"north": ["1......1", "1......1", "21....12", ".w....w.", "11111111", "TTTTTTTT"]},
    "fox_snout": {"north": [".pp.", "...."]},
    "fox_ear": {side: ["TT", ".."] for side in ("north", "south", "east", "west")} | {"up": ["TT"]},
    "wolf": {"north": ["........", "........", ".w....w.", "11111111", "11111111", "11111111"]},
    "wolf_snout": {"north": [".pp.", "....", "2222"]},
    "frog_jaw": {"north": ["TTTTTTTT"] * 3},
    "frog_crown": {"north": ["........", "........", "22222222"]},
    "frog_eye_0": {"north": ["...", "..T"]},
    "frog_eye_1": {"north": ["...", "T.."]},
}
INKS = {"g": (46, 124, 46), "d": (22, 48, 18), "k": (4, 6, 4), "e": (70, 70, 70), "n": (128, 128, 128), "u": (146, 92, 158)}


def place(e, f):
    """Where the drawing of the side f starts on a part of a head: its first column and row."""
    if "top" not in e:
        return 0, 0
    (x0, _, z0), (x1, y1, z1) = e["from"], e["to"]
    right = {"north": 12 - x1, "south": x0 - 4, "east": 12 - z1, "west": z0 - 4, "up": x0 - 4}.get(f, 0)
    return right, z0 - 4 if f == "up" else e["top"] - y1


def inside(r, e, f, w, h):
    """The light behind a face, in the colour of the heart: brighter where a hole is wider."""
    cells = set(map(tuple, e["cells"]))
    rows = []
    for y in range(h):
        near = [sum((x + dx, y + dy) in cells for dx in (-1, 0, 1) for dy in (-1, 0, 1)) for x in range(w)]
        rows.append([e["inner"][2 if n < 7 else 3] for n in near])
    return rows


def quiet(grid, lines, flecked):
    """The grain is weaker beside the eyes, the mouth and the other features, but not gone."""
    marks = {(x, y) for y, line in enumerate(lines) for x, ink in enumerate(line) if ink.isalpha() and ink not in "DHT"}
    middle = 26 if flecked else 4
    out = []
    for y, row in enumerate(grid):
        near = [any(place in marks for place in ((x, y - 1), (x, y + 1), (x - 1, y), (x + 1, y))) for x in range(len(row))]
        reach = 7 if flecked else 1
        out.append([max(middle - reach, min(middle + reach, v)) if n else v for v, n in zip(row, near)])
    return out


def skin(r, e, f, w, h):
    """The head's side f, in its material."""
    if f == "down":
        return to_rgb(surface(r, e, f, w, h, 1), e)
    grid = surface(r, e, f, w, h, 4 if f in ("north", "up") else 3)
    right, down = place(e, f)
    lines = [line[right:right + w] for line in DRAWINGS[e["skin"]].get(f, ())[down:down + h]]
    if e["grain"] in METAL:  # smooth, so that the soft features show
        if e.get("calm"):
            grid = [[max(3, min(4, v)) if f != "north" else 4 for v in row] for row in grid]
    else:
        grid = quiet(grid, lines, e["grain"] in FLECKED)
    rows = to_rgb(grid, e)
    own = {"b": e["hair"], "S": e["strap"], "m": mix(e["colours"][0], e["hair"], 0.6), "w": e["white"], "W": mix(e["colours"][5], (255, 255, 255), 0.8), "p": e["dark"], "N": mix(e["colours"][5], (255, 255, 255), 0.35), **INKS}
    for y, line in enumerate(lines):
        for x, ink in enumerate(line):
            if ink in own:
                rows[y][x] = own[ink]
            elif ink.isdigit():
                rows[y][x] = to_rgb([[grid[y][x] - int(ink)]], e)[0][0]
            elif ink in "HPT":  # the hat, the eye patch, and the lighter tones
                tones = {"H": e["hat"], "P": e["patch"], "T": e["tusk"]}[ink]
                rows[y][x] = tones[max(0, min(5, grid[y][x] - (ink == "P")))]
    return rows


def snout(r, e, f, w, h):
    """A flat snout with two tall nostrils."""
    grid = surface(r, e, f, w, h, 5 if f == "up" else 4)
    rows = to_rgb([[v + (y == 0) for v in row] for y, row in enumerate(grid)], e)
    if f == "north":
        for y in (1, 2):
            rows[y][0] = rows[y][w - 1] = to_rgb([[0]], e)[0][0]
    return rows


def lip(r, e, f, w, h):
    """The upper lip of the dragon: a light top, and the dark line of the mouth under it."""
    grid = surface(r, e, f, w, h, 5 if f == "up" else 4)
    if f not in ("up", "down"):
        grid[h - 1] = [v - 2 for v in grid[h - 1]]
    return to_rgb(grid, e)


def nostril(r, e, f, w, h):
    return [[e["dark"]] * w for _ in range(h)] if f == "north" else to_rgb([[4] * w for _ in range(h)], e)


def spark(r, e, f, w, h):
    """A small eye: only its dark rim glows."""
    return [[e["eyes"][0]] * w for _ in range(h)]


def pupil(r, e, f, w, h):
    return [[e["eyes"][1]] * w for _ in range(h)]


# The faces that are cast in gold: the number of a tone of the gold block (materials.py), in the places of the player skins.
CASTS = {
    "steve": {"north": ["22222222", "22222222", "26776662", "67766666", "68066086", "66633666", "44211244", "64222244"],
                "east": ["22222222", "22222222", "22222222", "22222222", "22222462", "22222666", "22246446", "44464644"],
                "west": ["22222222", "22222222", "22222222", "22222222", "26422222", "66622222", "64464222", "44646444"],
                "south": ["22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "44222244"],
                "up": ["22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "22222222", "22222222"]},
    "alex": {"north": ["23232232", "23222223", "22226622", "22267762", "68077086", "66666666", "66611666", "66666666"],
               "east": ["22223222", "23323222", "23322222", "33222222", "22222662", "22226666", "22226666", "22233666"],
               "west": ["22232222", "22233223", "23222322", "22322222", "23232222", "62323222", "66323222", "62222222"],
               "south": ["22222222", "32222232", "32322332", "23322322", "23222322", "23223222", "32223222", "22222222"],
               "up": ["23323232", "22223222", "22222222", "33233332", "22222222", "22223322", "22222222", "22222222"]},
}


def cast(r, e, f, w, h):
    tones = materials.CAST
    return [[tones[int(n)] for n in row] for row in CASTS[e["skin"]][f]] if f != "down" else [[tones[2]] * w for _ in range(h)]
