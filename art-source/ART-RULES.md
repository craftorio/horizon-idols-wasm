# Art rules of the idols

The owner's rules. Every idol follows them, and every new head.

**An idol is carved from its material.** Brows, hair, beards, eye patches, hats and tusks are lighter or darker tones of
that same block. Foreign colours are only in what glows and in the pupils. `tools/materials.py` (`of`) makes these tones
for each material: use them, and do not pick colours by hand.

## Material

- The materials are real vanilla blocks, in their tones and their pattern. The pixels are our own: no copied files.
- The contrast is soft. There are no black spots on the block.
- Idols and their altars blend with the land or the buildings around them, in materials and colours. Only what glows gives
  them away. Judge every new look and altar by it.
- The material fits the block that the idol stands on: on chiselled stone it is a statue of smooth
  stone, on bricks it is of terracotta.
- Two vanilla stones may be mixed, as inlays: large spots or a face, as on the real animal (a cow of earth and stone). A colour comes from a stone, never from paint.
- White is for the rare, elite idols. The common ones do not get it: no diorite, calcite or quartz (the owner, 2026-12-05). The
  goat may be of marble, the pale oak villagers and the bone skeleton may be pale.
- Nothing is smooth but metal and gems: iron, copper, gold and diamond. Every other surface has the visible grain of its
  block, hats, horns, noses and steps too. Right beside the eyes and the mouth it is weaker, but not gone.
- Head and body read as one carved piece. No skin.
- The walls of the recess are the plain material, without a tint from the light.

## Shape

- Everything is in whole pixels of the world. There is no scale factor. Half a pixel is allowed only in the depth, for the
  ledges of the heart.
- The heart is a narrow rhombus in a slim column of 6 px: 4 px wide in its middle and 2 px at its ends. The shape comes from
  the stone, not from paint. It is cut in two levels: the posts, and ledges half a pixel behind them.
- A mob has the parts of vanilla's model at their places, no more and no fewer.
- A face has vanilla's 8 x 8 layout, and the mob's own face where there is a mob (a villager's is 8 x 10, a piglin's
  10 x 8).
- A head is no bigger than the vanilla head. Hats, ears, horns, tusks and noses are boxes outside it.
- The base has two tall steps. It is only a little wider than the head.

## Light

- The heart is easy to see from all four sides. It is not transparent. It flows slowly, and it breathes from light to lighter, never darker, in the look's
  own colour.
- What is in the heart fits the idol: lava, blood (the villagers), milk (the cow), ice (the snow), a gem (the golden idols),
  plain water (the straw idol, which everybody crafts).
- A lower charge is weaker. An idol with less than 2 % blinks: its heart goes out for a moment,
  and the eyes do not blink. An empty idol does not glow, flow or breathe.
- The eyes glow only with a charge. Without one they are dull and dark.

## Exceptions

- The tusks of the piglins are golden, in the tones of vanilla's gold block, and do not glow (the owner, 2026-12-05).
- The creeper and the skeleton grow out of mossy stone into the real mob. The line is just below the middle of the heart,
  and the light of the heart shows in holes of 1 px in their faces: the creeper's eyes and mouth, the skeleton's eyes.
  The light in the holes is the eyes' light: it glows only with a charge, in the look's own colour, and is dull and dark
  without one. The green creeper too: his face is vanilla's, and it glows green (the owner, 2026-12-06).
  The stone and the bone ones have no line.
- Plants grow on some: moss on old stones, grass on the pig, vines on the iron golem.
- The villager of diamond is the rarest. All of him glows a little.
- A hat (the villagers', the witch's) of wood is one tone lighter than its wood: a small step, not a jump. On any other
  material it is in the material's own tones (the owner, 2026-12-06).
- The frog's head is 8 px wide, not vanilla's 7: centred and in whole pixels it is 6 or 8, and with 6 its two eyes touch
  (the owner, 2026-12-06).
- The wolf's head is 8 px wide, as the fox's, not vanilla's 6: a head of 6 is too narrow on the column (the owner,
  2026-12-06).
