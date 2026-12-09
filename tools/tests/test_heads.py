"""The heads of the fox, the wolf and the frog (heads.py): their sizes and their parts at vanilla's places, in whole pixels,
8 px wide (art-source/ART-RULES.md)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import heads  # noqa: E402

Y = 19  # where a head starts: the top of the body (variants.py)


def parts(head):
    return {e["name"]: e for e in heads.HEADS[head](Y)}


def size(e):
    return tuple(b - a for a, b in zip(e["from"], e["to"]))


def span(elements):
    """The width, the height and the depth of the head's own boxes (the glowing pupils are on their faces)."""
    shown = [e for e in elements.values() if e["tex"] == "head"]
    return tuple(max(e["to"][i] for e in shown) - min(e["from"][i] for e in shown) for i in range(3))


class Heads(unittest.TestCase):
    def test_every_box_is_on_whole_pixels_but_the_pupils(self):
        for head in ("fox", "wolf", "frog"):
            for e in parts(head).values():
                if e["tex"] == "eye":
                    continue
                for v in e["from"] + e["to"]:
                    self.assertEqual(v, int(v), (head, e["name"]))

    def test_the_fox_has_a_snout_below_and_two_small_ears(self):
        p = parts("fox")
        self.assertEqual(size(p["face"]), (8, 6, 6))
        self.assertEqual((p["muzzle"]["from"], size(p["muzzle"])), ([6, Y, 2], (4, 2, 3)))
        self.assertEqual(p["muzzle"]["to"][2], p["face"]["from"][2])  # in front of the face
        for ear in ("ear_0", "ear_1"):
            self.assertEqual(size(p[ear]), (2, 2, 1))
            self.assertEqual(p[ear]["from"][1], Y + 6)
            self.assertEqual(p[ear]["from"][2], p["face"]["from"][2] + 1)  # 1 px behind the front
        self.assertEqual({p["ear_0"]["from"][0], p["ear_1"]["from"][0]}, {4, 10})  # at the outer edges

    def test_the_wolf_is_8_wide_with_a_long_snout_and_ears_at_the_corners(self):
        p = parts("wolf")
        self.assertEqual(size(p["face"]), (8, 6, 6))
        self.assertEqual((p["muzzle"]["from"], size(p["muzzle"])), ([6, Y, 1], (4, 3, 4)))
        self.assertEqual(p["muzzle"]["to"][2], p["face"]["from"][2])
        for ear in ("ear_0", "ear_1"):
            self.assertEqual(size(p[ear]), (2, 2, 1))
            self.assertEqual(p[ear]["from"][2], p["face"]["from"][2] + 2)  # 2 px behind the front
        self.assertEqual({p["ear_0"]["from"][0], p["ear_1"]["from"][0]}, {4, 10})

    def test_the_frog_is_8_wide_and_8_high_with_its_eyes(self):
        p = parts("frog")
        self.assertEqual(span(p)[:2], (8, 8))
        self.assertEqual(size(p["jaw"]), (8, 3, 8))
        self.assertEqual(size(p["face"]), (8, 3, 8))
        for n in (0, 1):
            eye = p[f"bulge_{n}"]
            self.assertEqual(size(eye), (3, 2, 3))
            self.assertEqual(eye["from"][1], p["face"]["to"][1])  # on the crown
            self.assertEqual(eye["from"][2], 4)  # at the front
        self.assertEqual(p["bulge_1"]["to"][0] + 2, p["bulge_0"]["from"][0])  # 2 px apart: they do not touch

    def test_the_eyes_glow(self):
        for head in ("fox", "wolf", "frog"):
            eyes = [e for e in parts(head).values() if e["tex"] == "eye"]
            self.assertEqual(len(eyes), 2, head)
            self.assertTrue(all(e["glow"] for e in eyes), head)


if __name__ == "__main__":
    unittest.main()
