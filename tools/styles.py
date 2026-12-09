"""What is a style's own in any material (materials.py): the light of its eyes, and the material that it
has when its look names none. The light strip's colour is in art-source/manifest.json.

eyes: dark rim, colour, hot centre, or None for black eyes that do not glow. A face with holes (the creeper, the
skeleton: heads.sunk) has None: the light in its holes is the strip's. deep: the dark edge of the strip, where a
darker orange does not fit. halo: how much the eyes light the face (0.35 when not given). light: the strip's colour,
where it is not the concept art's; hot: its middle, where that is not nearly white.
"""
import materials
from paint import glow_palette

STYLES = {
    "plains": {"material": "stone", "eyes": [(28, 52, 170), (52, 104, 255), (150, 200, 255)]},
    "desert": {"material": "sandstone", "eyes": None, "deep": (214, 140, 30)},
    "nether": {"material": "nether_bricks", "eyes": [(130, 20, 10), (255, 84, 24), (255, 140, 48)]},
    "end": {"material": "purpur", "eyes": [(120, 10, 150), (226, 40, 255), (255, 226, 255)],
            "deep": (140, 30, 215), "halo": 0.12},
    "village": {"material": "acacia", "eyes": None, "strip": "blood"},
    "witch": {"material": "dark_oak", "strip": "potion", "eyes": [(70, 14, 110), (176, 70, 255), (226, 170, 255)]},
    # the iron golem: his heart has the red of his eyes (the owner, 2026-12-09); its dark edge is the red of vanilla's
    # golem eyes (iron_golem.png), the middle the eyes' hot red
    "golem": {"material": "iron", "strip": "lava", "light": (222, 16, 44), "deep": (141, 0, 42), "hot": (255, 110, 110),
              "eyes": [(96, 0, 26), (222, 16, 44), (255, 110, 110)]},
    "gold": {"material": "gold", "eyes": None},
    "straw": {"material": "straw", "light": (0, 200, 104), "deep": (0, 98, 58), "eyes": None},
    "creeper": {"material": "cobblestone", "light": (255, 168, 48), "deep": (176, 82, 12), "eyes": None},
    # the stone creeper keeps the old green light; the green creeper glows orange, as a fuse (the owner, 2026-12-06)
    "stone_creeper": {"material": "cobblestone", "light": (96, 224, 84), "deep": (28, 112, 36), "eyes": None},
    "skeleton": {"material": "cobblestone", "light": (98, 190, 255), "deep": (40, 110, 196), "eyes": None},
    # the forest: a fox of acacia (orange, the owner, 2026-12-06) with a heart of honey, a wolf of andesite with eyes as red
    # as its heart of blood (the owner, 2026-12-06)
    "fox": {"material": "acacia", "strip": "honey", "eyes": [(150, 84, 6), (250, 186, 56), (255, 228, 140)]},
    "wolf": {"material": "andesite", "strip": "blood", "eyes": [(112, 0, 12), (196, 14, 24), (240, 58, 48)]},
    # the swamp: a frog of mud bricks with a heart of ochre froglight, the block that a frog makes
    "frog": {"material": "mud_bricks", "strip": "froglight", "eyes": [(160, 112, 40), (246, 214, 120), (255, 248, 210)]},
}


def colour(elements, name, material=None):
    """Gives each element its colours: the style's in its own material, or in the one that is given."""
    style = STYLES[name]
    block = materials.of(material or style["material"])
    parts = {name: materials.of(other) for name, other in block.get("parts", {}).items()}
    for e in elements:
        own = next((parts[name] for name in parts if e["name"].startswith(name)), block)
        e["grain"] = own["grain"]
        e.update({key: block[key] for key in ("dark", "strap", "hair", "hat", "patch", "white", "tusk")})
        if "light" in style:
            e["inner"] = glow_palette(style["light"], style.get("deep"))
        e["eyes"], e["halo"] = style["eyes"], style.get("halo", 0.35)
        part = e.get("part") or ("body" if e["tex"] == "body" else "head")
        e["colours"] = own["tusk"] if e["paint"] == "horn" else own[part]
    return elements
