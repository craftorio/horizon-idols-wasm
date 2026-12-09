"""The heads on the grid of vanilla's mobs: a face of 8 x 8 whole pixels, as a skull's (a villager's is 8 x 10, a piglin's
10 x 8). Hats, ears, horns, tusks and noses are boxes outside it. The front looks north, at z = 4.
"""
import skins
from geometry import box, square


def cube(y, layout, w=8, h=8, d=8, **own):
    """The head itself; layout: its drawing (skins.py). A head less deep than 8 px stays centred on the column."""
    e = box("face", [8 - w / 2, y, 8 - d / 2], [8 + w / 2, y + h, 8 + d / 2], "head", "skin")
    return dict(e, skin=layout, **own)


def eye(n, y, col, row, w=2, h=2):
    """A glowing eye on the front: its first column and row, as one sees it on an 8 px face."""
    return box(f"eye_{n}", [12 - col - w, y + 8 - row - h, 3.9], [12 - col, y + 8 - row, 4], "eye", "eye", glow=True,
               outline=None)


def plain(y, glow=True):
    """A face of our own: two eyes of 2 x 2 px under the brow, which glow or are black sockets."""
    e = square("face", 8, y, y + 8, "head", "face")
    e["marks"] = [(1, 3, 2, 4), (5, 7, 2, 4)]
    return [e] + ([eye(0, y, 1, 2), eye(1, y, 5, 2)] if glow else [])


def pair(name, frm, to, paint):
    """A box on the left side of the head and its mirror image on the right."""
    return [box(f"{name}_0", frm, to, "head", paint),
            box(f"{name}_1", [16 - to[0], frm[1], frm[2]], [16 - frm[0], to[1], to[2]], "head", paint)]


def pupil(n, x, y, z):
    """A glowing pupil of one pixel, on a front at z."""
    return box(f"eye_{n}", [x, y, z - 0.1], [x + 1, y + 1, z], "eye", "pupil", glow=True, outline=None)


def muzzle(y, nose, w=4):
    e = box("muzzle", [8 - w / 2, y, 2], [8 + w / 2, y + 3, 4], "head", "muzzle")
    return dict(e, nose=nose)


def jackal(y):
    """Desert: black eyes and two tall ears with a step on the inner side."""
    return (plain(y, glow=False) + [muzzle(y, "small")] + pair("ear", [4, y + 8, 5], [6, y + 12, 7], "ear")
            + pair("ear_step", [6, y + 8, 5], [7, y + 10, 7], "ear"))


def ender(y):
    """End: a dragon with glowing eyes, two horns that curve inwards and a long snout in the proportions of vanilla's: an
    upper lip over a jaw, and two nostrils on top near its tip. The snout ends 2 px before the block."""
    horns = (pair("horn_foot", [2, y + 8, 7], [5, y + 9, 9], "horn") + pair("horn", [2, y + 9, 7], [4, y + 11, 9], "horn")
             + pair("horn_tip", [3, y + 11, 7], [5, y + 12, 9], "horn"))
    out = plain(y) + [square("brow", 10, y + 6, y + 8, "head", "brow"), square("plate", 4, y + 8, y + 10, "head", "plate")]
    return out + horns + [box("muzzle", [5, y + 1, -2], [11, y + 3, 4], "head", "lip"),
                          box("jaw", [5, y, -1], [11, y + 1, 4], "head", "cap")] + pair(
        "nostril", [6, y + 3, -1], [7, y + 4, 1], "nostril")


def nose(y):
    return dict(box("muzzle", [7, y - 1, 2], [9, y + 3, 4], "head", "brow"), part="nose")


def villager(y):
    """Village: a villager in a straw hat: its crown is the top of the head, the brim goes round it."""
    return [cube(y, "villager", h=10), nose(y), dict(square("brow", 12, y + 7, y + 8, "head", "brow"), part="hat")]


def witch(y):
    """Swamps: a witch with the long nose, her wart and a pointed hat that leans to one side, as vanilla's."""
    hat = [box("brow", [3, y + 8, 3], [13, y + 10, 13], "head", "brow"), box("hat_0", [4, y + 10, 5], [11, y + 13, 12], "head", "brow"),
           box("hat_1", [6, y + 13, 7], [10, y + 16, 11], "head", "brow"),
           box("hat_2", [7, y + 16, 9], [8, y + 17, 10], "head", "brow")]
    wart = dict(box("wart", [7, y, 1], [8, y + 1, 2], "head", "brow"), part="head")
    eyes = [pupil(0, 6, y + 3, 4), pupil(1, 9, y + 3, 4)]
    return [cube(y, "witch", h=10), *eyes, nose(y), wart] + [dict(e, part="hat") for e in hat]


