"""An idol that turns into its mob: the material below, the mob's own look above (`above` in its row of the looks). The
line is a little below the middle of the light strip, with scattered pixels of both around it.
"""
import random

import moss

# From where to where (height in pixels) the pixels of both are mixed.
LINE = 7.5, 14.5


def above(elements, places, tex):
    """The pixels of the texture that show the mob's own look: {(x, y)}."""
    out = set()
    for e in elements:
        if e["tex"] != tex:
            continue
        for (name, face), (left, top, w, h) in places.items():
            if name != e["name"]:
                continue
            for y in range(h):
                for x in range(w):
                    px, py, pz = (e["from"][0] + x, e["from"][1], 0) if face == "down" else moss.point(e, face, x, y)
                    share = (py - LINE[0]) / (LINE[1] - LINE[0])
                    if share > random.Random(f"{face} {px} {py} {pz}").random() * 0.96 + 0.02:
                        out.add((left + x, top + y))
    return out


def mix(below, mob, pixels):
    """The picture `below` with the pixels of `mob` where the mob shows (`above`)."""
    out = below.copy()
    for p in pixels:
        out.putpixel(p, mob.getpixel(p))
    return out
