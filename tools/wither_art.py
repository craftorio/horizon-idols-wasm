"""The wither totem's skull (the OpenSpec change idols-totems, 0.3.3): the bone skeleton idol's skull in the dark greys
of a wither skeleton's skull, with its grain stretched so that the sockets, the nose and the teeth read, black eye
holes and a lighter top; and its cross of soul sand, the wither's own block (the owner, 2026-12-09)."""
from PIL import Image

# Dark greys, darkest first, as dark as a wither skeleton's skull and never pure black: our own steps.
DARK = [(0x13, 0x13, 0x14), (0x1C, 0x1C, 0x1D), (0x25, 0x25, 0x26), (0x2F, 0x30, 0x30), (0x3A, 0x3C, 0x3C),
        (0x46, 0x48, 0x48), (0x52, 0x55, 0x55)]
# The eye holes.
HOLE = (0x08, 0x08, 0x08)
# The top of the skull is this many steps lighter.
TOP_LIGHTER = 2
# The cross: vanilla's soul sand, the whole picture.
SOUL = "minecraft:block/soul_sand"
SOUL_UV = [0, 0, 16, 16]


def lightness(pixel):
    r, g, b = pixel[:3]
    return (r * 299 + g * 587 + b * 114) / 255000


def darker(picture, top=()):
    """`picture` (the bone skull) in DARK: its lightness stretched over all the steps; the pixels in the boxes `top`
    (the top faces, in pixels) are TOP_LIGHTER steps lighter."""
    lit = [lightness(p) for p in picture.getdata() if p[3]]
    low, high = min(lit), max(lit)
    span = max(high - low, 1e-6)
    out = Image.new("RGBA", picture.size, (0, 0, 0, 0))
    for x in range(picture.size[0]):
        for y in range(picture.size[1]):
            pixel = picture.getpixel((x, y))
            if not pixel[3]:
                continue
            step = min(len(DARK) - 1, int((lightness(pixel) - low) / span * len(DARK)))
            if any(x0 <= x < x1 and y0 <= y < y1 for x0, y0, x1, y1 in top):
                step = min(len(DARK) - 1, step + TOP_LIGHTER)
            out.putpixel((x, y), DARK[step] + (pixel[3],))
    return out


def tops(elements, key, size):
    """The pixel boxes of the `up` faces on texture `#key` of a picture `size` wide (uv in 16ths)."""
    k = size / 16
    boxes = []
    for e in elements:
        face = e["faces"].get("up")
        if face and face.get("texture") == f"#{key}":
            u1, v1, u2, v2 = (round(n * k) for n in face["uv"])
            boxes.append((min(u1, u2), min(v1, v2), max(u1, u2), max(v1, v2)))
    return boxes


def holes(size):
    """The eye picture: black holes."""
    return Image.new("RGBA", size, HOLE + (255,))
