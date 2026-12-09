"""The charge of an idol: five steps. Only the light strip (the core) changes with them; step 4 is the look that the
owner approved.

LIGHT: the light of the lower cell at each step; the golden idols shine brighter (GOLDEN_LIGHT). GLOW: the least light
of the strip's faces (`light_emission`), None: the strip does not glow. DIM: how much the strip's colours fade into its own dark colour (at step 0 into the stone).
"""
import paint

STEPS = ["c0", "c1", "c2", "c3", "c4"]
LIGHT = [0, 3, 5, 7, 10]
GOLDEN_LIGHT = [0, 4, 7, 9, 12]
GLOW = [None, 12, 13, 14, 15]
DIM = [0.86, 0.42, 0.28, 0.14, 0.0]
DARK = (30, 29, 32)
# The eyes glow only when there is a charge (the owner, 2026-12-05): the least light of their faces, and how much the
# colours of dull eyes fade.
EYES = 14
DULL = 0.72
FULL = len(STEPS) - 1


def suffix(step):
    """The ending of the names of the files of a step: the full charge has none."""
    return "" if step == FULL else "_" + STEPS[step]


def at(elements, step):
    """The elements at a step: the core with its own glow and texture."""
    out = []
    for e in elements:
        e = dict(e)
        if e["tex"] == "core":
            e["glow"], e["light"] = GLOW[step] is not None, GLOW[step]
        if e["tex"] == "eye":
            e["glow"], e["light"] = step > 0, EYES if step > 0 else None
        if e.get("faint") and step == 0:
            e["light"] = None
        out.append(e)
    return out


def dull(image):
    """The eyes of an empty idol."""
    out = image.copy()
    for x in range(out.width):
        for y in range(out.height):
            *colour, alpha = out.getpixel((x, y))
            out.putpixel((x, y), (*paint.mix(colour, DARK, DULL), alpha))
    return out


def glow(palette, step):
    """The strip's colours at a step."""
    dark = DARK if GLOW[step] is None else paint.mix(palette[0], DARK, 0.4)
    return [paint.mix(c, dark, DIM[step]) for c in palette]
