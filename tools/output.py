"""The files that idols.py makes: written into a folder, or compared with those there."""
import json
import os

from PIL import Image


def encoded(value):
    """The bytes of a file: a JSON value, or bytes as they are."""
    return value if isinstance(value, bytes) else (json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode()


def write(files, dst):
    out, pictures = files
    for rel, value in out.items():
        path = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "wb") as f:
            f.write(encoded(value))
    for rel, image in pictures.items():
        path = os.path.join(dst, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        image.save(path)
    return out, pictures


def check(files, dst):
    """The files in dst are those given (PNGs by pixels)."""
    out, pictures = files
    bad = []
    for rel, value in out.items():
        try:
            with open(os.path.join(dst, rel), "rb") as f:
                same = f.read() == encoded(value)
        except OSError:
            same = False
        if not same:
            bad.append(rel)
    for rel, image in pictures.items():
        try:
            with Image.open(os.path.join(dst, rel)) as old:
                same = old.convert("RGBA").tobytes() == image.tobytes() and old.size == image.size
        except OSError:
            same = False
        if not same:
            bad.append(rel)
    for rel in bad:
        print(f"idols: {rel} differs; run make declare")
    return not bad
