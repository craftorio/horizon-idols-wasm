"""The materials that an idol can be of: any head (heads.py) in any of them, without a new drawing.

grain: the surface of the block (grain.py). body: its six tones, dark to light, as vanilla's block has them. The rest
is for the parts that must stay readable on it, made from the tones of the material (see `of`): head, nose (a lighter
head), tusk (lighter still), hat, patch (an eye patch), strap and hair (one colour), white (of an eye), dark (noses and
black eyes). strip: what is in the light strip (strips.py).
"""
import grain
from paint import mix

# The tone range of vanilla's stone and stone bricks (89 to 154, steps of about 12), so that the idol fits beside them.
STONE = [(91, 91, 93), (103, 103, 105), (115, 115, 116), (127, 127, 127), (139, 139, 138), (152, 152, 150)]
SAND = [(190, 163, 100), (201, 178, 119), (214, 199, 151), (223, 215, 172), (231, 226, 188), (240, 240, 213)]
SMOOTH = [(127, 127, 127), (143, 143, 143), (157, 157, 157), (163, 163, 163), (168, 168, 168), (176, 176, 176)]
SMOOTH_SAND = [(200, 180, 128), (213, 196, 150), (218, 207, 163), (223, 212, 167), (227, 219, 176), (231, 228, 187)]
CLAY = [(134, 82, 64), (143, 88, 68), (149, 92, 71), (154, 96, 74), (160, 101, 79), (169, 111, 89)]
COPPER = [(146, 74, 52), (163, 87, 62), (180, 98, 71), (191, 108, 80), (203, 114, 85), (215, 123, 100)]
# The green of old copper (the last one again for what is lighter still), then the bare copper.
OXIDIZED = [(59, 108, 88), (68, 130, 110), (77, 149, 130), (82, 164, 134), (90, 178, 147), (110, 197, 159)]
OXIDIZED += [OXIDIZED[5]] * 3 + [(178, 98, 71)]
IRON = [(177, 177, 177), (193, 193, 193), (212, 212, 212), (222, 222, 222), (231, 231, 231), (242, 242, 242)]
DIAMOND = [(21, 188, 192), (44, 208, 214), (75, 232, 230), (104, 246, 234), (158, 254, 235), (213, 255, 246)]
MARBLE = [(168, 169, 166), (196, 196, 192), (212, 214, 210), (226, 227, 222), (238, 240, 237), (250, 250, 250)]
CALCITE = [(184, 186, 183), (200, 202, 198), (213, 215, 210), (222, 223, 219), (230, 231, 228), (240, 241, 239)]
# Deepslate and cobblestone: the average of their faces is vanilla's block's (tones.py, the owner, 2026-12-06).
DEEPSLATE = [(51, 51, 57), (61, 61, 68), (72, 72, 77), (83, 83, 85), (95, 95, 97), (112, 112, 114)]
DEEP_TILES = [(36, 36, 36), (45, 45, 45), (56, 55, 55), (65, 65, 65), (75, 76, 79), (88, 88, 88)]
ANDESITE = [(104, 104, 104), (116, 116, 116), (127, 127, 127), (138, 138, 140), (150, 150, 151), (164, 165, 156)]
DRIPSTONE = [(99, 74, 71), (112, 83, 78), (124, 94, 84), (136, 108, 92), (148, 122, 102), (160, 136, 112)]
# All tones of vanilla's gold block, a little darker, so that the idol's average is the block's: the golden faces
# (skins.py) are made of these alone.
GOLD = [(199, 132, 35), (205, 140, 45), (243, 176, 31), (239, 190, 35), (248, 201, 56), (247, 208, 65), (248, 220, 71),
        (248, 235, 129), (247, 237, 170)]
# The faces cast in gold: the same tones, with darker shades for the hair, the eyes, the nose and the mouth.
CAST = [(160, 99, 25), (181, 115, 32), (228, 158, 34), (236, 179, 38), *GOLD[4:]]
OBSIDIAN = [(18, 12, 28), (27, 18, 40), (37, 26, 54), (48, 34, 70), (62, 45, 90), (82, 62, 116)]
BRICK = [(29, 4, 8), (38, 13, 17), (47, 19, 25), (55, 30, 36), (68, 45, 53), (78, 64, 70)]
PURPUR = [(138, 97, 138), (152, 109, 152), (163, 116, 163), (173, 126, 173), (184, 144, 184), (199, 167, 199)]
# Vanilla's mud bricks, dark to light (the darkest is the joints), a little lighter, so that the joints do not darken it.
MUD_BRICKS = [(108, 83, 71), (128, 95, 73), (142, 105, 80), (151, 115, 82), (159, 122, 93), (173, 136, 99)]
# Its lightest bricks and lighter still, for the frog's belly: sand, not the white that the paler blocks get.
MUD_LIGHT = [(149, 113, 80), (157, 120, 92), (171, 134, 97), (180, 144, 106), (190, 155, 116), (200, 166, 126)]


