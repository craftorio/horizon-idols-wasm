"""Minecraft model elements of an idol: boxes, their texture places, the split into two cells, the models and
the outline. The shapes themselves are in variants.py. Model units are pixels: 16 to a block. The front of the model
looks north (small z).
"""
import math

# Faces as Minecraft names them. A face's picture is drawn as one sees it from outside, top up.
FACES = ["north", "south", "east", "west", "up", "down"]


def box(name, frm, to, tex, paint, skip=(), glow=False, cull=None, outline="self"):
    """One element. tex: the texture it uses ('body', 'head', 'core', 'eye'). paint: how its faces are drawn
    (paint.py). skip: faces that are always hidden. glow: full light, no shade. cull: {face: direction}.
    outline: its box in the block's outline ("self"), another box (from, to), or None."""
    return {
        "outline": (list(frm), list(to)) if outline == "self" else outline,
        "name": name,
        "from": list(frm),
        "to": list(to),
        "tex": tex,
        "paint": paint,
        "skip": set(skip),
        "glow": glow,
        "cull": dict(cull or {}),
    }


def size(element, face):
    """The face's size in texels (width, height), as one sees it."""
    (x0, y0, z0), (x1, y1, z1) = element["from"], element["to"]
    dx, dy, dz = x1 - x0, y1 - y0, z1 - z0
    w, h = {"north": (dx, dy), "south": (dx, dy), "east": (dz, dy), "west": (dz, dy),
            "up": (dx, dz), "down": (dx, dz)}[face]
    return max(1, math.ceil(w - 1e-6)), max(1, math.ceil(h - 1e-6))


def square(name, width, y0, y1, tex, paint, **kw):
    """A box of the given width, centred on the block."""
    a, b = 8 - width / 2, 8 + width / 2
    return box(name, [a, y0, a], [b, y1, b], tex, paint, **kw)


# For each face: the axis it is across, and whether it lies on the element's high side.
PLANES = {"west": (0, False), "east": (0, True), "down": (1, False), "up": (1, True), "north": (2, False),
          "south": (2, True)}


def covers(other, e, face):
    """Whether other lies on the plane of e's face and covers all of it (so the face can never be seen)."""
    axis, high = PLANES[face]
    plane = e["to"][axis] if high else e["from"][axis]
    if abs((other["from"][axis] if high else other["to"][axis]) - plane) > 1e-6:
        return False
    return all(other["from"][a] <= e["from"][a] + 1e-6 and other["to"][a] >= e["to"][a] - 1e-6
               for a in range(3) if a != axis)


def hide_covered(elements):
    """Each element's skip: the faces that another element covers fully. Any other face is drawn, so no gap shows
    where the widths change (a narrow neck on a wider shaft leaves the shaft's top ring to be drawn)."""
    for e in elements:
        e["skip"] = {f for f in FACES if any(o is not e and covers(o, e, f) for o in elements)}
    return elements


def faces(element):
    return [f for f in FACES if f not in element["skip"]]


def pack(elements, tex, width):
    """Shelf packing of the faces that use the texture tex. Returns {(element name, face): (x, y, w, h)} in texels
    and the texture's side (a square, a power of two, at least width)."""
    rects = [(e["name"], f, *size(e, f)) for e in elements if e["tex"] == tex for f in faces(e)]
    rects.sort(key=lambda r: (-r[3], -r[2], r[0], r[1]))
    places, x, y, shelf = {}, 0, 0, 0
    for name, face, w, h in rects:
        if x + w > width:
            x, y, shelf = 0, y + shelf, 0
        places[(name, face)] = (x, y, w, h)
        x, shelf = x + w, max(shelf, h)
    side = width
    while side < y + shelf:
        side *= 2
    return places, side


def split(element, cut):
    """The parts of an element below and above the height cut: (lower or None, upper or None). Each part keeps a 'rows'
    share of the side faces: (first row, rows) of the picture."""
    y0, y1 = element["from"][1], element["to"][1]
    h = y1 - y0
    if y1 <= cut:
        return dict(element, rows=(0.0, 1.0)), None
    if y0 >= cut:
        return None, dict(element, rows=(0.0, 1.0))
    share = (y1 - cut) / h  # the top rows of the picture belong to the upper part
    low = dict(element, rows=(share, 1.0 - share), skip=element["skip"] | {"up"})
    low["to"] = [element["to"][0], cut, element["to"][2]]
    up = dict(element, rows=(0.0, share), skip=element["skip"] | {"down"})
    up["from"] = [element["from"][0], cut, element["from"][2]]
    return low, up


