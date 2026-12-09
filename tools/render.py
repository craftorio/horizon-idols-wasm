"""Draws an idol's model without the game: from the front, and in a 3/4 view from above the front-right corner.

Each face is a quad: its picture from the texture is mapped onto the screen with an affine transform, and the far
faces are drawn first. A depth buffer keeps a nearer face in front, as in the game: the order alone fails where a wide
thin element (the light behind a creeper's face) is behind small ones. By night only the glowing elements keep their
light. Simple shading as in the game: the top is lightest, the north and south faces a bit darker, east and west
darker still.
"""
import math

from PIL import Image, ImageEnhance, ImageMath

import geometry

PX = 12  # screen pixels for one model pixel
SHADE = {"up": 1.0, "north": 0.8, "south": 0.8, "east": 0.6, "west": 0.6, "down": 0.5}


NORMALS = {"north": (0, 0, -1), "south": (0, 0, 1), "east": (1, 0, 0), "west": (-1, 0, 0), "up": (0, 1, 0),
           "down": (0, -1, 0)}


class Camera:
    """An orthographic camera. yaw: the angle from north toward east that one looks from; pitch: from above."""

    def __init__(self, yaw, pitch):
        a, p = math.radians(yaw), math.radians(pitch)
        # the direction of the view, from the eye into the scene
        fx, fz = -math.sin(a), math.cos(a)
        self.right = (-fz, 0.0, fx)
        self.up = (fx * math.sin(p), math.cos(p), fz * math.sin(p))
        self.view = (fx * math.cos(p), -math.sin(p), fz * math.cos(p))

    def screen(self, point):
        q = (point[0] - 8, point[1], point[2] - 8)
        dot = lambda v: q[0] * v[0] + q[1] * v[1] + q[2] * v[2]  # noqa: E731
        return dot(self.right), -dot(self.up), dot(self.view)

    def sees(self, face):
        n = NORMALS[face]
        return n[0] * self.view[0] + n[1] * self.view[1] + n[2] * self.view[2] < -1e-6


def draw(elements, places, pictures, textures, camera, night=False, height=32):
    """The idol as one image (RGBA, transparent around it)."""
    quads = []
    for e in elements:
        for face in places_of(e, places):
            if not camera.sees(face):
                continue
            pts = [camera.screen(p) for p in geometry.corners(e, face)]
            centre = [sum(c) / 2 for c in zip(*(e["from"], e["to"]))]
            depth = camera.screen(centre)[2] - 0.01 * (face == "up")
            quads.append((depth, e, face, pts))
    quads.sort(key=lambda q: -q[0])
    size = (round(26 * PX), round((height + 14) * PX))
    origin = (size[0] / 2, (height + 7) * PX)
    out = Image.new("RGBA", size, (0, 0, 0, 0))
    depth = Image.new("F", size, math.inf)
    for _, e, face, pts in quads:
        x, y, w, h = places[e["tex"]][(e["name"], face)]
        picture = pictures[textures[e["tex"]]].crop((x, y, x + w, y + h))
        if not e["glow"]:
            light = SHADE[face] * (0.17 if night else 1.0)
            picture = ImageEnhance.Brightness(picture).enhance(light)
        (ax, ay, az), (bx, by, bz), (cx, cy, cz) = pts
        ax, ay = origin[0] + ax * PX, origin[1] + ay * PX
        ux, uy = (bx * PX + origin[0] - ax) / w, (by * PX + origin[1] - ay) / w
        vx, vy = (cx * PX + origin[0] - ax) / h, (cy * PX + origin[1] - ay) / h
        det = ux * vy - uy * vx
        if abs(det) < 1e-9:
            continue
        # the screen to texel map: the inverse of texel -> screen
        a, b = vy / det, -vx / det
        d, e2 = -uy / det, ux / det
        c = -(a * ax + b * ay)
        f = -(d * ax + e2 * ay)
        layer = picture.transform(size, Image.AFFINE, (a, b, c, d, e2, f), resample=Image.NEAREST)
        # the depth of the face on the screen: along its sides as the texels go
        du, dv = (bz - az) / w, (cz - az) / h
        plane = (du * a + dv * d, du * b + dv * e2, az + du * c + dv * f)
        paste(out, depth, layer, plane)
    return out


def paste(out, depth, layer, plane):
    """Draws the layer where it is not behind what is drawn. plane: the depth at a screen point (x, y), as a * x + b * y
    + c. An equal depth (two faces that touch) goes to the later one, as without the buffer."""
    box = layer.getbbox()
    if not box:
        return
    piece = layer.crop(box)
    xs, ys = (grid.crop(box) for grid in coordinates(layer.size))
    a, b, c = plane
    here = ImageMath.lambda_eval(lambda v: v["x"] * a + v["y"] * b + c, x=xs, y=ys)
    seen = ImageMath.lambda_eval(lambda v: (v["here"] < v["depth"] + 0.05) * v["alpha"], here=here,
                                 depth=depth.crop(box), alpha=piece.getchannel("A").convert("F")).convert("L")
    out.alpha_composite(Image.composite(piece, Image.new("RGBA", piece.size), seen), box[:2])
    depth.paste(here, box, seen.point(lambda v: 255 if v else 0))


GRIDS = {}


def coordinates(size):
    """Two pictures of the given size whose pixels hold their own x and y (at the pixel's middle)."""
    if size not in GRIDS:
        w, h = size
        xs, ys = Image.new("F", size), Image.new("F", size)
        xs.putdata([i + 0.5 for _ in range(h) for i in range(w)])
        ys.putdata([j + 0.5 for j in range(h) for _ in range(w)])
        GRIDS[size] = xs, ys
    return GRIDS[size]


def places_of(e, places):
    return [face for (name, face) in places[e["tex"]] if name == e["name"]]
