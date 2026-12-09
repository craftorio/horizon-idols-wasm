CRAFTORIO MODULAR TOTEMS v0.2 — GLOWING CORE

Contents:
- models/totem_body.json: shared body with recessed center light channel
- models/heads/: 19 interchangeable head geometry definitions
- textures/totem_body.png: shared 32x32 RGBA body texture
- textures/emissive/: 19 biome-colored 32x32 RGBA emissive masks
- manifest.json: socket, dimensions and color mapping

Design:
- Compact, consistent body footprint
- One common head socket
- Center strip recessed into torso, intended to read from all four sides
- No runes
- Ghast head for Nether; Villager head for village

Important compatibility note:
The model JSON files are documented interchange geometry, not native Blockbench
.bbmodel or loader-specific Minecraft block model JSON. The emissive PNGs are
ready as masks, but actual glow in darkness requires emissive/fullbright
render support in the target Minecraft version and mod loader.


VERSION 0.3 — NETHER PIGLIN
----------------------------
Added models/heads/nether_piglin.json.
Nether now has two head options: Ghast and Piglin. Both use the shared body
and identical head attachment point. Total interchangeable heads: 20.
