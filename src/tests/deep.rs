//! The altars of the deep: on the floor of a big cave of the Overworld, from y -40 to y 24, with the creeper and the
//! skeleton.

use super::json;
use crate::game::wild::{WildPiece, WildType};
use crate::style::Style;
use crate::wild::altar::Part;
use crate::wild::place::{Ground, floors, spot};
use crate::world::{Place, group, groups};
use mod_api::{
    BiomeId, BlockMetadata, ChunkPos, Compound, GenerationContext, HeightmapType, NoiseBlock, NoiseColumn,
    StructureRandom, StructureType, Tag,
};
use std::collections::BTreeSet;
use std::sync::Arc;

use NoiseBlock::{Air, Lava, Solid, Water};

/// The five looks of the deep.
const LOOKS: [&str; 5] = [
    "skeleton_deepslate",
    "creeper_deepslate",
    "skeleton_bone",
    "skeleton",
    "creeper",
];

/// A column of the Overworld from y -64: each kind of block up to a height.
fn column(layers: &[(NoiseBlock, i32)]) -> NoiseColumn {
    let mut blocks = Vec::new();
    for (block, to) in layers {
        blocks.resize((to + 64) as usize, *block);
    }
    NoiseColumn::new(-64, blocks)
}

/// The Overworld with a big cave whose floor is at `floor`, 12 blocks high.
fn cave(floor: i32) -> NoiseColumn {
    column(&[(Solid, floor), (Air, floor + 12), (Solid, 70), (Air, 320)])
}

#[test]
fn a_deep_altar_stands_in_a_cave_from_minus_40_to_24() {
    let deep = group("deep").unwrap();
    assert_eq!((deep.ground(), deep.depth()), (Ground::Cave, Some([-40, 24])));
    let found = |floor: i32| floors(Ground::Cave, deep.depth(), &cave(floor));
    assert_eq!(found(-40), [-40]);
    assert_eq!(found(24), [24]);
    assert!(found(-41).is_empty() && found(25).is_empty(), "out of the heights");
    // over the surface, the sky is not a cave; a cave of water or of lava is not one either
    assert!(floors(Ground::Cave, deep.depth(), &column(&[(Solid, 20), (Air, 320)])).is_empty());
    for liquid in [Water, Lava] {
        let flooded = column(&[(Solid, 0), (liquid, 12), (Solid, 70), (Air, 320)]);
        assert!(floors(Ground::Cave, deep.depth(), &flooded).is_empty(), "{liquid:?}");
    }
    let mut big = |_, _| cave(-10);
    assert_eq!(
        spot(Ground::Cave, deep.depth(), [0, 0], 63, &mut big, &mut |_| 0),
        Some(-10)
    );
}

#[test]
fn the_nether_keeps_its_heights() {
    // the heights of the constant before the deep altars, 34..100
    assert_eq!(group("nether").unwrap().depth(), Some([34, 99]));
    let nether = |floor: i32| {
        let blocks = [(Solid, floor), (Air, floor + 10), (Solid, 128)];
        let mut out = Vec::new();
        for (block, to) in blocks {
            out.resize(to as usize, block);
        }
        floors(
            Ground::Cave,
            group("nether").unwrap().depth(),
            &NoiseColumn::new(0, out),
        )
    };
    assert_eq!(
        [nether(33), nether(34), nether(99), nether(100)],
        [vec![], vec![34], vec![99], vec![]]
    );
    // a surface group has no depth and asks the whole column for its biome
    assert_eq!(group("plains").unwrap().depth(), None);
    assert_eq!(group("plains").unwrap().biome_heights(-64, 319), [-64, 319]);
    assert_eq!(group("deep").unwrap().biome_heights(-64, 319), [-40, 24]);
}

