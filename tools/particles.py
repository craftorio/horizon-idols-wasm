"""The particles of the looks: small sprites and how they move, without code. `particle` in a look's row names one."""
from PIL import Image

M = "craftorio_idols"
# Each: its inks, its sprites (5 pixels wide and high), and its motion. Lengths are blocks, times are ticks.
PARTICLES = {
    "milk": ({"a": (255, 252, 244), "b": (236, 222, 196)}, ["..a../..a../.aaa./.aab./..b..", "...../..a../..a../..b../....."],
             {"gravity": 0.28, "lifetime": 26, "size": [0.07, 0.05], "velocity_jitter": [0.004, 0.0, 0.004]}),
    "straw": ({"a": (216, 197, 68), "b": (171, 146, 37)}, ["a..../.a.../..b../...b./....b", "...../...../aabbb/...../....."],
              {"gravity": 0.02, "lifetime": 34, "size": [0.08, 0.08], "velocity": [0.0, 0.012, 0.0], "velocity_jitter": [0.014, 0.004, 0.014]}),
    "spark": ({"a": (206, 255, 150), "b": (92, 214, 62)}, ["...../..b../.bab./..b../.....", "...../...../..a../...../....."],
              {"gravity": -0.02, "lifetime": 24, "size": [0.07, 0.03], "velocity_jitter": [0.012, 0.012, 0.012]}),
    "wisp": ({"a": (214, 238, 255), "b": (140, 190, 236)}, ["..b../.ba../.bab./..ab./..b..", "...../..b../..ab./.ba../..b.."],
             {"gravity": -0.015, "lifetime": 46, "size": [0.08, 0.11], "alpha": [0.75, 0.0], "velocity_jitter": [0.006, 0.0, 0.006]}),
    "orb": ({"a": (240, 255, 150), "b": (150, 226, 36)}, [".bbb./baaab/baaab/baaab/.bbb.", "...../.bb../baab./baab./.bb.."],
            {"gravity": -0.02, "lifetime": 40, "size": [0.06, 0.03], "velocity_jitter": [0.006, 0.004, 0.006]}),
    "snow": ({"a": (255, 255, 255), "b": (214, 232, 246)}, ["..b../b.a.b/..a../b.a.b/..b..", "...../..b../.bab./..b../....."],
             {"gravity": 0.02, "lifetime": 36, "size": [0.12, 0.05], "velocity_jitter": [0.01, 0.002, 0.01]}),
    "joy": ({"a": (0, 230, 150), "b": (0, 201, 77), "c": (0, 150, 17)}, ["..c../..b../cbabc/..b../..c.."],
            {"gravity": 0.0, "lifetime": 34, "size": [0.084, 0.084], "velocity_jitter": [0.004, 0.004, 0.004]}),
    "gold": ({"a": (255, 253, 144), "b": (250, 189, 35)}, ["...../..b../.bab./..b../.....", "...../..b../..a../...../....."],
             {"gravity": -0.012, "lifetime": 40, "size": [0.07, 0.04], "velocity_jitter": [0.006, 0.002, 0.006]}),
    "ember": ({"a": (255, 214, 110), "b": (240, 104, 28)}, ["...../..b../..ab./...../.....", "...../...../..b../...../....."],
              {"gravity": -0.03, "lifetime": 34, "size": [0.07, 0.03], "velocity_jitter": [0.01, 0.006, 0.01]}),
    "leaf": ({"a": (122, 182, 78), "b": (84, 140, 50)}, ["...b./..aab/.aab./bab../.b...", "...../.bbb./baaab/.bbb./....."],
             {"gravity": 0.012, "friction": 0.94, "lifetime": 56, "size": [0.07, 0.07], "velocity_jitter": [0.014, 0.0, 0.014]}),
    "sand": ({"a": (238, 225, 174), "b": (205, 184, 126)}, ["...../..a../...b./...../.....", "...../...../.b.../...../....."],
             {"gravity": 0.12, "lifetime": 30, "size": [0.08, 0.08], "velocity_jitter": [0.012, 0.0, 0.012]}),
    "petal": ({"a": (236, 48, 40), "b": (166, 20, 22)}, ["...../.aa../.aab./..b../.....", "...../..a../.ab../...../....."],
              {"gravity": 0.025, "lifetime": 40, "size": [0.08, 0.08], "velocity_jitter": [0.014, 0.002, 0.014]}),
}


def files():
    """{relative path: JSON value}, and {relative path: image}."""
    out, pictures = {}, {}
    for name, (inks, sprites, motion) in PARTICLES.items():
        out[f"assets/{M}/particles/{name}.json"] = {
            "textures": [f"{M}:{name}_{n}" for n in range(len(sprites))],
            "horizon:behaviour": {"animation": "random", "friction": 0.96, **motion}}
        for n, rows in enumerate(sprites):
            image = Image.new("RGBA", (8, 8), (0, 0, 0, 0))
            for y, row in enumerate(rows.split("/")):
                for x, ink in enumerate(row):
                    if ink != ".":
                        image.putpixel((x + 1, y + 1), (*inks[ink], 255))
            pictures[f"assets/{M}/textures/particle/{name}_{n}.png"] = image
    return out, pictures
