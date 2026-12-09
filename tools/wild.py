"""The idols of the wild, from world.json: for each group of biomes a biome tag and a structure (its type is the mod's own,
src/game/wild.rs), and for each set (a dimension, or the swamps) the distances between them.
"""
M = "craftorio_idols"
# So that no set of the game has the same places.
SALT = {"overworld": 1405330127, "nether": 1405330128, "end": 1405330129, "swamp": 1405330130,
        "deep": 1405330131}


def placement(name, row):
    out = {"type": "minecraft:random_spread", "salt": SALT[name], "spacing": row["spacing"],
           "separation": row["separation"]}
    if "from_villages" in row:
        out["horizon:exclusion_zone"] = {"other_sets": ["minecraft:villages"], "chunk_count": row["from_villages"]}
    if "from_origin" in row:
        out["horizon:min_distance_from_world_origin"] = row["from_origin"]
    return out


def files(wild):
    out = {}
    for name, row in wild["sets"].items():
        structures = [{"structure": f"{M}:wild_{g['id']}", "weight": 1} for g in wild["groups"] if g["set"] == name]
        out[f"data/{M}/worldgen/structure_set/wild_{name}.json"] = {
            "placement": placement(name, row), "structures": structures}
    for group in wild["groups"]:
        # a set that the features would bury comes after them (the Nether's basalt columns and fungi, the swamps' trees)
        step = wild["sets"][group["set"]].get("step", "surface_structures")
        out[f"data/{M}/tags/worldgen/biome/wild_{group['id']}.json"] = {"values": group["biomes"]}
        out[f"data/{M}/worldgen/structure/wild_{group['id']}.json"] = {
            "type": f"{M}:wild_idol", "biomes": f"#{M}:wild_{group['id']}", "step": step,
            "terrain_adaptation": "beard_thin", "spawn_overrides": {}, "group": group["id"]}
    return out