#[test]
fn the_stone_of_a_deep_altar_follows_its_height() {
    let deep = group("deep").unwrap();
    let stones =
        |part: Part, y: i32| -> BTreeSet<String> { (0..200).map(|roll| deep.material(part, roll, y)).collect() };
    for part in [Part::Floor, Part::Pillar, Part::Slab] {
        assert!(
            stones(part, 0).iter().all(|s| s.contains("cobblestone")),
            "{part:?} at 0"
        );
        assert!(
            stones(part, -1).iter().all(|s| s.contains("deepslate")),
            "{part:?} at -1"
        );
    }
    assert_eq!(stones(Part::Growth, 0), stones(Part::Growth, -30));
    // a group without stones of its own under y 0 has the same at every height
    let plains = group("plains").unwrap();
    for part in [Part::Floor, Part::Pillar, Part::Slab] {
        let at = |y| (0..100).map(|roll| plains.material(part, roll, y)).collect::<Vec<_>>();
        assert_eq!(at(-30), at(70));
    }
    // the block under each look, and two lanterns
    let under = |look: &str| deep.under(Style::parse(look).unwrap()).unwrap();
    assert_eq!(under("skeleton_bone"), "minecraft:bone_block");
    assert_eq!(under("creeper_deepslate"), "minecraft:chiseled_deepslate");
    assert_eq!(under("creeper"), "minecraft:mossy_cobblestone");
    for part in [Part::Lantern, Part::Torch] {
        assert_eq!(deep.light(part).as_deref(), Some("minecraft:lantern"));
    }
    assert_eq!(
        deep.light(Part::Hanging).as_deref(),
        Some("minecraft:lantern[hanging=true]")
    );
}

#[test]
fn the_five_looks_stand_only_in_the_deep() {
    let deep = group("deep").unwrap();
    let names: BTreeSet<&str> = deep.looks.keys().map(|look| look.name()).collect();
    assert_eq!(names, BTreeSet::from(LOOKS));
    let weights: Vec<u32> = LOOKS.map(|look| deep.looks[&Style::parse(look).unwrap()]).to_vec();
    assert_eq!(weights, [4, 4, 3, 2, 2]);
    for other in groups().filter(|group| group.id != "deep") {
        assert!(
            other.looks.keys().all(|look| !LOOKS.contains(&look.name())),
            "{}",
            other.id
        );
    }
    for look in LOOKS {
        assert_eq!(
            Place::of_look(Style::parse(look).unwrap()),
            Place::Wild,
            "{look} is in no village"
        );
    }
    // each look of the table exists
    let all = json("assets/craftorio_idols/looks.json");
    let ids: BTreeSet<&str> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["id"].as_str().unwrap())
        .collect();
    assert!(LOOKS.iter().all(|look| ids.contains(look)));
}

#[test]
fn the_deep_altars_have_a_set_of_their_own() {
    let dir = "data/craftorio_idols/worldgen";
    let set = json(&format!("{dir}/structure_set/wild_deep.json"));
    let placement = &set["placement"];
    assert_eq!(placement["salt"], 1405330131);
    assert_eq!(set["structures"].as_array().unwrap().len(), 1);
    let mut salts = BTreeSet::new();
    for name in ["overworld", "nether", "end", "swamp", "deep"] {
        let set = json(&format!("{dir}/structure_set/wild_{name}.json"));
        assert!(salts.insert(set["placement"]["salt"].as_i64().unwrap()), "{name}");
    }
    let structure = json(&format!("{dir}/structure/wild_deep.json"));
    assert_eq!(structure["step"], "top_layer_modification");
    // no deep altar beside an ancient city (the ring of a cave altar keeps 24 blocks from a biome not in the tag)
    let tag = json("data/craftorio_idols/tags/worldgen/biome/wild_deep.json");
    let text = tag.to_string();
    assert!(!text.contains("deep_dark") && text.contains("minecraft:lush_caves"));
    // nor in the dripstone caves: a big dripstone of the next chunk grows through the ruin after it is built
    assert!(!text.contains("dripstone_caves"));
    let clear = group("deep").unwrap().clear();
    for block in ["pointed_dripstone", "glow_lichen", "cobweb", "moss_carpet"] {
        assert!(clear.contains(&format!("minecraft:{block}")), "{block}");
    }
}

/// A start of the Overworld: the same cave in every column, each biome valid; it writes down the heights it was asked.
struct Start {
    group: &'static str,
    floor: i32,
    asked: Vec<[i32; 2]>,
    draws: i64,
}

