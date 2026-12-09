"""What is in the light strip. Lava is the usual one: it has the colour of the look's style (styles.py). The others have
colours of their own. A look has the one that its row names (`strip`), else its material's, else its style's.

light: the colour; deep: the edge; hot: the middle. moves: lava, blood and milk flow down; `sways` stays in its place, and
in `rises` small lights float up, and `glints` is solid, with a light that runs over it now and then.
"""
STRIPS = {
    "blood": {"light": (196, 14, 24), "deep": (112, 0, 12), "hot": (240, 58, 48)},
    "water": {"light": (52, 96, 196), "deep": (32, 62, 136), "hot": (84, 134, 222), "moves": "sways"},
    "milk": {"light": (240, 228, 206), "deep": (204, 178, 142), "hot": (255, 251, 242)},
    # the purple of the witch's eyes, with small lights that float up in it like a brew
    "potion": {"light": (176, 70, 255), "deep": (70, 14, 110), "hot": (226, 170, 255), "moves": "rises"},
    "ice": {"light": (164, 210, 250), "deep": (112, 164, 226), "hot": (218, 238, 255), "moves": "glints"},
    "emerald": {"light": (24, 208, 96), "deep": (14, 118, 50), "hot": (164, 250, 196), "moves": "glints"},
    "diamond": {"light": (76, 236, 230), "deep": (16, 182, 188), "hot": (190, 255, 246), "moves": "glints"},
    # the fox's: amber from vanilla's honey block, which flows down slowly
    "honey": {"light": (250, 186, 56), "deep": (200, 120, 10), "hot": (255, 228, 140)},
    # the frog's: vanilla's ochre froglight, a block that glows by itself and does not flow
    "froglight": {"light": (246, 214, 120), "deep": (200, 150, 70), "hot": (255, 248, 210), "moves": "sways"},
}