def quads(elements, places, sides):
    """The faces of boxes as quads for the mod's model loader: corners in blocks, counter-clockwise from outside."""
    out = []
    for e in elements:
        first, share = e.get("rows", (0.0, 1.0))
        for f in faces(e):
            x, y, w, h = places[e["tex"]][(e["name"], f)]
            top, rows = (y, h) if f in ("up", "down") else (y + h * first, h * share)
            left, right, high, low = (v / sides[e["tex"]] for v in (x, x + w, top, top + rows))
            tl, tr, bl = corners(e, f)
            br = [tr[i] + bl[i] - tl[i] for i in range(3)]
            out.append({"texture": e["tex"],
                        "positions": [[num(v / 16) for v in p] for p in (bl, br, tr, tl)],
                        "uvs": [[num(left), num(low)], [num(right), num(low)], [num(right), num(high)],
                                [num(left), num(high)]]})
    return out


def corners(e, face):
    """Three corners of the face as one sees it from outside: top-left, top-right, bottom-left."""
    (x0, y0, z0), (x1, y1, z1) = e["from"], e["to"]
    return {
        "north": [(x1, y1, z0), (x0, y1, z0), (x1, y0, z0)],
        "south": [(x0, y1, z1), (x1, y1, z1), (x0, y0, z1)],
        "east": [(x1, y1, z1), (x1, y1, z0), (x1, y0, z1)],
        "west": [(x0, y1, z0), (x0, y1, z1), (x0, y0, z0)],
        "up": [(x0, y1, z0), (x1, y1, z0), (x0, y1, z1)],
        "down": [(x0, y0, z1), (x1, y0, z1), (x0, y0, z0)],
    }[face]


def num(v):
    """A number as JSON writes it: whole numbers without '.0', the rest with at most 4 places."""
    v = round(v, 4)
    return int(v) if v == int(v) else v


def model(elements, places, sides, textures, particle):
    """A block model. places: {tex: {(name, face): rect}}; sides: {tex: texture side in texels}; textures:
    {tex: texture id}."""
    out = []
    for e in elements:
        first, share = e.get("rows", (0.0, 1.0))
        face_json = {}
        for f in faces(e):
            x, y, w, h = places[e["tex"]][(e["name"], f)]
            unit = 16 / sides[e["tex"]]
            if f in ("up", "down"):
                top, rows = y, h
            else:
                top, rows = y + h * first, h * share
            face = {"uv": [num(x * unit), num(top * unit), num((x + w) * unit), num((top + rows) * unit)],
                    "texture": "#" + e["tex"]}
            if f in e["cull"]:
                face["cullface"] = e["cull"][f]
            if e.get("tint") is not None:
                face["tintindex"] = e["tint"]
            face_json[f] = face
        element = {"name": e["name"], "from": [num(v) for v in e["from"]], "to": [num(v) for v in e["to"]],
                   "faces": face_json}
        if e["glow"]:
            element["shade_direction_override"] = "up"  # 26.3 has no `shade`: the side that is not shaded
        if e["glow"] or e.get("light"):
            element["light_emission"] = e.get("light", 15)
        out.append(element)
    used = sorted({e["tex"] for e in elements})
    tex = {t: textures[t] for t in used}
    tex["particle"] = particle
    return {"textures": tex, "elements": out}


def shapes(elements, cut_low, cut_high):
    """The outline boxes (block units) of the elements between two heights, moved down by cut_low."""
    boxes = []
    for e in elements:
        if e["outline"] is None:
            continue
        frm, to = e["outline"]
        y0, y1 = max(frm[1], cut_low), min(to[1], cut_high)
        if y1 <= y0:
            continue
        b = [frm[0], y0 - cut_low, frm[2], to[0], y1 - cut_low, to[2]]
        boxes.append([num(v / 16) for v in b])
    return boxes