def specks(body, tones):
    """The six tones of a body, and then the five of its specks, each in seven places, as they take no light."""
    return body + [body[5]] * 3 + [c for c in tones for _ in range(7)]


DIRT = [(89, 61, 41), (105, 73, 50), (121, 85, 58), (136, 97, 66), (150, 108, 74), (185, 133, 92)]
DIRT = specks(DIRT, [DIRT[0], DIRT[2], DIRT[4], DIRT[5], (125, 125, 125)])
COBBLE = [(90, 90, 90), (106, 106, 106), (122, 122, 122), (139, 139, 139), (156, 156, 156), (178, 178, 178)]
BONE = [(191, 186, 161), (208, 205, 181), (224, 221, 200), (237, 234, 217), (248, 245, 232), (255, 255, 253)]
BLACKSTONE = [(22, 15, 19), (29, 23, 26), (37, 30, 34), (44, 38, 43), (54, 48, 54), (67, 60, 64)]
# The village: one post of acacia, a little lighter at the head.
ACACIA = [(136, 71, 46), (156, 82, 54), (173, 92, 59), (190, 102, 65), (208, 111, 72), (221, 126, 88)]
FACE = [(152, 82, 54), (171, 94, 63), (189, 105, 70), (204, 117, 76), (221, 129, 87), (234, 145, 105)]
NOSE = [(172, 97, 65), (190, 110, 75), (208, 122, 83), (223, 137, 92), (239, 152, 105), (251, 169, 125)]
OAK = [(138, 109, 62), (157, 125, 73), (175, 143, 84), (192, 157, 95), (208, 172, 108), (227, 189, 122)]
SPRUCE = [(89, 66, 36), (101, 78, 43), (114, 90, 51), (127, 100, 59), (140, 113, 69), (154, 127, 80)]
DARK_OAK = [(48, 38, 23), (61, 46, 28), (71, 56, 35), (82, 65, 42), (93, 77, 50), (107, 90, 63)]
PALE_OAK = [(220, 204, 202), (235, 220, 217), (252, 238, 235), (255, 254, 252), (255, 255, 255), (255, 255, 255)]
ICE = [(116, 156, 236), (126, 166, 243), (137, 177, 249), (149, 188, 254), (165, 199, 255), (190, 214, 255)]

# A hay bale: six tones of straw (the last one again for what is lighter still), then its red twine.
HAY = [(127, 101, 28), (136, 113, 27), (157, 129, 33), (175, 151, 44), (186, 160, 43), (198, 173, 60)]
HAY += [HAY[5]] * 3 + [(165, 73, 44)]
LEAVES = [(0, 158, 0), (56, 134, 58), (74, 152, 76), (80, 200, 62), (96, 206, 80), (118, 214, 104), (134, 214, 122),
          (162, 210, 154), (206, 218, 202)]
SKULL = [(121, 119, 119), (142, 141, 142), (166, 166, 166), (188, 188, 188), (205, 204, 204), (222, 222, 222)]

