"""The stone of an idol against vanilla's block (tones.py): stone and earth are within 5 %, the others too unless the
owner keeps them as they are."""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import grain  # noqa: E402
import materials  # noqa: E402
import tones  # noqa: E402


def close(name, table):
    share, channel = tones.off(name, table)
    return abs(share) <= tones.SHARE and channel <= tones.CHANNEL


class Tones(unittest.TestCase):
    def test_every_material_has_its_block_in_the_table(self):
        table = tones.vanilla()
        for name, block in tones.BLOCKS.items():
            self.assertIn(name, materials.MATERIALS)
            self.assertIn(block, table)
        self.assertEqual(set(materials.MATERIALS) - set(tones.BLOCKS), {"marble", "creeper", "skeleton"})

    def test_stone_and_earth_are_vanillas(self):
        table = tones.vanilla()
        for name in tones.STONE_AND_EARTH:
            self.assertNotIn(name, tones.KEEP)
            self.assertTrue(close(name, table), (name, tones.off(name, table)))

    def test_the_others_are_vanillas_or_kept_by_name(self):
        table = tones.vanilla()
        for name in tones.BLOCKS:
            # a material that is kept is really off: once it is corrected, it leaves the list
            self.assertNotEqual(close(name, table), name in tones.KEEP, (name, tones.off(name, table)))


class Hats(unittest.TestCase):
    """The hats are an exception to the 5 %: a hat of wood is one tone lighter than its wood, any other one is in its
    material's own tones (the owner, 2026-12-06)."""

    def test_a_hat_of_wood_is_one_tone_lighter_and_the_others_are_the_material(self):
        light = lambda tones: [sum(c) for c in tones]  # noqa: E731
        woods = [name for name, m in materials.MATERIALS.items() if m["grain"] is grain.carved]
        self.assertTrue({"oak", "spruce", "dark_oak", "pale_oak", "acacia"} <= set(woods))
        for name in materials.MATERIALS:
            block = materials.of(name)
            if name in woods:
                self.assertTrue(all(h >= c for h, c in zip(light(block["hat"]), light(block["head"]))), name)
                self.assertGreater(sum(light(block["hat"])), sum(light(block["head"])), name)
                # a small step: never more than two tones of its own wood
                self.assertLessEqual(sum(light(block["hat"])) - sum(light(block["head"])),
                                     2 * (light(block["head"])[5] - light(block["head"])[0]), name)
            else:
                self.assertEqual(block["hat"], block["head"], name)


if __name__ == "__main__":
    unittest.main()
