//! The idols of the world: the places and the altars of the wild ones, and the data of the villages.

use super::{ROOT, json};
use crate::game::wild::WildPiece;
use crate::style::Style;
use crate::wild::altar::{Part, blocks, front, hash, shapes, turned};
use crate::wild::place::{Depth, Ground, floors, spot};
use crate::world::{Place, group, groups, weighted};
use mod_api::{Compound, NoiseBlock, NoiseColumn, StructurePiece};
use std::collections::{BTreeMap, BTreeSet};

/// A column from y 0: each kind of block up to a height.
fn column(layers: &[(NoiseBlock, i32)]) -> NoiseColumn {
    let mut blocks = Vec::new();
    for (block, to) in layers {
        blocks.resize(*to as usize, *block);
    }
    NoiseColumn::new(0, blocks)
}

use NoiseBlock::{Air, Lava, Solid, Water};

/// The heights of the Nether's caves.
fn nether() -> Depth {
    group("nether").unwrap().depth()
}

/// The sea level of the Overworld.
const SEA: i32 = 63;

fn surface(column: &dyn Fn(i32, i32) -> NoiseColumn) -> Option<i32> {
    spot(Ground::Surface, None, [0, 0], SEA, &mut |x, z| column(x, z), &mut |_| 0)
}

#[test]
fn a_surface_altar_stands_at_the_sea_level_or_over_it() {
    let land = |height: i32| column(&[(Solid, height), (Air, 128)]);
    assert_eq!(surface(&|_, _| land(SEA)), Some(SEA), "at the sea level");
    assert_eq!(
        surface(&|_, _| land(SEA - 1)),
        None,
        "dry land under the sea level is the floor of a pit"
    );
    // the desert of seed 148148: a cave open to the sky, its floor 40 blocks under the sand and a lake
    let pit = |x: i32, z: i32| {
        if x.abs().max(z.abs()) < 10 {
            land(25)
        } else {
            column(&[(Solid, 60), (Water, 63), (Air, 128)])
        }
    };
    assert_eq!(surface(&pit), None);
    // the Nether's caves and the End's islands have no sea level
    let cave = |_, _| column(&[(Solid, 40), (Air, 60), (Solid, 128)]);
    assert_eq!(
        spot(Ground::Cave, nether(), [0, 0], SEA, &mut |x, z| cave(x, z), &mut |_| 0),
        Some(40)
    );
}

#[test]
fn an_altar_stands_on_dry_even_ground() {
    let at = |ground, column: &dyn Fn(i32, i32) -> NoiseColumn| {
        spot(ground, None, [0, 0], SEA, &mut |x, z| column(x, z), &mut |_| 0)
    };
    let land = |height: i32| column(&[(Solid, height), (Air, 128)]);
    assert_eq!(at(Ground::Surface, &|_, _| land(70)), Some(70));
    assert_eq!(
        at(Ground::Surface, &|x, _| land(70 + x.signum())),
        Some(70),
        "a soft slope"
    );
    assert_eq!(at(Ground::Surface, &|x, _| land(70 + 3 * x.signum())), None, "a cliff");
    let sea = |_, _| column(&[(Solid, 50), (Water, 63), (Air, 128)]);
    assert_eq!(at(Ground::Surface, &sea), None);
    // an island: its top, not its edge, not a thin sheet, not the void
    let island = |x: i32, _| {
        if x > 2 {
            column(&[(Air, 128)])
        } else {
            column(&[(Air, 40), (Solid, 60), (Air, 128)])
        }
    };
    assert_eq!(at(Ground::Island, &island), None, "the edge");
    assert_eq!(
        at(Ground::Island, &|_, _| column(&[(Air, 40), (Solid, 60), (Air, 128)])),
        Some(60)
    );
    assert_eq!(
        at(Ground::Island, &|_, _| column(&[(Air, 58), (Solid, 60), (Air, 128)])),
        None
    );
    assert_eq!(at(Ground::Island, &|_, _| column(&[(Air, 128)])), None);
}

#[test]
fn an_altar_of_the_nether_stands_on_the_floor_of_a_cave() {
    let cave = column(&[
        (Solid, 20),
        (Lava, 32),
        (Air, 45),
        (Solid, 60),
        (Air, 75),
        (Solid, 128),
        (Air, 140),
    ]);
    assert_eq!(
        floors(Ground::Cave, nether(), &cave),
        [60],
        "not the lava sea, not the roof"
    );
    let low = column(&[(Solid, 60), (Air, 64), (Solid, 128)]);
    assert!(floors(Ground::Cave, nether(), &low).is_empty(), "no room");
    assert!(
        floors(
            Ground::Cave,
            nether(),
            &column(&[(Solid, 50), (Lava, 60), (Air, 90), (Solid, 128)])
        )
        .is_empty()
    );
}

