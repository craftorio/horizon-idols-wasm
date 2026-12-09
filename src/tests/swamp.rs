//! The altar of the swamp: after the trees, with a clear yard, and a set of its own.

use super::json;
use crate::wild::place::YARD;
use crate::wild::yard::{Fill, HIGH, cells, fill};
use crate::world::group;

#[test]
fn an_altar_of_the_swamp_comes_after_the_trees_and_clears_its_yard() {
    let structure = json("data/craftorio_idols/worldgen/structure/wild_swamp.json");
    assert_eq!(structure["step"], "top_layer_modification");
    let clear = group("swamp").unwrap().clear();
    for block in [
        "minecraft:mangrove_log",
        "minecraft:mangrove_roots",
        "minecraft:muddy_mangrove_roots",
        "minecraft:mangrove_leaves",
        "minecraft:mangrove_propagule",
        "minecraft:vine",
        "minecraft:moss_carpet",
        "minecraft:oak_leaves",
        "minecraft:short_grass",
        // the bayou's willows, when Craftorio Biomes is there
        "craftorio_biomes:willow_log",
        "craftorio_biomes:willow_leaves",
    ] {
        assert!(clear.iter().any(|one| one == block), "{block}");
    }
    // the ground, the water and the altar's own stones stay
    for block in [
        "mud",
        "grass_block",
        "dirt",
        "clay",
        "water",
        "lily_pad",
        "mud_bricks",
        "packed_mud",
        "mossy_cobblestone",
    ] {
        assert!(!clear.contains(&format!("minecraft:{block}")), "{block}");
    }
    // the forest keeps its trees: its altar comes where it did
    let forest = json("data/craftorio_idols/worldgen/structure/wild_forest.json");
    assert_eq!(forest["step"], "surface_structures");
    assert!(group("forest").unwrap().clear().is_empty());
}

#[test]
fn a_root_in_the_water_leaves_its_water_at_the_height_of_the_floor() {
    let clear = group("swamp").unwrap().clear();
    let roots = "minecraft:mangrove_roots";
    assert_eq!(fill(&clear, roots, true, 0), Some(Fill::Water));
    assert_eq!(fill(&clear, roots, false, 0), Some(Fill::Air));
    // over the floor the yard is open, waterlogged or not: the idol's front can be reached
    assert_eq!(fill(&clear, roots, true, 1), Some(Fill::Air));
    assert_eq!(fill(&clear, "minecraft:mangrove_leaves", true, 5), Some(Fill::Air));
    assert_eq!(fill(&clear, "minecraft:mud", false, 0), None);
}

#[test]
fn the_yard_is_round_and_higher_than_the_idol() {
    let all: Vec<[i32; 3]> = cells().collect();
    // never under the floor: the ground stays
    assert_eq!(all.iter().map(|[_, up, _]| *up).min(), Some(0));
    // the altar is 6 high; the crown of a mangrove over it goes too
    assert_eq!(all.iter().map(|[_, up, _]| *up).max(), Some(HIGH - 1));
    const { assert!(HIGH >= 8) };
    assert!(all.contains(&[YARD, 0, 0]) && all.contains(&[0, 3, -YARD]));
    assert!(!all.contains(&[YARD, 0, YARD]), "a corner is out of the circle");
}

#[test]
fn the_swamp_has_a_set_of_its_own_and_the_others_keep_theirs() {
    let set = json("data/craftorio_idols/worldgen/structure_set/wild_swamp.json");
    let placement = &set["placement"];
    assert_eq!(set["structures"][0]["structure"], "craftorio_idols:wild_swamp");
    assert_eq!(set["structures"].as_array().unwrap().len(), 1);
    // its own places: a salt that no other set has
    assert_eq!(placement["salt"], 1405330130);
    assert_eq!(placement["horizon:min_distance_from_world_origin"], 512);
    assert_eq!(
        placement["horizon:exclusion_zone"]["other_sets"][0],
        "minecraft:villages"
    );
    let spacing = placement["spacing"].as_i64().unwrap();
    // denser than the other groups (swamps are rare), still one altar for a swamp at most, mostly
    assert!((8..20).contains(&spacing), "{spacing}");
    let overworld = json("data/craftorio_idols/worldgen/structure_set/wild_overworld.json")["placement"].clone();
    let numbers = ["salt", "spacing", "separation"].map(|key| overworld[key].as_i64());
    assert_eq!(numbers, [Some(1405330127), Some(20), Some(9)]);
}
