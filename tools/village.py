"""The altars of the villages: a small shrine beside a street, in the materials of each kind of village (world.json).
It takes the place of one house: `lithostitched:guaranteed` puts exactly one into each village, at the first street that
has room (the design of the change idols-worldgen, D1).

The idol with the block under it is a piece of its own, from a pool with a weight for each look. So an idol always stands on
the block that suits it, and the same seed gives the same one. A rare look can bring an altar of its own materials.

The layers are drawn from the bottom, the back row first; the front row lies at the street. f floor, p post, w wall, r roof,
l lantern, > < the sides of the roof, I where the idol joins, J the cell that joins the street, . another piece's, a space
is air.
"""
import nbt

M = "craftorio_idols"
LAYERS = [
    ["fffff", "ffIff", "fffff"],
    ["pwwwp", " l.l ", "  J  "],
    ["pwwwp", "  .  ", "     "],
    ["pwwwp", "  .  ", "     "],
    [">rrr<", ">rrr<", "     "],
    [" >r< ", " >r< ", "     "],
]


def jigsaw(name, pool, final_state):
    """The data of a jigsaw that joins one of the same name."""
    return {"id": "minecraft:jigsaw", "name": name, "target": name, "pool": pool, "joint": "aligned",
            "final_state": f"minecraft:{final_state}"}


def states(altar):
    """What the letters of LAYERS are in the materials of an altar."""
    def stairs(side):
        block = altar["stairs"]
        return f"{block}[facing={side},half=bottom,shape=straight,waterlogged=false]" if "stairs" in block else block

    post = altar["post"] + ("[axis=y]" if altar["post"].endswith("_log") else "")
    return {"f": altar["floor"], "p": post, "w": altar["wall"], "r": altar["roof"], " ": "air",
            "l": "lantern[hanging=false,waterlogged=false]", ">": stairs("east"), "<": stairs("west")}


def cells():
    return (((x, y, z), c) for y, rows in enumerate(LAYERS) for z, row in enumerate(rows) for x, c in enumerate(row))


def shrine(altar):
    """The altar, with the cell in its floor where the idol joins."""
    own = dict(states(altar), I="jigsaw[orientation=up_south]", J="jigsaw[orientation=south_up]")
    data = {"I": jigsaw(f"{M}:altar", f"{M}:village/{altar['id']}_idols", altar["floor"]),
            "J": jigsaw("minecraft:building_entrance", "minecraft:empty", "air")}
    return {pos: (own[c], data.get(c)) for pos, c in cells() if c != "."}


def idol(block, look, altar=None):
    """An idol on its block. With `altar` it brings a whole altar of other materials, which takes the place of the
    village's."""
    out, (x, z) = {}, (2, 1) if altar else (0, 0)
    if altar:
        own = dict(states(altar), I=altar["floor"], J="air")
        out = {pos: (own[c], None) for pos, c in cells() if c != "."}
    out[(x, 1 if altar else 0, z)] = ("jigsaw[orientation=down_south]", jigsaw(f"{M}:altar", "minecraft:empty", block))
    up = 2 if altar else 1
    out[(x, up, z)] = (f"{M}:idol[charge=c2,facing=south,style={look}]", {"id": f"{M}:idol", "World": "village"})
    out[(x, up + 1, z)] = (f"{M}:idol_top", None)
    return out


def single(name):
    return {"element_type": "minecraft:single_pool_element", "location": f"{M}:{name}",
            "processors": {"processors": []}, "projection": "rigid"}


def files(villages):
    out = {}
    for altar in villages["altars"]:
        name = f"village/{altar['id']}"
        out[f"data/{M}/structure/{name}.nbt"] = nbt.template(shrine(altar))
        out[f"data/{M}/worldgen/template_pool/{name}.json"] = {
            "horizon:add_to": altar["pools"],
            "elements": [{"weight": 1, "element": {
                "element_type": "lithostitched:guaranteed", "count": 1, "delegate": single(name)}}],
        }
        elements = []
        for group in altar["idols"]:
            for look, weight in group["looks"].items():
                piece = f"village/idol/{look}_on_{group['on']}" + (f"_{altar['id']}" if "altar" in group else "")
                out[f"data/{M}/structure/{piece}.nbt"] = nbt.template(idol(
                    group["on"], look, dict(altar, **group["altar"]) if "altar" in group else None))
                elements.append({"weight": weight, "element": single(piece)})
        out[f"data/{M}/worldgen/template_pool/{name}_idols.json"] = {
            "fallback": "minecraft:empty", "elements": elements}
    return out
