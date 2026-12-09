"""The icon of a style in the menu's list: its head from the front, 16x16 pixels, read from the model's own textures
(so it follows the art)."""
from PIL import Image


def head(elements, places, pictures, textures):
    """The front of the idol's top 16 pixels: for each pixel the texel of the nearest north face."""
    top = max(e["to"][1] for e in elements)
    out = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for row in range(16):
        for col in range(16):
            x, y = 15.5 - col, top - row - 0.5  # one looks at the front from the north: east is on the left
            hits = [e for e in elements if e["from"][0] <= x < e["to"][0] and e["from"][1] <= y < e["to"][1]
                    and (e["name"], "north") in places[e["tex"]]]
            if not hits:
                continue
            e = min(hits, key=lambda h: h["from"][2])
            px, py, w, h = places[e["tex"]][(e["name"], "north")]
            u = min(w - 1, int((e["to"][0] - x) / (e["to"][0] - e["from"][0]) * w))
            v = min(h - 1, int((e["to"][1] - y) / (e["to"][1] - e["from"][1]) * h))
            out.putpixel((col, row), pictures[textures[e["tex"]]].getpixel((px + u, py + v)))
    return out


# The marks of the menu's list, 8x8 pixels: the energy of a jump, and the dimension of an idol in another one.
MARKS = {
    "energy": ["....kkk.", "...kyhk.", "..kyhk..", ".kyhhkk.", ".kkyyhk.", "..kyhk..", ".kyhk...", ".kkk...."],
    "dimension/overworld": ["kkkkkkkk", "kGgGggGk", "kgGgGgGk", "kbgbGbgk", "kbBbbBbk", "kBbbBbbk", "kbbBbbBk", "kkkkkkkk"],
    "dimension/the_nether": ["kkkkkkkk", "krRrrork", "kRrOorrk", "krroOrRk", "krRrrrrk", "korrRrok", "kOorrrRk", "kkkkkkkk"],
    "dimension/the_end": ["kkkkkkkk", "keEeeEek", "kEePeeEk", "keeEepek", "kePeeEek", "kEeeEeek", "keEpeePk", "kkkkkkkk"],
}
INKS = {"k": (24, 22, 26), "y": (240, 160, 28), "h": (255, 226, 110), "G": (112, 176, 70), "g": (92, 150, 56),
        "b": (122, 86, 58), "B": (148, 106, 74), "r": (112, 32, 32), "R": (84, 22, 24), "o": (214, 88, 24),
        "O": (255, 170, 50), "e": (222, 224, 166), "E": (238, 240, 190), "P": (176, 120, 190), "p": (200, 196, 140)}


def marks():
    """{name: image} of MARKS."""
    out = {}
    for name, rows in MARKS.items():
        out[name] = image = Image.new("RGBA", (8, 8), (0, 0, 0, 0))
        for y, row in enumerate(rows):
            for x, ink in enumerate(row):
                if ink != ".":
                    image.putpixel((x, y), (*INKS[ink], 255))
    return out
