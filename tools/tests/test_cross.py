"""The totem's cross (totem_cross.py): ACROSS (4) of the head's pixels thick, with square pixels, the arm as long as the
head is wide (the owner, 0.3.4, 0.3.5)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import totem_cross  # noqa: E402

# the cow's body region (the sides of its pillars, 16 x 10 px of a 64 px texture), in 16ths
COW = [5, 0, 9, 2.5]
TEXELS = 64 / 16  # pixels of texture in a 16th of the cow's texture


def size(e):
    return [b - a for a, b in zip(e["from"], e["to"])]


def texels(face):
    return abs(face["uv"][2] - face["uv"][0]) * TEXELS, abs(face["uv"][3] - face["uv"][1]) * TEXELS


class Thin(unittest.TestCase):
    def test_four_head_pixels_thick(self):
        for d in (0.3125, 0.5, 0.625):
            for e in totem_cross.of_body(COW, 5, d, "#body"):
                along = 1 if e["name"].startswith("stick") else 0
                across = [x for axis, x in enumerate(size(e)) if axis != along]
                for x in across:
                    self.assertAlmostEqual(x, totem_cross.ACROSS * d, 3, (d, e["name"]))

    def test_pixels_are_square(self):
        d = 0.5
        for e in totem_cross.of_body(COW, 5, d, "#body"):
            long = max(size(e))
            for name, face in e["faces"].items():
                w, h = texels(face)
                if name in ("up", "down") and e["name"].startswith("stick") or name in ("east", "west") and \
                        e["name"].startswith("arm"):
                    self.assertEqual((w, h), (totem_cross.ACROSS,) * 2, (e["name"], name))
                else:
                    self.assertEqual(w, totem_cross.ACROSS, (e["name"], name))
                    self.assertAlmostEqual(h * d, long, 4, (e["name"], name))

    def test_pieces_cover_the_stick_and_the_arm(self):
        parts = totem_cross.of_body(COW, 4.44, 0.3125, "#body")
        stick = sorted((e for e in parts if e["name"].startswith("stick")), key=lambda e: e["from"][1])
        self.assertEqual(stick[0]["from"][1], 0)
        self.assertEqual(stick[-1]["to"][1], totem_cross.TOP)
        for low, high in zip(stick, stick[1:]):
            self.assertEqual(low["to"][1], high["from"][1])
        arm = [e for e in parts if e["name"].startswith("arm")]
        self.assertAlmostEqual(max(e["to"][0] for e in arm) - min(e["from"][0] for e in arm), 4.44, 4)
        ends = [name for e in stick for name in e["faces"] if name in ("up", "down")]
        self.assertEqual(sorted(ends), ["down", "up"])

    def test_wood_reads_its_16_px_strips(self):
        for e in totem_cross.wooden(5, 0.5):
            for face in e["faces"].values():
                self.assertLessEqual(max(face["uv"]), 16)
                self.assertEqual(face["texture"], "#cross")


if __name__ == "__main__":
    unittest.main()
