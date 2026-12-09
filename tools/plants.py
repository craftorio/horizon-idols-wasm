"""The plants on an idol (moss.py, grass.py) take the colour of the biome, as vanilla's grass block does.

A texture with plants is two pictures: the stone, as the idol is without plants, and an overlay of the same size with
only the plants, in grey (alpha 0 or 255, so that the game draws it as cutout). The model has a copy of each element
with plants: the same box, only its faces with plants, the overlay texture and a `tintindex`. The game multiplies the
grey by the colour of that index, which src/lib.rs registers for the idol block: 0 is the biome's grass colour (moss
and grass), 1 its foliage colour (vines). An item and an icon have no biome: they take the colours of the plains.
"""
from PIL import Image

import geometry
import grass
import moss

TEXTURES = moss.TEXTURES
# The kinds of plants: what draws them, and their tint index.
GROW = {"moss": moss.grow, "grass": grass.cover, "vines": grass.vines}
INDEX = {"moss": 0, "grass": 0, "vines": 1}
# The grass colour (index 0) and the foliage colour (index 1) of the plains, as vanilla's colour maps give them.
PLAINS = {0: (145, 189, 89), 1: (119, 171, 47)}
# The item's tints (vanilla's item model `tints`): the grass colour of the plains, as the game works it out for
# vanilla's grass item, and the foliage colour of the plains (vanilla has no item tint for foliage).
ITEM_TINTS = [{"type": "minecraft:grass", "temperature": 0.8, "downfall": 0.4},
              {"type": "minecraft:constant", "value": 0x77AB2F}]
# The ending of the overlay's file and of the copies' names.
SUFFIX = "_plants"


def key(tex):
    """The model's texture key of the overlay of tex."""
    return "plants_" + tex


def kind(row):
    """The plants of a row of the looks: "moss", "grass", "vines" or None."""
    if "moss" in row:
        return "moss"
    return "grass" if row.get("grass") else "vines" if row.get("vines") else None


def pixels(plant, elements, places, tex, covered=()):
    """{(x, y): grey} of the plants on the texture, without the pixels that the mob's own look covers (turn.py)."""
    return {p: grey for p, grey in GROW[plant](elements, places, tex).items() if p not in covered}


def overlay(side, found):
    """The overlay picture: the plants in grey, all else transparent."""
    image = Image.new("RGBA", (side, side), (0, 0, 0, 0))
    for p, grey in found.items():
        image.putpixel(p, (grey, grey, grey, 255))
    return image


def tint(grey, colour):
    """A grey level multiplied by a colour, as the game does."""
    return tuple(round(grey * c / 255) for c in colour)


def tinted(stone, plants, colour):
    """The stone picture with the overlay on it, in the colour."""
    out = stone.copy()
    for y in range(plants.height):
        for x in range(plants.width):
            grey, _, _, alpha = plants.getpixel((x, y))
            if alpha:
                out.putpixel((x, y), (*tint(grey, colour), 255))
    return out


def add(places, sides, textures, folder):
    """The overlays' entries beside those of their textures: the places of the copies, their sides and their ids."""
    for tex in TEXTURES:
        if tex in textures:
            places[key(tex)] = {(name + SUFFIX, face): rect for (name, face), rect in places[tex].items()}
            sides[key(tex)] = sides[tex]
            textures[key(tex)] = f"{folder}/{tex}{SUFFIX}"


def faces_with_plants(e, places, found):
    """The faces of the element that show at least one plant pixel."""
    shown = []
    for face in geometry.faces(e):
        left, top, w, h = places[e["tex"]][(e["name"], face)]
        if any((x, y) in found for x in range(left, left + w) for y in range(top, top + h)):
            shown.append(face)
    return shown


def copies(elements, places, found, index):
    """The copies of the elements with plants. found: {tex: {(x, y): grey}}. A copy keeps the box, the light and the
    cullfaces of its element, so the plants glow as the stone under them; it has only the faces with plants."""
    out = []
    for e in elements:
        if e["tex"] not in found:
            continue
        shown = faces_with_plants(e, places, found[e["tex"]])
        if shown:
            skip = set(geometry.FACES) - set(shown)
            out.append(dict(e, name=e["name"] + SUFFIX, tex=key(e["tex"]), skip=skip, tint=index))
    return out


def found_in(pictures, textures):
    """{tex: the pixels of its overlay that have plants}, from the drawn pictures."""
    out = {}
    for tex in TEXTURES:
        if textures.get(key(tex)) in pictures:
            plants = pictures[textures[key(tex)]]
            out[tex] = {(x, y) for y in range(plants.height) for x in range(plants.width) if plants.getpixel((x, y))[3]}
    return out


def in_colours(pictures, textures, colour):
    """The pictures with the plants on the stone, in the colour: for the icons and the previews."""
    out = dict(pictures)
    for tex in TEXTURES:
        if textures.get(key(tex)) in pictures:
            out[textures[tex]] = tinted(pictures[textures[tex]], pictures[textures[key(tex)]], colour)
    return out


def in_plains(pictures, textures, plant):
    """The pictures with the plants of the kind in the colour of the plains."""
    return in_colours(pictures, textures, PLAINS[INDEX[plant]]) if plant else pictures
