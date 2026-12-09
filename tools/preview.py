"""Preview PNGs of each idol without the game.

<block>-compare.png: the concept's "Stone" idol | our model from the front | 3/4 by day | 3/4 by night.
styles-compare.png: these rows of every style in one sheet.
charges.png: every style at the five steps of the charge, by night, and the icon of its head.
biomes.png: the looks with plants in the colours of seven biomes (plants.py), by day.
<block>-preview.png: our model from its four sides by day and by night, and its textures.

Usage: python3 -I tools/preview.py <folder>
"""
import os
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import charge  # noqa: E402
import geometry  # noqa: E402
import icons  # noqa: E402
import idols  # noqa: E402
import plants  # noqa: E402
import render  # noqa: E402

BG = (34, 38, 46, 255)
TEXT = (220, 220, 220, 255)
# Each style's idol on art-source/concept.png, all crops of one size. The concept's Nether idol has a ghast head: ours
# takes only its body, and the piglin boxes of art-source are drawn beside it.
CONCEPT = {"plains": (455, 66, 570, 292), "desert": (880, 66, 995, 292), "nether": (880, 328, 995, 554),
           "end": (670, 328, 785, 554), "village": (1405, 328, 1520, 554)}
SOURCE = {"nether_piglin"}
# The grass and the foliage colour of the biomes of the sheet, as vanilla gives them (its colour maps, and the colours
# that a biome sets itself; the swamp's grass has two, this is the warmer one).
BIOMES = {"plains": ((145, 189, 89), (119, 171, 47)), "swamp": ((106, 112, 57), (106, 112, 57)),
          "savanna": ((191, 183, 85), (174, 164, 42)), "jungle": ((89, 201, 60), (48, 187, 11)),
          "snowy plains": ((128, 180, 151), (96, 161, 123)), "badlands": ((144, 129, 77), (158, 129, 77)),
          "pale garden": ((119, 130, 114), (135, 141, 118))}


def panel(image, height):
    """The image scaled to the height (nearest pixels), on the background."""
    w = round(image.width * height / image.height)
    out = Image.new("RGBA", (w, height), BG)
    out.alpha_composite(image.resize((w, height), Image.NEAREST).convert("RGBA"))
    return out


def row(images, labels, gap=24):
    width = sum(i.width for i in images) + gap * (len(images) + 1)
    height = max(i.height for i in images) + 2 * gap + 16
    out = Image.new("RGBA", (width, height), BG)
    draw = ImageDraw.Draw(out)
    x = gap
    for image, label in zip(images, labels):
        out.alpha_composite(image, (x, gap + 16))
        draw.text((x, gap - 4), label, fill=TEXT)
        x += image.width + gap
    return out


def column(rows):
    """Rows under each other in one sheet."""
    sheet = Image.new("RGBA", (max(r.width for r in rows), sum(r.height for r in rows)), BG)
    for i, r in enumerate(rows):
        sheet.alpha_composite(r, (0, sum(x.height for x in rows[:i])))
    return sheet


def model(idol, biome="plains"):
    """The parts of the idol to draw, with its plants in the colours of the biome."""
    elements, places, sides, textures = idols.build(idol)
    pictures = idols.images(idol, elements, places, sides, textures)
    plant = idols.PLANTS.get(idol[2])
    if plant:
        pictures = plants.in_colours(pictures, textures, BIOMES[biome][plants.INDEX[plant]])
    height = max(e["to"][1] for e in elements)
    return elements, places, pictures, textures, height


def source(head):
    """The boxes of art-source/models/heads/<head>.json as they are, in plain grey, in 3/4 view."""
    elements = [geometry.box(b["name"], b["from"], b["to"], "src", "src")
                for b in idols.art(f"models/heads/{head}.json")["elements"]]
    places, side = geometry.pack(elements, "src", 64)
    pictures = {"src": Image.new("RGBA", (side, side), (190, 150, 130, 255))}
    return render.draw(elements, {"src": places}, pictures, {"src": "src"}, render.Camera(35, 25), False, 32)