#[test]
fn every_altar_has_its_idol_in_the_middle_and_a_way_to_it() {
    for (shape, turns) in (0..shapes()).flat_map(|shape| (0..4).map(move |turns| (shape, turns))) {
        for seed in 0..20 {
            let all = blocks(seed, shape, turns);
            let of = |part| {
                all.iter()
                    .filter(|(_, p)| **p == part)
                    .map(|(pos, _)| *pos)
                    .collect::<Vec<_>>()
            };
            assert_eq!((of(Part::Idol), of(Part::Top)), (vec![[0, 1, 0]], vec![[0, 2, 0]]));
            assert_eq!(all.get(&[0, 0, 0]), Some(&Part::Altar));
            // the idol looks to its front, and a player arrives there
            let [x, z] = turned([0, 1], turns);
            let side = match front(turns) {
                "south" => [0, 1],
                "west" => [-1, 0],
                "north" => [0, -1],
                _ => [1, 0],
            };
            assert_eq!([x, z], side);
            for steps in 1..=3 {
                for y in 1..3 {
                    assert_eq!(all.get(&[x * steps, y, z * steps]), None, "shape {shape}");
                }
            }
            assert_eq!(all, blocks(seed, shape, turns), "the same in each chunk");
        }
    }
    let spread: BTreeSet<u32> = (0..50).map(|x| hash(5, [x, 0, 0]) % 10).collect();
    assert_eq!(spread.len(), 10);
}

#[test]
fn a_piece_reads_back_as_it_was_saved() {
    let piece = WildPiece {
        at: [-20, 71, 40],
        seed: -7,
        shape: 2,
        turns: 3,
        group: "desert".into(),
        look: "desert".into(),
    };
    let mut tag = Compound::new();
    piece.add_additional_save_data(&mut tag);
    assert_eq!(WildPiece::load(&tag), Some(piece));
    assert_eq!(WildPiece::load(&Compound::new()), None);
}

/// A biome of a tag: a vanilla one is a plain string; one of Craftorio Biomes is optional, so that the mod works without it.
fn entry(biome: &serde_json::Value) -> String {
    if let Some(id) = biome.as_str() {
        assert!(!id.starts_with("craftorio_biomes:"), "{id} must be optional");
        return id.to_owned();
    }
    let id = biome["id"].as_str().expect("an id").to_owned();
    assert!(id.starts_with("craftorio_biomes:"), "{id}");
    assert_eq!(biome["required"], false, "{id}");
    id
}

#[test]
fn the_forest_and_the_swamp_have_their_animals_and_craftorio_biomes() {
    let biomes = |id: &str| -> Vec<String> {
        let tag = json(&format!("data/craftorio_idols/tags/worldgen/biome/wild_{id}.json"));
        tag["values"].as_array().unwrap().iter().map(entry).collect()
    };
    let forest = biomes("forest");
    for id in [
        "minecraft:taiga",
        "minecraft:forest",
        "craftorio_biomes:maple_woods",
        "craftorio_biomes:hot_springs",
    ] {
        assert!(forest.iter().any(|b| b == id), "{id}");
    }
    assert!(biomes("swamp").iter().any(|b| b == "craftorio_biomes:bayou"));
    // the twelve others of Craftorio Biomes (part B), and four with no altar
    assert!(
        biomes("snowy")
            .iter()
            .any(|b| b == "craftorio_biomes:snowy_maple_woods")
    );
    assert!(biomes("plains").iter().any(|b| b == "craftorio_biomes:lavender_field"));
    // (no surface altar: the deep altars stand under them too)
    let surface = groups().filter(|group| group.id != "deep");
    let all: Vec<String> = surface.flat_map(|group| biomes(&group.id)).collect();
    for none in ["volcano", "volcanic_plains", "erupting_inferno", "glowing_grotto"] {
        assert!(!all.contains(&format!("craftorio_biomes:{none}")), "{none}");
    }
    let looks = |id: &str| groups().find(|group| group.id == id).map(|group| group.looks.len());
    assert_eq!((looks("forest"), looks("swamp")), (Some(2), Some(2)));
}