def weaponsmith(y):
    """Village: a villager without a hat, with a patch over one eye and its strap round the head."""
    return [cube(y, "weaponsmith", h=10), nose(y)]


def piglin(y):
    """Nether: a statuette of a piglin, carved from one block: flat snout, a golden tusk on each side of it, glowing eyes, and
    two ears that hang from the top of the sides and stand away from them."""
    snout = box("muzzle", [6, y, 3], [10, y + 4, 4], "head", "snout")
    tusks = [dict(e, part="body") for e in pair("tusk", [5, y, 3], [6, y + 2, 4], "brow")]
    ears = [e for n, (x, low, high) in enumerate([(2, 3, 6), (1, 2, 5), (0, 1, 3)])
            for e in pair(f"ear{n}", [x, y + low, 6], [x + 1, y + high, 10], "ear")]
    return [cube(y, "piglin", w=10), snout, pupil(0, 5, y + 4, 4), pupil(1, 10, y + 4, 4)] + tusks + ears


def straw(y):
    """What players craft, the plainest idol: a straw effigy on an oak board, with Steve's face under a band, and loose straws
    on top."""
    ends = [([10, y + 8, 6], [11, y + 10, 7]), ([6, y + 8, 9], [7, y + 9, 10]), ([8, y + 8, 5], [9, y + 9, 6])]
    return [cube(y, "straw")] + [box(f"straw_{i}", frm, to, "head", "plate", outline=None) for i, (frm, to) in enumerate(ends)]


def cow(y):
    """Plains: a cow of stone with a broad muzzle and two small horns."""
    nose = dict(box("muzzle", [5, y, 3], [11, y + 3, 4], "head", "skin"), skin="cow_muzzle", part="tusk", calm=True, plain=True)
    return ([cube(y, "cow", calm=True), pupil(0, 5, y + 4, 4), pupil(1, 10, y + 4, 4), nose]
            + [dict(e, plain=True) for e in pair("horn", [3, y + 6, 5], [4, y + 9, 6], "horn")])


def pig(y):
    """Plains: a pig with vanilla's face: the eyes at its edges, and a small snout."""
    snout = dict(box("muzzle", [6, y + 1, 3], [10, y + 4, 4], "head", "skin"), skin="pig_snout", part="tusk", calm=True)
    return [cube(y, "pig", calm=True), snout]


def sheep(y):
    """Plains: a sheep. Her dark face stands out of the wool, with vanilla's eyes and nose."""
    face = dict(box("muzzle", [5, y, 2], [11, y + 5, 4], "head", "skin"), skin="sheep_face", calm=True)
    return [cube(y, "sheep"), pupil(0, 5, y + 3, 2), pupil(1, 10, y + 3, 2), face]


def goat(y):
    """Mountains: a goat of stone with two tall horns, ears at the sides and a beard."""
    face = dict(box("muzzle", [6, y, 1], [10, y + 4, 4], "head", "skin"), skin="goat_nose", part="nose", calm=True)
    horns = [dict(e, part="patch") for e in pair("horn", [5, y + 8, 7], [7, y + 13, 9], "brow")]
    return ([cube(y, "goat", calm=True), pupil(0, 4, y + 4, 4), pupil(1, 11, y + 4, 4), face,
             dict(box("beard", [7, y - 3, 3], [9, y, 4], "head", "brow"), part="tusk")] + horns
            + pair("ear", [2, y + 5, 7], [4, y + 7, 8], "ear"))


def polar_bear(y):
    """Snow: a polar bear with vanilla's face: small eyes right over the snout, and a big dark nose. Round ears."""
    face = dict(box("muzzle", [5, y, 1], [11, y + 3, 4], "head", "skin"), skin="bear_nose", calm=True)
    eyes = [dict(pupil(n, x, y + 3, 4), paint="spark") for n, x in enumerate((5, 10))]
    return [cube(y, "polar_bear", calm=True), *eyes, face] + pair("ear", [3, y + 7, 7], [5, y + 9, 8], "ear")


def iron_golem(y):
    """Villages: vanilla's golem with his long nose and red eyes."""
    return [cube(y, "iron_golem", h=10, calm=True), pupil(0, 5, y + 3, 4), pupil(1, 10, y + 3, 4), nose(y)]


def steve(y):
    """The global idol: Steve, cast in gold."""
    return [dict(cube(y, "steve"), paint="cast")]


def alex(y):
    """The departure idol: Alex, cast in gold."""
    return [dict(cube(y, "alex"), paint="cast")]


