"""The preview renderer keeps a nearer face in front, whatever the order of the elements."""
import os
import sys
import unittest

from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
import geometry  # noqa: E402
import render  # noqa: E402

RED, BLUE = (200, 0, 0, 255), (0, 0, 200, 255)


def scene(*boxes):
    """Boxes of one colour each: (name, from, to, colour). Each has its own texture."""
    elements, places, pictures, textures = [], {}, {}, {}
    for name, frm, to, colour in boxes:
        e = geometry.box(name, frm, to, name, name, outline=None)
        elements.append(e)
        places[name], side = geometry.pack([e], name, 32)
        pictures[name] = Image.new("RGBA", (side, side), colour)
        textures[name] = name
    return elements, places, pictures, textures


def seen(camera, image, point, height=32):
    """The pixel of the image at a point of the model."""
    x, y, _ = camera.screen(point)
    return image.getpixel((int(image.width / 2 + x * render.PX), int((height + 7) * render.PX + y * render.PX)))


class Depth(unittest.TestCase):
    def test_a_small_box_before_a_wide_thin_plate_stays_in_front(self):
        # the plate's middle is nearer to the camera than the box's: an order by the elements alone draws it last
        camera = render.Camera(30, 15)
        elements, places, pictures, textures = scene(("plate", [0, 16, 4.9], [16, 24, 5], RED),
                                                     ("box", [1, 16, 4], [3, 24, 5], BLUE))
        image = render.draw(elements, places, pictures, textures, camera)
        self.assertEqual(seen(camera, image, (2, 20, 4))[2], 160)  # blue, in the shade of a north face
        self.assertEqual(seen(camera, image, (10, 20, 4.9))[0], 160)  # the plate where nothing is before it


if __name__ == "__main__":
    unittest.main()
