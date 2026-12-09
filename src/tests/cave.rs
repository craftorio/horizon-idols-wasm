//! The altar of the Nether: on the floor of a big cave, after the features that would bury it.

use super::json;
use crate::wild::place::{AWAY, Ground, YARD, around, spot};
use crate::world::group;
use mod_api::{NoiseBlock, NoiseColumn};

use NoiseBlock::{Air, Lava, Solid};

/// A column from y 0: each kind of block up to a height.
fn column(layers: &[(NoiseBlock, i32)]) -> NoiseColumn {
    let mut blocks = Vec::new();
    for (block, to) in layers {
        blocks.resize(*to as usize, *block);
    }
    NoiseColumn::new(0, blocks)
}

/// A big cave with its floor at 50, everywhere.
fn big(_: i32, _: i32) -> NoiseColumn {
    column(&[(Solid, 20), (Lava, 32), (Solid, 50), (Air, 70), (Solid, 128)])
}

/// The big cave, and over its middle a pocket in the rock with its floor at 80, as wide as `wide`.
fn pocket(wide: i32) -> impl Fn(i32, i32) -> NoiseColumn {
    move |x, z| {
        if x.abs().max(z.abs()) <= wide {
            column(&[
                (Solid, 20),
                (Lava, 32),
                (Solid, 50),
                (Air, 70),
                (Solid, 80),
                (Air, 90),
                (Solid, 128),
            ])
        } else {
            big(x, z)
        }
    }
}

fn at(cave: &dyn Fn(i32, i32) -> NoiseColumn, pick: usize) -> Option<i32> {
    spot(
        Ground::Cave,
        group("nether").unwrap().depth(),
        [0, 0],
        32,
        &mut |x, z| cave(x, z),
        &mut |n| pick % n,
    )
}

#[test]
fn a_nether_altar_stands_on_the_floor_of_a_big_cave() {
    assert_eq!(at(&big, 0), Some(50));
    // over the floor, a pocket as wide as the altar: every pick takes the floor of the cave, not the pocket
    for pick in 0..4 {
        assert_eq!(at(&pocket(YARD - 1), pick), Some(50), "pick {pick}");
    }
    // a pocket as wide as the yard is a cave of its own; both floors are good, and the pick chooses
    let both: Vec<_> = (0..2).map(|pick| at(&pocket(YARD), pick)).collect();
    assert_eq!(both, [Some(50), Some(80)]);
}

#[test]
fn a_nether_altar_needs_room_round_it() {
    // rock that comes down to the floor at some points of the yard
    let walls = |count: usize| {
        move |x: i32, z: i32| {
            let way = [x.signum(), z.signum()];
            let ways = [[1, 0], [1, 1], [0, 1], [-1, 1], [-1, 0]];
            let wall = x.abs().max(z.abs()) == YARD && ways[..count].contains(&way);
            if wall { column(&[(Solid, 128)]) } else { big(x, z) }
        }
    };
    assert_eq!(at(&walls(2), 0), Some(50), "two walls are a cave's edge");
    assert_eq!(at(&walls(3), 0), None, "three walls are a hole");
    // a step at a point next to the altar is too high
    let step = |x: i32, z: i32| {
        if [x, z] == [3, 0] {
            column(&[(Solid, 53), (Air, 70), (Solid, 128)])
        } else {
            big(x, z)
        }
    };
    assert_eq!(at(&step, 0), None);
    // a low roof over the yard: no room to stand there
    let low = |x: i32, z: i32| {
        if x.abs().max(z.abs()) == YARD {
            column(&[(Solid, 50), (Air, 55), (Solid, 128)])
        } else {
            big(x, z)
        }
    };
    assert_eq!(at(&low, 0), None);
}

#[test]
fn a_nether_altar_comes_after_the_features_and_clears_its_yard() {
    let structure = json("data/craftorio_idols/worldgen/structure/wild_nether.json");
    assert_eq!(structure["step"], "top_layer_modification");
    let clear = group("nether").unwrap().clear();
    for block in [
        "basalt",
        "fire",
        "crimson_stem",
        "warped_wart_block",
        "weeping_vines_plant",
    ] {
        assert!(clear.contains(&format!("minecraft:{block}")), "{block}");
    }
    // the rock and the altar's own blocks stay
    for block in [
        "netherrack",
        "blackstone",
        "polished_blackstone_bricks",
        "nether_bricks",
        "lava",
    ] {
        assert!(!clear.contains(&format!("minecraft:{block}")), "{block}");
    }
    // the altars of the Overworld and the End stay where they were, and clear nothing
    for id in ["plains", "end"] {
        let structure = json(&format!("data/craftorio_idols/worldgen/structure/wild_{id}.json"));
        assert_eq!(structure["step"], "surface_structures");
        assert!(group(id).unwrap().clear().is_empty());
    }
}

#[test]
fn a_nether_altar_keeps_away_from_the_basalt_deltas() {
    // their columns grow into the next chunks, after the altar's own chunk is done: no altar there, nor near
    let tag = json("data/craftorio_idols/tags/worldgen/biome/wild_nether.json");
    let biomes: Vec<&str> = tag["values"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b.as_str().unwrap())
        .collect();
    assert_eq!(
        biomes,
        [
            "minecraft:nether_wastes",
            "minecraft:soul_sand_valley",
            "minecraft:crimson_forest",
            "minecraft:warped_forest"
        ]
    );
    // the biome is asked at the middle and on three rings, at the floor and over it
    let points: Vec<[i32; 3]> = around([100, -50], 60).collect();
    assert_eq!(points.len(), 25 * 3);
    assert!(points.contains(&[100, 60, -50]) && points.contains(&[100, 68, -50]));
    let far = points.iter().map(|[x, _, z]| (x - 100).abs().max((z + 50).abs())).max();
    assert_eq!(far, Some(AWAY));
    assert!(points.contains(&[100 - AWAY, 64, -50 + AWAY]));
}
