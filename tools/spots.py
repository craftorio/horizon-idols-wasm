"""An idol of two stones, as the spots of a cow: a second stone in large patches. On a head with a drawing (skins.py) the
letter D says where it is.
"""
import moss
import skins

# How big a patch is, in pixels, and how much of the idol is not in one.
SIZE, PLAIN = 4.4, 0.54


def mix(stone, other, elements, places, tex):
    """The picture `stone` with the patches of `other`."""
    out = stone.copy()
    for e in elements:
        if e["tex"] != tex or e.get("plain"):
            continue
        for (name, face), (left, top, w, h) in places.items():
            if name != e["name"] or face == "down":
                continue
            drawing = skins.DRAWINGS.get(e.get("skin"), {}).get(face)
            for y in range(h):
                for x in range(w):
                    px, py, pz = moss.point(e, face, x, y)
                    patch = drawing[y][x] == "D" if drawing else moss.noise((px + 3, py + 3, pz + 1), SIZE) > PLAIN
                    if patch:
                        out.putpixel((left + x, top + y), other.getpixel((left + x, top + y)))
    return out
