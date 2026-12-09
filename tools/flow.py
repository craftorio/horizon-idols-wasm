"""The light strip flows like slow lava: each finished picture of the strip becomes an animated one, a column of frames
with its .mcmeta. The colours are the picture's own, so each style and each charge keeps its look.

A strip that is nearly empty (c1) blinks. The strip also breathes: the light swells and fades once in each loop, slower out than in. A breath only adds light: the
strip is never darker than without it.

The end of the file's name is the charge (core_c0 is empty, core is full): an empty strip stands still, a weak one flows
and breathes less.
"""
import math
import random
import re

from PIL import Image

FRAMES = 12  # also the pixels after which the pattern repeats: one pixel down in each frame
TICKS = 7  # for each frame: a breath is 4.2 seconds
IN = 5  # the frames in which the light swells; it fades in the rest
# charge: (how much the light flows, how much it breathes)
CHARGE = {"c1": (0.4, 0.3), "c2": (0.6, 0.5), "c3": (0.8, 0.75), "": (1.0, 1.0)}
NAME = re.compile(r"/core_?(c\d)?\.png$")


def lattice(seed, size):
    """Light and dark points, size pixels apart; each column has the same share of light, so none stays dark."""
    r, rows = random.Random(seed), FRAMES // size
    return [r.sample([i / (rows - 1) for i in range(rows)], rows) for _ in range(32)]


FIELDS = lattice(3, 4), lattice(8, 3)


def noise(field, x, y, size):
    """Soft noise, 0 to 1, that repeats after FRAMES pixels down."""
    rows = FRAMES // size
    y = y % FRAMES / size
    (cx, cy), (fx, fy) = (int(x / 2), int(y)), (x / 2 % 1, y % 1)
    fy = fy * fy * (3 - 2 * fy)
    a, b = (field[cx + i][cy % rows] * (1 - fy) + field[cx + i][(cy + 1) % rows] * fy for i in (0, 1))
    return a * (1 - fx) + b * fx


def ramp(colours, t):
    """The colour at t (0 the dark edge, 1 the hot middle), in steps, as pixel art."""
    t = round(max(0.0, min(1.0, t)) * 9) / 9 * (len(colours) - 1)
    i = min(int(t), len(colours) - 2)
    return tuple(round(a + (b - a) * (t - i)) for a, b in zip(colours[i], colours[i + 1]))


def breath(n):
    """The breath in frame n: 0 without any, 1 at the height of it."""
    part = n / IN if n < IN else 1 - (n - IN) / (FRAMES - IN)
    return (1 - math.cos(math.pi * part)) / 2


def glint(n, place):
    """The light that runs over solid ice: it crosses the strip in nine frames, then it rests."""
    return max(0.0, 1 - abs(place - (2 * n - 2)) / 2)


def orbs(n, x, y, height):
    """The small lights that float up in the potion: how bright a pixel is in frame n. Each side of the strip has three,
    which go up two pixels in three frames."""
    for column, start, tall in ((1, 0, 2), (2, 4, 1), (1, 8, 1)):
        at = (start - n) % FRAMES
        if x == column and at <= y < at + tall:
            return 1.0 if tall > 1 else 0.7
    return 0.0


def frames(still, strength, depth, moves=None):
    """The frames of a strip, one under the other. depth: how much it breathes. moves: see strips.py."""
    side = still.width
    left, top, right, bottom = still.getbbox()
    wide = (right - left) // 4  # the four sides of the strip lie side by side
    colours = {still.getpixel((x, y))[:3] for x in range(left, right) for y in range(top, bottom)}
    colours = sorted(colours, key=lambda c: 3 * c[0] + 6 * c[1] + c[2])
    # nearly white, in the strip's own colour; a strip whose middle is not pale (the villagers' blood) keeps its colour
    pale = min(colours[-1]) > 0.4 * max(colours[-1])
    hot = [round(v + (255 - v) * (0.75 if pale else 0.2)) for v in colours[-1]]
    out = Image.new("RGBA", (side, side * FRAMES), (0, 0, 0, 0))
    for n in range(FRAMES):
        more = depth * breath(n)
        turn = 2 * math.pi * n / FRAMES
        slow_down, quick_down = {"sways": (2 * math.sin(turn), 1.5 * math.cos(turn)), "glints": (0, 0), "rises": (-n, -n)}.get(moves, (n, 2 * n))
        for x in range(left, right):
            column = (x - left) % wide
            edge = min(column, wide - 1 - column)  # 0 is the edge of the strip
            for y in range(top, bottom):
                slow = noise(FIELDS[0], x - left, y - slow_down, 4)
                quick = noise(FIELDS[1], x - left, y - quick_down, 3)
                light = (0.36, 0.8)[min(edge, 1)] + strength * (0.7 * slow + 0.3 * quick - 0.55) * 1.1
                colour = ramp(colours, light + 0.45 * more)  # the bright middle gets wider
                white = more * (0.15, 0.8)[min(edge, 1)]
                if moves == "glints":
                    white = max(white, depth * glint(n, column + y - top))
                if moves == "rises":
                    white = max(white, strength * orbs(n, column, y - top, bottom - top))
                out.putpixel((x, n * side + y), (*(round(a + (b - a) * white) for a, b in zip(colour, hot)), 255))
    return out


def blink(strip):
    """A strip that is nearly empty goes out for one frame in each loop: once in 4.2 seconds."""
    side = strip.width
    frame = strip.crop((0, 9 * side, side, 10 * side))
    for x in range(side):
        for y in range(side):
            r, g, b, a = frame.getpixel((x, y))
            frame.putpixel((x, y), (*(round(v * 0.22) for v in (r, g, b)), a))
    strip.paste(frame, (0, 9 * side))


def animate(out, pictures, moves):
    """Turns the strips among the pictures into animated ones; out gets their .mcmeta. moves: {folder: how it moves}."""
    for rel, still in pictures.items():
        name = NAME.search(rel)
        if name and (name[1] or "") in CHARGE:
            pictures[rel] = frames(still, *CHARGE[name[1] or ""], moves.get(rel.split("/")[-2]))
            out[f"{rel}.mcmeta"] = {"animation": {"frametime": TICKS, "interpolate": True}}
        if name and name[1] == "c1":
            blink(pictures[rel])
