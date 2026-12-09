"""The plants on an idol as a grey overlay that the game tints (plants.py): the stone keeps no plant, the overlay only
plants, and in the plains the idol looks as before."""
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import grass  # noqa: E402
import idols  # noqa: E402
import moss  # noqa: E402
import plants  # noqa: E402
import turn  # noqa: E402

# The colours of the plants before they took the biome's: the moss, the grass and the vines of origin/main (fb96e16).
OLD_MOSS = [(80, 92, 57), (89, 107, 63), (99, 120, 66), (113, 132, 80), (122, 142, 86)]
# Vanilla's grass block top in the plains: its average grey (147) times the grass colour of the plains.
VANILLA_GRASS = (84, 109, 51)
LOOKS = {idol[2]: idol for idol in idols.IDOLS}


def drawn(look):
    idol = LOOKS[look]
    parts = idols.build(idol)
    return parts, idols.images(idol, *parts)


def opaque(image):
    return {(x, y) for y in range(image.height) for x in range(image.width) if image.getpixel((x, y))[3]}


class Overlay(unittest.TestCase):
    def test_the_looks_with_plants(self):
        self.assertEqual(idols.PLANTS, {"creeper": "moss", "skeleton": "moss", "mossy_sheep": "moss",
                                        "mossy_cow": "grass", "pig": "grass", "iron_golem": "vines"})

    def test_an_overlay_is_grey_and_opaque_or_empty(self):
        for look in idols.PLANTS:
            (_, _, _, textures), pictures = drawn(look)
            for tex in plants.TEXTURES:
                image = pictures.get(textures[plants.key(tex)])
                for pixel in image.get_flattened_data() if image else ():
                    self.assertIn(pixel[3], (0, 255), look)
                    self.assertTrue(pixel[3] == 0 or pixel[0] == pixel[1] == pixel[2], look)

    def test_every_plant_pixel_is_in_the_overlay_but_where_the_mob_shows(self):
        for look, plant in idols.PLANTS.items():
            (elements, places, _, textures), pictures = drawn(look)
            for tex in plants.TEXTURES:
                grown = set(plants.GROW[plant](elements, places[tex], tex))
                mob = turn.above(elements, places[tex], tex) if look in idols.ABOVE else set()
                image = pictures.get(textures[plants.key(tex)])
                self.assertEqual(opaque(image) if image else set(), grown - mob, f"{look} {tex}")

    def test_the_stone_has_no_plant(self):
        # the same pictures when no plant grows at all
        bare = {kind: (lambda *_: {}) for kind in plants.GROW}
        for look in idols.PLANTS:
            (_, _, _, textures), pictures = drawn(look)
            with mock.patch.dict(plants.GROW, bare):
                _, without = drawn(look)
            for tex in plants.TEXTURES:
                self.assertEqual(pictures[textures[tex]].tobytes(), without[textures[tex]].tobytes(), f"{look} {tex}")

    def test_a_mossy_sheep_is_a_sheep_with_moss(self):
        sheep, mossy = idols.build(LOOKS["sheep"])[3], idols.build(LOOKS["mossy_sheep"])[3]
        for tex in plants.TEXTURES:
            self.assertEqual(sheep[tex], mossy[tex])

    def test_the_moss_in_the_plains_is_the_moss_of_before(self):
        # one grey cannot give each channel: the green of the plains is more saturated than the old moss
        light = lambda c: 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]  # noqa: E731
        for grey, old in zip(moss.GREY, OLD_MOSS):
            now = plants.tint(grey, plants.PLAINS[0])
            self.assertLess(abs(light(now) / light(old) - 1), 0.01, (grey, old))
            for got, want in zip(now, old):
                self.assertLessEqual(abs(got - want), 18, (grey, old))

    def test_the_grass_in_the_plains_is_vanilla_grass(self):
        tones = (1, 2, 3, 3, 4, 5)  # those of the tops, grass.cover
        grey = sum(grass.GREY[t] for t in tones) / len(tones)
        for got, want in zip(plants.tint(grey, plants.PLAINS[0]), VANILLA_GRASS):
            self.assertLessEqual(abs(got - want), 3)

    def test_a_copy_has_only_faces_with_plants(self):
        for look, plant in idols.PLANTS.items():
            (elements, places, _, textures), pictures = drawn(look)
            found = plants.found_in(pictures, textures)
            copies = plants.copies(elements, places, found, plants.INDEX[plant])
            self.assertTrue(copies, look)
            for copy in copies:
                for face in (f for f in plants.geometry.FACES if f not in copy["skip"]):
                    left, top, w, h = places[copy["tex"]][(copy["name"], face)]
                    rect = {(x, y) for x in range(left, left + w) for y in range(top, top + h)}
                    self.assertTrue(rect & found[copy["tex"].removeprefix("plants_")], f"{look} {copy['name']}")

    def test_a_look_without_plants_has_no_overlay(self):
        for look in set(LOOKS) - set(idols.PLANTS):
            (_, _, _, textures), pictures = drawn(look)
            self.assertFalse([t for t in textures if t.startswith("plants_")], look)
            self.assertFalse([t for t in pictures if t.endswith(plants.SUFFIX)], look)

    def test_the_tinted_picture_puts_the_coloured_plants_on_the_stone(self):
        (_, _, _, textures), pictures = drawn("pig")
        both = plants.in_plains(pictures, textures, "grass")
        stone, overlay, body = (pictures[textures["body"]], pictures[textures["plants_body"]], both[textures["body"]])
        for p in opaque(overlay):
            self.assertEqual(body.getpixel(p)[:3], plants.tint(overlay.getpixel(p)[0], plants.PLAINS[0]))
        some = next(p for p in opaque(stone) if p not in opaque(overlay))
        self.assertEqual(body.getpixel(some), stone.getpixel(some))


if __name__ == "__main__":
    unittest.main()
