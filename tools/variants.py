"""The proportions of an idol's body, the same for every look, built from boxes. The heads are in heads.py.

Sizes are whole pixels of the world (16 to a block), each part centred on x = z = 8; the front looks north (small z).

A variant: {base, step (optional), lip: (width, height), shaft: width, top: the shaft's top, strip: (y0, y1), neck,
collar: (width, height) or None}.
"""
import geometry
import heads
from geometry import box, square

VARIANTS = {
    # The owner's choice (2026-12-05): whole pixels of the world. A base of two tall steps, then the slim column with a
    # heart of at most 4 x 10 px on each side, then the head of 8 px on a dark neck.
    "A": {"base": (10, 4), "lip": (8, 3), "shaft": 6, "top": 18, "strip": (7, 17), "neck": (4, 1), "collar": None},
}


# The heart: a rhombus. Above and below its middle, small ledges narrow the opening from 4 px to 2 px. They stand half a pixel
# behind the posts, so it is cut in two levels; no face that one sees from the front is on a half pixel.
LEDGE, BACK = 3, 0.5


def ledges(lo, hi, w0, w1, s0, s1):
    """Two beside the opening on each of the four sides, at its lower and at its upper end."""
    out = []
    for end, (y0, y1) in enumerate([(s0, s0 + LEDGE), (s1 - LEDGE, s1)]):
        for a0, a1 in ((w0, w0 + 1), (w1 - 1, w1)):
            for b0, b1 in ((lo + BACK, w0), (w1, hi - BACK)):
                for frm, to in (([a0, y0, b0], [a1, y1, b1]), ([b0, y0, a0], [b1, y1, a1])):
                    out.append(box(f"ledge_{end}{len(out) % 8}", frm, to, "body", "band", outline=None))
    return out


def body(p):
    """The body: base, lip, the shaft with the light strip in a recess on four sides, and a collar."""
    bw, bh = p["base"]
    s0, s1 = p["strip"]
    lo, hi = 8 - p["shaft"] / 2, 8 + p["shaft"] / 2
    w0, w1 = 6, 10  # the strip is 4 px wide
    # a full-width base hides its sides against full blocks beside it, as vanilla's do
    cull = {f: f for f in ("down", "north", "south", "east", "west")} if bw == 16 else {"down": "down"}
    out = [square("base", bw, 0, bh, "body", "plinth", cull=cull)]
    y = bh
    # the steps up from the base to the shaft (the step and the lip)
    for name, key in (("foot_step", "step"), ("foot_lip", "lip")):
        if p.get(key):
            w, h = p[key]
            out.append(square(name, w, y, y + h, "body", "plinth"))
            y += h
    if s0 > y:
        out.append(square("band_low", p["shaft"], y, s0, "body", "band"))
    # Four corner pillars: between them, on each side, the recess where the light shows.
    for i, (x, z) in enumerate([(lo, lo), (w1, lo), (lo, w1), (w1, w1)]):
        out.append(box(f"pillar_{i}", [x, s0, z], [x + (w0 - lo), s1, z + (w0 - lo)], "body", "pillar", outline=None))
    out += ledges(lo, hi, w0, w1, s0, s1)
    # The light column, one pixel in from the outer faces; in the outline, the pillars and the light are one box.
    out.append(box("core", [lo + 1, s0, lo + 1], [hi - 1, s1, hi - 1], "core", "core",
                   glow=True, outline=([lo, s0, lo], [hi, s1, hi])))
    out.append(square("band_high", p["shaft"], s1, p["top"], "body", "band"))
    if p["neck"]:  # a narrow, dark neck: the gap under the jaw
        nw, nh = p["neck"]
        out.append(square("neck", nw, p["top"], p["top"] + nh, "body", "neck"))
    if p["collar"]:
        cw, ch = p["collar"]
        out.append(square("collar", cw, p["top"], p["top"] + ch, "body", "collar"))
    return out


def body_top(p):
    return p["top"] + sum(p[k][1] for k in ("neck", "collar") if p[k])


def idol(variant, head):
    """All elements of an idol: the variant ('A') gives the sizes, head names one of heads.HEADS."""
    v = VARIANTS[variant]
    return geometry.hide_covered(body(v) + heads.HEADS[head](body_top(v)))
