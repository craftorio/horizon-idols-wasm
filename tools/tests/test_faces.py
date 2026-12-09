"""The faces with holes (the creepers, the skeletons): the light in the holes glows in the look's colour with a charge,
and is dull and dark without one (art-source/ART-RULES.md, the owner, 2026-12-06)."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import charge  # noqa: E402
import heads  # noqa: E402
import idols  # noqa: E402

SUNK = {"creeper", "stone_creeper", "skeleton"}


def light(idol):
    """The colours of the holes' light at full charge and when empty: [(full, empty)]."""
    elements, places, sides, textures = idols.build(idol)
    pictures = idols.images(idol, elements, places, sides, textures)
    inside = next(e for e in elements if e["name"] == "eye_inside")
    left, top, _, _ = places["eye"][("eye_inside", "north")]
    full, empty = pictures[textures["eye"]], pictures[textures["eye"] + charge.suffix(0)]
    spots = [(left + c, top + r) for c, r in inside["cells"]]
    return [(full.getpixel(p)[:3], empty.getpixel(p)[:3]) for p in spots]


class Holes(unittest.TestCase):
    def test_every_creeper_and_skeleton_has_a_face_with_holes(self):
        looks = {idol[2] for idol in idols.IDOLS if idol[1] in SUNK}
        self.assertTrue({"creeper", "creeper_deepslate", "skeleton", "skeleton_deepslate", "skeleton_bone"} <= looks)
        self.assertEqual(SUNK & set(heads.HEADS), SUNK)

    def test_the_light_in_the_holes_glows_only_with_a_charge(self):
        for idol in (idol for idol in idols.IDOLS if idol[1] in SUNK):
            for full, empty in light(idol):
                self.assertGreater(max(full), 150, idol[0])  # bright: no black face
                self.assertLess(max(empty), max(full) / 2, idol[0])

    def test_the_stone_creeper_glows_green_and_the_green_one_orange(self):
        for idol in (idol for idol in idols.IDOLS if idol[1] in {"creeper", "stone_creeper"}):
            for (r, g, b), _ in light(idol):
                if idol[1] == "stone_creeper":
                    self.assertGreater(g, max(r, b), idol[0])
                else:
                    self.assertGreater(r, g, idol[0])
                    self.assertGreater(g, b, idol[0])


if __name__ == "__main__":
    unittest.main()
