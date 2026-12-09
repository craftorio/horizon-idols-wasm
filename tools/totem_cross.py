"""The totem's cross (pocket.py): an upright stick and an arm across it, as thin as two of the head's pixels.

The owner (0.3.4): one pixel of the cross is as big as one pixel of the shrunk head, with square pixels; 0.3.5: the
cross is four of the head's pixels thick and shows four whole pixels across (two were far too thin; the owner chose
four from 2, 3 and 4 side by side). A bar longer than its strip of texture is
cut into pieces, and each piece shows the strip again.
"""
import os
import statistics

# the top of the stick, where the head's neck sits; the middle of the arm (the height of the old arm, 6 to 7.5)
TOP = 10
ARM_MID = 6.75
# pixels of texture across a bar
ACROSS = int(os.environ.get("TOTEM_ACROSS", "4"))  # TOTEM_ACROSS=2 or 3: to compare
# the unbound totem has no head: its block shows 2 pixels of texture a model pixel (block.png is 32 px)
UNBOUND = 0.5
# the strips on a texture: the first column of each long face (4 columns) and where the ends are (ACROSS
# square); the arm shows the stick's strips. cross.png: the grain in its top WOOD_ROWS rows, the two cut ends below.
WOOD_ROWS = 12
WOOD = {"stick": {"north": 0, "south": 4, "east": 8, "west": 12}, "arm": {"north": 0, "south": 4, "up": 8, "down": 12},
        "stick_ends": ((4, 12), (0, 12)), "arm_ends": ((4, 12), (0, 12))}
BODY = {"stick": {"north": 0, "south": 4, "east": 8, "west": 12}, "arm": {"north": 8, "south": 12, "up": 0, "down": 4},
        "stick_ends": ((4, 6), (0, 6)), "arm_ends": ((12, 6), (8, 6))}


def density(elements, width):
    """Model pixels a pixel of texture on the head: the middle of its front faces. width(key): a texture's width."""
    sizes = []
    for e in elements:
        face = e["faces"].get("north")
        if face is None:
            continue
        texels = abs(face["uv"][2] - face["uv"][0]) * width(face["texture"].lstrip("#")) / 16
        if texels > 0:
            sizes.append((e["to"][0] - e["from"][0]) / texels)
    return round(statistics.median(sizes), 4)


def region(uv, columns, rows):
    """uv(col, row, w, h) in 16ths, for a region `uv` of a texture read as columns x rows pixels."""
    u, v = uv[0], uv[1]
    k, kv = (uv[2] - uv[0]) / columns, (uv[3] - uv[1]) / rows

    def part(col, row, w, h):
        return [round(u + col * k, 4), round(v + row * kv, 4), round(u + (col + w) * k, 4), round(v + (row + h) * kv, 4)]
    return part


def bar(name, axis, span, d, part, rows, sides, ends, texture):
    """A bar along `axis` ("y": the stick, "x": the arm) from span[0] to span[1], ACROSS pixels of `d` model px thick;
    pieces of at most `rows` pixels long. sides: {face: column}; ends: ((col, row) of the low end, of the high end)."""
    half = ACROSS * d / 2
    low_face, high_face = ("down", "up") if axis == "y" else ("west", "east")
    out, a, i = [], span[0], 0
    while a < span[1] - 1e-6:
        b = min(span[1], round(a + rows * d, 4))
        if axis == "y":
            frm, to = [8 - half, a, 8 - half], [8 + half, b, 8 + half]
        else:
            frm, to = [a, ARM_MID - half, 8 - half], [b, ARM_MID + half, 8 + half]
        faces = {face: {"uv": part(col, 0, ACROSS, (b - a) / d), "texture": texture} for face, col in sides.items()}
        if axis == "x":
            for face in faces.values():
                face["rotation"] = 90
        if i == 0:
            faces[low_face] = {"uv": part(*ends[0], ACROSS, ACROSS), "texture": texture}
        if b >= span[1] - 1e-6:
            faces[high_face] = {"uv": part(*ends[1], ACROSS, ACROSS), "texture": texture}
        out.append({"name": f"{name}_{i}", "from": [round(x, 4) for x in frm], "to": [round(x, 4) for x in to],
                    "faces": faces})
        a, i = b, i + 1
    return out


def cross(arm, d, part, rows, strips, texture):
    """The stick from 0 to TOP and an arm `arm` px long across it, `d` model px a pixel of texture."""
    return (bar("stick", "y", (0, TOP), d, part, rows, strips["stick"], strips["stick_ends"], texture)
            + bar("arm", "x", (8 - arm / 2, 8 + arm / 2), d, part, rows, strips["arm"], strips["arm_ends"], texture))


def wooden(arm, d):
    """The cross of wood (cross.png, 16 x 16 px): the unbound totem's and the straw look's."""
    return cross(arm, d, region([0, 0, 16, 16], 16, 16), WOOD_ROWS, WOOD, "#cross")


def of_body(uv, arm, d, texture, rows=10):
    """The cross of a look's body: the region `uv` read as 16 x `rows` px (the idol's pillars side by side, 16 x 10;
    soul sand is 16 x 16)."""
    return cross(arm, d, region(uv, 16, rows), rows, BODY, texture)
