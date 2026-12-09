"""The recipe of the player idol and its advancement."""
M = "craftorio_idols"


def files(count):
    """The player idol: wheat, planks, emeralds and an ender pearl (the owner, 2026-12-05)."""
    return {
        f"data/{M}/recipe/idol.json": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": ["HOH", "HEH", "PEP"],
            "key": {"E": "minecraft:emerald", "O": "minecraft:ender_pearl", "H": "minecraft:wheat",
                    "P": "#minecraft:planks"},
            "result": {"id": f"{M}:idol", "count": count},
        },
        f"data/{M}/advancement/recipes/decorations/idol.json": {
            "parent": "minecraft:recipes/root",
            "criteria": {
                "has_ender_pearl": {"conditions": {"items": [{"items": "minecraft:ender_pearl"}]},
                                    "trigger": "minecraft:inventory_changed"},
                "has_the_recipe": {"conditions": {"recipes": f"{M}:idol"}, "trigger": "minecraft:recipe_unlocked"},
            },
            "requirements": [["has_the_recipe", "has_ender_pearl"]],
            "rewards": {"recipes": [f"{M}:idol"]},
        },
    }