def compare(idol, concept):
    elements, places, pictures, textures, height = model(idol)
    shots = [(0, 10, False, "front"), (35, 25, False, "3/4 day"), (35, 25, True, "3/4 night")]
    images = [render.draw(elements, places, pictures, textures, render.Camera(y, p), n, 32) for y, p, n, _ in shots]
    tall = images[0].height
    labels = [f"{idol[0]}: {label}" for *_, label in shots]
    if idols.COLOURS[idol[2]] in CONCEPT:
        images.insert(0, concept.crop(CONCEPT[idols.COLOURS[idol[2]]]))
        labels.insert(0, f"concept: {idol[2]}")
    if idol[1] in SOURCE:
        images.insert(1, source(idol[1]))
        labels.insert(1, f"source boxes: {idol[1]}")
    return row([panel(i, tall) for i in images], labels)


def sides(idol):
    elements, places, pictures, textures, _ = model(idol)
    views = []
    for night in (False, True):
        for yaw in (0, 90, 180, 270):
            views.append(render.draw(elements, places, pictures, textures, render.Camera(yaw, 5), night, 32))
    labels = [f"{'night' if i >= 4 else 'day'} {['front', 'east', 'back', 'west'][i % 4]}" for i in range(8)]
    top = row([panel(v, v.height) for v in views[:4]], labels[:4])
    bottom = row([panel(v, v.height) for v in views[4:]], labels[4:])
    atlas = [p.resize((p.width * 6, p.height * 6), Image.NEAREST) for p in pictures.values()]
    tex = row([panel(a, a.height) for a in atlas], list(pictures))
    out = Image.new("RGBA", (max(top.width, tex.width), top.height * 2 + tex.height), BG)
    for i, part in enumerate((top, bottom)):
        out.alpha_composite(part, (0, i * top.height))
    out.alpha_composite(tex, (0, 2 * top.height))
    return out


def charges(idol):
    """The idol from the front at each step, by night, and its icon."""
    elements, places, pictures, textures, _ = model(idol)
    views = []
    for step in range(len(charge.STEPS)):
        tex = dict(textures, core=textures["core"] + charge.suffix(step))
        views.append(render.draw(charge.at(elements, step), places, pictures, tex, render.Camera(25, 10), True, 32))
    views.append(icons.head(elements, places, pictures, textures).resize((256, 256), Image.NEAREST))
    return row([panel(v, v.height // 2) for v in views], [f"{idol[0]} {s}" for s in charge.STEPS] + ["icon"])


def biomes():
    """The looks with plants (rows) in the colours of each biome (columns), 3/4 by day."""
    rows = []
    for idol in (i for i in idols.IDOLS if i[2] in idols.PLANTS):
        views = []
        for biome in BIOMES:
            elements, places, pictures, textures, _ = model(idol, biome)
            views.append(render.draw(elements, places, pictures, textures, render.Camera(35, 25), False, 32))
        rows.append(row([panel(v, v.height // 2) for v in views], [f"{idol[2]}: {b}" for b in BIOMES]))
    return column(rows)


def main(argv):
    if not argv:
        print(__doc__)
        return 2
    os.makedirs(argv[0], exist_ok=True)
    concept = Image.open(os.path.join(idols.ART, "concept.png")).convert("RGBA")
    rows = [compare(idol, concept) for idol in idols.IDOLS]
    column(rows).save(os.path.join(argv[0], "styles-compare.png"))
    column([charges(idol) for idol in idols.IDOLS]).save(os.path.join(argv[0], "charges.png"))
    biomes().save(os.path.join(argv[0], "biomes.png"))
    for idol, compared in zip(idols.IDOLS, rows):
        for name, image in (("compare", compared), ("preview", sides(idol))):
            path = os.path.join(argv[0], f"{idol[0]}-{name}.png")
            image.save(path)
            print(path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