#[test]
fn every_group_of_biomes_has_looks_and_materials() {
    let mut seen = BTreeSet::new();
    for group in groups() {
        assert!(!group.looks.is_empty(), "{}", group.id);
        for look in group.looks.keys() {
            assert!(
                group.under(*look).is_some(),
                "{} stands on a block of its own",
                look.name()
            );
        }
        for part in [Part::Floor, Part::Pillar, Part::Slab, Part::Altar, Part::Growth] {
            let found: BTreeSet<String> = (0..100).map(|roll| group.material(part, roll, 64)).collect();
            assert!(!found.contains("") && !found.is_empty());
        }
        let tag = json(&format!(
            "data/craftorio_idols/tags/worldgen/biome/wild_{}.json",
            group.id
        ));
        for biome in tag["values"].as_array().unwrap() {
            let biome = entry(biome);
            // the deep altars stand under every biome of the Overworld, the deep dark aside (src/tests/deep.rs)
            if group.id == "deep" {
                continue;
            }
            assert!(!biome.contains("ocean") && !biome.contains("river"), "{biome}");
            // the End has two altars in the same biomes, half and half
            let twin = group.id == "end_dark";
            assert_eq!(seen.insert(biome.clone()), !twin, "{biome} is in two groups");
        }
        let structure = json(&format!(
            "data/craftorio_idols/worldgen/structure/wild_{}.json",
            group.id
        ));
        assert_eq!(structure["group"], group.id);
    }
    // only the Nether and the caves are too dark: two lights at each altar there
    let lit: Vec<&str> = groups()
        .filter(|g| g.light(Part::Torch).is_some())
        .map(|g| g.id.as_str())
        .collect();
    assert_eq!(lit, ["nether", "deep"]);
    for shape in 0..shapes() {
        let all = blocks(3, shape, 0);
        let lights = all
            .values()
            .filter(|part| matches!(part, Part::Lantern | Part::Hanging | Part::Torch));
        assert_eq!(lights.count(), 2, "shape {shape}");
    }
    let looks = |id: &str| {
        group(id)
            .unwrap()
            .looks
            .keys()
            .map(|look| look.name())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ["plains", "mountain", "snowy", "nether"].map(looks),
        [
            vec!["mossy_cow", "pig", "mossy_sheep"],
            vec!["goat"],
            vec!["polar_bear"],
            vec!["nether", "piglin_blackstone"]
        ]
    );
    let set = json("data/craftorio_idols/worldgen/structure_set/wild_overworld.json");
    assert_eq!(set["placement"]["horizon:min_distance_from_world_origin"], 512);
    // plains, mountain, snowy, forest and desert; the swamp has a set of its own (src/tests/swamp.rs)
    assert_eq!(set["structures"].as_array().unwrap().len(), 5);
}

#[test]
fn every_kind_of_village_has_one_altar() {
    let dir = "data/craftorio_idols";
    // a template is stored without compression: its names are in it
    let has = |file: &str, texts: &[&str]| {
        let bytes = std::fs::read(format!("{ROOT}/{dir}/structure/{file}.nbt")).expect("a template");
        let found = |text: &&str| bytes.windows(text.len()).any(|part| part == text.as_bytes());
        assert!(texts.iter().all(found), "{file} has {texts:?}");
    };
    let table = json("assets/craftorio_idols/world.json");
    for altar in table["villages"]["altars"].as_array().unwrap() {
        let kind = altar["id"].as_str().unwrap();
        let pool = json(&format!("{dir}/worldgen/template_pool/village/{kind}.json"));
        let elements = pool["elements"].as_array().unwrap();
        let element = &elements[0]["element"];
        assert_eq!((elements.len(), &element["count"]), (1, &1.into()));
        assert_eq!(element["element_type"], "lithostitched:guaranteed");
        assert_eq!(pool["horizon:add_to"][0], format!("minecraft:village/{kind}/houses"));
        has(
            &format!("village/{kind}"),
            &["building_entrance", &format!("village/{kind}_idols")],
        );
        // the idols of the village, each with the block that it stands on
        let idols = json(&format!("{dir}/worldgen/template_pool/village/{kind}_idols.json"));
        let idols = idols["elements"].as_array().unwrap();
        let mut count = 0;
        for group in altar["idols"].as_array().unwrap() {
            let on = group["on"].as_str().unwrap();
            for (look, weight) in group["looks"].as_object().unwrap() {
                let own = group.get("altar").map_or_else(String::new, |_| format!("_{kind}"));
                let file = format!("village/idol/{look}_on_{on}{own}");
                let place = format!("craftorio_idols:{file}");
                let entry = idols
                    .iter()
                    .find(|e| e["element"]["location"] == place)
                    .expect("an element");
                assert_eq!(entry["weight"], *weight);
                count += 1;
                has(
                    &file,
                    &["craftorio_idols:idol", "craftorio_idols:idol_top", "World", on, look],
                );
                assert_eq!(Place::of_look(Style::parse(look).expect("a look")), Place::Village);
            }
        }
        assert_eq!(idols.len(), count);
    }
    for look in ["goat", "creeper", "skeleton", "straw"] {
        assert_eq!(
            Place::of_look(Style::parse(look).unwrap()),
            Place::Wild,
            "{look} is in no village"
        );
    }
}

#[test]
fn a_rare_look_is_as_rare_as_the_table_says() {
    let table = json("assets/craftorio_idols/world.json");
    for altar in table["villages"]["altars"].as_array().unwrap() {
        let mut looks = BTreeMap::new();
        for group in altar["idols"].as_array().unwrap() {
            for (look, weight) in group["looks"].as_object().unwrap() {
                looks.insert(look.clone(), weight.as_u64().unwrap() as u32);
            }
        }
        // the game draws from a pool by the same rule: over many seeds one of 200 villages has the diamond one
        let count = |look: &str| {
            (0..40_000)
                .filter(|n| weighted(&looks, hash(77, [*n, 0, 5])).is_some_and(|l| l == look))
                .count()
        };
        let diamonds = count("villager_diamond");
        assert!((140..=260).contains(&diamonds), "{} {diamonds} of 40000", altar["id"]);
    }
}