def sunk(y, layout, holes):
    """A head with holes in its front, 1 px deep, at the letters `holes` of its drawing. Behind them is light."""
    deep = [[ink in holes for ink in line] for line in skins.DRAWINGS[layout]["north"]]
    whole = {"skin": layout, "top": y + 8}
    out, done = [], {(c, r) for r in range(8) for c in range(8) if deep[r][c]}
    cells = set(done)
    for row in range(8):  # the front, in boxes round the holes
        for col in range(8):
            if (col, row) in done:
                continue
            w = next((n for n in range(1, 8 - col) if (col + n, row) in done), 8 - col)
            h = next((n for n in range(1, 8 - row) if any((c, row + n) in done for c in range(col, col + w))), 8 - row)
            done |= {(c, r) for c in range(col, col + w) for r in range(row, row + h)}
            part = box(f"front_{len(out)}", [12 - col - w, y + 8 - row - h, 4], [12 - col, y + 8 - row, 5], "head", "skin")
            out.append(dict(part, **whole))
    (left, right), (first, last) = [(min(n), max(n) + 1) for n in zip(*cells)]
    light = box("eye_inside", [12 - right, y + 8 - last, 4.9], [12 - left, y + 8 - first, 5], "eye", "inside", glow=True, outline=None)
    back = box("face", [4, y, 5], [12, y + 8, 12], "head", "skin")
    return [dict(back, **whole), *out, dict(light, cells=[(c - left, r - first) for c, r in cells])]


# How much the head of the green creeper glows: enough to know him in the dark.
FAINT = 8


def creeper(y):
    """Dungeons: the real creeper. The light shows in his eyes and his mouth, in vanilla's places."""
    return [dict(e, light=FAINT, faint=True) if e["paint"] == "skin" else e for e in sunk(y, "creeper", "dk")]


def stone_creeper(y):
    """Dungeons: a creeper of stone. The light shows in all of his eyes and his mouth."""
    return sunk(y, "creeper", "dk")


def skeleton(y):
    """Dungeons: a skeleton with deep eyes."""
    return sunk(y, "skeleton", "E")


def fox(y):
    """Forests: vanilla's fox. A wide face with a light snout and the nose on it, two small ears at the outer edges with light
    tips."""
    snout = dict(box("muzzle", [6, y, 2], [10, y + 2, 5], "head", "skin"), skin="fox_snout", part="tusk", calm=True)
    eyes = [pupil(0, 4, y + 2, 5), pupil(1, 11, y + 2, 5)]
    ears = [dict(e, paint="skin", skin="fox_ear") for e in pair("ear", [4, y + 6, 6], [6, y + 8, 7], "ear")]
    return [cube(y, "fox", h=6, d=6), *eyes, snout] + ears


def wolf(y):
    """Forests: vanilla's wolf, with a head of 8 px as the fox's (ART-RULES.md): a dark mask, a long snout with the nose on
    its tip, and ears at the outer corners."""
    muzzle = dict(box("muzzle", [6, y, 1], [10, y + 3, 5], "head", "skin"), skin="wolf_snout")
    eyes = [pupil(0, 6, y + 3, 5), pupil(1, 9, y + 3, 5)]
    return [cube(y, "wolf", h=6, d=6), *eyes, muzzle] + pair("ear", [4, y + 6, 7], [6, y + 8, 8], "ear")


def frog(y):
    """Swamps: vanilla's frog. A light jaw, a crown over it with the mouth between them, and two eyes on the crown at its
    front corners. 8 px wide, not vanilla's 7: centred, the head is 6 or 8, and with 6 the eyes touch (ART-RULES.md)."""
    jaw = dict(box("jaw", [4, y, 4], [12, y + 3, 12], "head", "skin"), skin="frog_jaw")
    crown = dict(box("face", [4, y + 3, 4], [12, y + 6, 12], "head", "skin"), skin="frog_crown")
    out = [jaw, crown]
    for n, (x0, pupil_x) in enumerate(((9, 10), (4, 4))):  # the eye on the left as one sees it, then the right one
        out.append(dict(box(f"bulge_{n}", [x0, y + 6, 4], [x0 + 3, y + 8, 7], "head", "skin"), skin=f"frog_eye_{n}"))
        out.append(box(f"eye_{n}", [pupil_x, y + 6, 3.9], [pupil_x + 2, y + 7, 4], "eye", "pupil", glow=True, outline=None))
    return out


HEADS = {"steve": steve, "alex": alex, "goat": goat, "polar_bear": polar_bear, "iron_golem": iron_golem,
         "desert_jackal": jackal, "nether_piglin": piglin, "end_idol": ender,
         "village_villager": villager, "village_weaponsmith": weaponsmith, "witch": witch, "creeper": creeper, "stone_creeper": stone_creeper, "skeleton": skeleton,
         "straw": straw, "cow": cow, "pig": pig, "sheep": sheep, "fox": fox, "wolf": wolf, "frog": frog}