impl StructureRandom for Start {
    fn next_int_bound(&mut self, bound: i32) -> i32 {
        self.draws += 1;
        (self.draws * 7919 % i64::from(bound.max(1))) as i32
    }
    fn next_long(&mut self) -> i64 {
        self.draws += 1;
        self.draws
    }
    fn next_float(&mut self) -> f32 {
        0.5
    }
    fn next_double(&mut self) -> f64 {
        0.5
    }
    fn next_boolean(&mut self) -> bool {
        false
    }
}

impl GenerationContext for Start {
    fn metadata(&self) -> &dyn BlockMetadata {
        unimplemented!("a start reads no block")
    }
    fn chunk(&self) -> ChunkPos {
        ChunkPos { x: 40, z: -7 }
    }
    fn seed(&self) -> i64 {
        5
    }
    fn sea_level(&self) -> i32 {
        63
    }
    fn min_y(&self) -> i32 {
        -64
    }
    fn max_y(&self) -> i32 {
        319
    }
    fn random(&mut self) -> &mut dyn StructureRandom {
        self
    }
    fn base_height(&mut self, _: i32, _: i32, _: HeightmapType) -> i32 {
        70
    }
    fn base_columns(&mut self, _: i32, _: i32, _: &[HeightmapType]) -> Vec<Vec<bool>> {
        Vec::new()
    }
    fn noise_column(&mut self, _: i32, _: i32) -> NoiseColumn {
        cave(self.floor)
    }
    fn noise_biome(&mut self, _: [i32; 3]) -> BiomeId {
        unimplemented!("a wild start asks for the biome of a column")
    }
    fn column_has_valid_biome(&mut self, _: i32, _: i32, min_y: i32, max_y: i32) -> bool {
        self.asked.push([min_y, max_y]);
        true
    }
    fn config(&self) -> Arc<Tag> {
        let mut config = Compound::new();
        config.insert("group".into(), Tag::String(self.group.into()));
        Arc::new(Tag::Compound(config))
    }
}

fn start(group: &'static str, floor: i32) -> (Option<WildPiece>, Vec<[i32; 2]>) {
    let mut context = Start {
        group,
        floor,
        asked: Vec::new(),
        draws: 0,
    };
    let found = WildType.find_generation_point(&mut context);
    let piece = found.map(|found| {
        let mut tag = Compound::new();
        found.pieces[0].add_additional_save_data(&mut tag);
        WildPiece::load(&tag).unwrap()
    });
    (piece, context.asked)
}

#[test]
fn a_deep_start_asks_for_its_biome_at_its_heights() {
    let (piece, asked) = start("deep", -10);
    let piece = piece.expect("an altar in the big cave");
    assert_eq!(piece.at[1], -10);
    assert!(LOOKS.contains(&piece.look.as_str()), "{}", piece.look);
    assert_eq!(asked[0], [-40, 24]);
    // the ring round a cave altar asks at its floor and over it
    assert!(
        asked[1..]
            .iter()
            .all(|[low, high]| low == high && (-10..=-2).contains(low))
    );
    // no floor in the heights: no altar
    assert_eq!(start("deep", 30).0, None);
    // a surface group asks the whole column, as before
    assert_eq!(start("plains", -10).1.first(), Some(&[-64, 319]));
}

#[test]
fn every_look_comes_from_somewhere() {
    // the looks that only an operator places (`/idols place`); the README names them
    let only_operators = [
        "nether",
        "villager_oak",
        "villager_sandstone",
        "villager_stone",
        "weaponsmith_oak",
        "weaponsmith_sandstone",
        "weaponsmith_stone",
        "villager_terracotta",
        "weaponsmith_terracotta",
        "cow",
        "sheep",
        "witch",
    ];
    let table = json("assets/craftorio_idols/world.json");
    let mut placed: BTreeSet<String> = groups()
        .flat_map(|g| g.looks.keys().map(|l| l.name().to_owned()))
        .collect();
    placed.insert(table["crafted"].as_str().unwrap().to_owned());
    for altar in table["villages"]["altars"].as_array().unwrap() {
        for idols in altar["idols"].as_array().unwrap() {
            placed.extend(idols["looks"].as_object().unwrap().keys().cloned());
        }
    }
    let all = json("assets/craftorio_idols/looks.json");
    let nowhere: Vec<&str> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|look| look["id"].as_str().unwrap())
        .filter(|id| !placed.contains(*id))
        .collect();
    assert_eq!(nowhere, only_operators);
}