MATERIALS = {
    "stone": {"grain": grain.stone, "body": STONE, "dark": (54, 54, 57)},
    "sandstone": {"grain": grain.sandstone, "body": SAND},
    "smooth_stone": {"grain": grain.smooth, "body": SMOOTH},
    "smooth_sandstone": {"grain": grain.smooth, "body": SMOOTH_SAND},
    "terracotta": {"grain": grain.terracotta, "body": CLAY},
    "copper": {"grain": grain.copper, "body": COPPER},
    "oxidized_copper": {"grain": grain.oxidized, "body": OXIDIZED},
    "iron": {"grain": grain.iron, "body": IRON, "strip": "ice"},
    # glow: how much the whole idol glows (`light_emission`)
    "diamond": {"grain": grain.facets, "body": DIAMOND, "glow": 7},
    "calcite": {"grain": grain.calcite, "body": specks(CALCITE, [(160, 160, 156), (186, 188, 184), (205, 207, 203), (221, 222, 218), (238, 240, 237)]), "strip": "ice"},
    "deepslate": {"grain": grain.stone, "body": DEEPSLATE},
    "deepslate_tiles": {"grain": grain.tiles, "body": DEEP_TILES},
    "andesite": {"grain": grain.speckled, "body": ANDESITE},
    "dripstone": {"grain": grain.skin, "body": DRIPSTONE},
    "dirt": {"grain": grain.dirt, "body": DIRT, "tusk": [mix(c, (238, 178, 142), 0.5) for c in DIRT]},
    "gold": {"grain": grain.copper, "body": [GOLD[1], GOLD[2], GOLD[3], GOLD[5], GOLD[6], GOLD[7]]},
    # on the dark block the nostrils are lighter than it
    "obsidian": {"grain": grain.stone, "body": OBSIDIAN, "dark": (128, 98, 176)},
    # a cow of earth with patches of stone
    "cow": {"grain": grain.stone, "body": STONE, "tusk": STONE, "parts": {"base": "dirt", "foot_lip": "dirt"}},
    # a sheep of polished diorite with a dark face
    "sheep": {"grain": grain.polished, "body": specks(CALCITE, [(112, 115, 113), (140, 142, 141), (172, 175, 173), (201, 202, 201), (230, 227, 230)]),
              "parts": {"muzzle": "deepslate"}},
    "marble": {"grain": grain.veins, "body": specks(MARBLE, [(150, 152, 150), (184, 185, 181), (213, 215, 210), (236, 237, 232), (248, 249, 247)])},
    "nether_bricks": {"grain": grain.bricks, "body": BRICK, "parts": {"tusk": "gold"}},
    "mud_bricks": {"grain": grain.bricks, "body": MUD_BRICKS, "tusk": MUD_LIGHT},
    "blackstone": {"grain": grain.stone, "body": BLACKSTONE, "parts": {"tusk": "gold"}},
    "purpur": {"grain": grain.purpur, "body": PURPUR},
    "cobblestone": {"grain": grain.cobble, "body": COBBLE},
    "bone": {"grain": grain.bone, "body": BONE, "dark": (30, 28, 30)},
    "acacia": {"grain": grain.carved, "body": ACACIA, "head": FACE, "nose": NOSE},
    "oak": {"grain": grain.carved, "body": OAK},
    "spruce": {"grain": grain.carved, "body": SPRUCE},
    "dark_oak": {"grain": grain.carved, "body": DARK_OAK},
    "pale_oak": {"grain": grain.carved, "body": PALE_OAK, "strip": "ice"},
    "packed_ice": {"grain": grain.stone, "body": ICE},
    # parts: the parts that are of another material
    "straw": {"grain": grain.hay, "body": HAY, "parts": {"base": "oak"}},
    # the mobs' own looks, for above the line (turn.py)
    "creeper": {"grain": grain.leaves, "body": LEAVES},
    "skeleton": {"grain": grain.skin, "body": SKULL},
}


def shade(tones, factor, more=0):
    return [tuple(max(0, min(255, round(v * factor + more))) for v in c) for c in tones]


# How much further apart the tones of each part get. A hat has the grain of the head, one tone lighter.
ROUGH = {"head": 1.4, "body": 1.4, "nose": 2.0, "hat": 1.4, "patch": 1.6, "tusk": 1.8}


def rough(tones, much):
    """Six tones further apart, with the same middle: at the size of an idol the grain of a block is hardly seen otherwise."""
    if len(tones) != 6:
        return tones
    middle = [(a + b) / 2 for a, b in zip(tones[2], tones[4])]
    return [tuple(max(0, min(255, round(m + (v - m) * much))) for v, m in zip(c, middle)) for c in tones]


def lighter(tones):
    """Six tones one step lighter: each one is the next, and the last one goes on as far again."""
    six = tones[:6]
    return six[1:] + [tuple(max(0, min(255, 2 * a - b)) for a, b in zip(six[5], six[4]))]


def of(name):
    """The material with its defaults: what is not the material's own tone is a darker or a lighter one, as if it were
    carved or burnt into it."""
    given = MATERIALS[name]
    head = given.get("head", given["body"])
    hair = shade(head, 0.62)[0]
    # a hat (the villagers', the witch's) of wood is one tone lighter than its material: a small step, not a jump; of any
    # other material it is in the material's own tones (the owner, 2026-12-06)
    hat = lighter(head) if given["grain"] is grain.carved else head
    tusk = [mix(c, (255, 255, 255), 0.4) for c in head] if sum(given["body"][3]) > 280 else shade(head, 1.6, 12)
    out = {"head": head, "nose": [mix(c, (255, 255, 255), 0.12) for c in head], "hat": hat,
            "patch": [mix(c, hair, 0.85) for c in head], "strap": shade(head, 0.8)[0], "hair": hair,
            "white": mix(head[5], (255, 255, 255), 0.3), "tusk": tusk, "dark": shade(head, 0.42)[0], **given}
    if given["grain"] not in grain.METAL:
        pale = sum(given["body"][3]) > 280
        out.update({key: rough(out[key], much if pale else min(much, 1.5)) for key, much in ROUGH.items()})
    return out
