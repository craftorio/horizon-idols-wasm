//! The idols that the world has, which nobody placed: `assets/craftorio_idols/world.json`, which the generator of the data
//! reads too.

use crate::style::Style;
use crate::wild::altar::Part;
use crate::wild::place::{Depth, Ground};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Table {
    crafted: Style,
    villages: Villages,
    wild: Wild,
}

#[derive(Deserialize)]
struct Wild {
    sets: BTreeMap<String, Set>,
    groups: Vec<Group>,
}

#[derive(Deserialize)]
struct Set {
    ground: Ground,
    /// The heights of a cave's floor, both ends in (`[low, high]`).
    #[serde(default)]
    depth: Depth,
    /// What the features grow (the Nether's basalt and fungi, the swamps' trees), which the altar clears from its yard:
    /// it is placed after them.
    #[serde(default)]
    clear: Vec<String>,
}

/// Materials, each as often as its number says. No `minecraft:`.
type Materials = BTreeMap<String, u32>;

/// A group of biomes: the looks of its idols, and what their altars are made of.
#[derive(Deserialize)]
pub struct Group {
    pub id: String,
    set: String,
    pub looks: BTreeMap<Style, u32>,
    floor: Materials,
    pillar: Materials,
    slab: Materials,
    /// Other stones under y 0, where the deepslate is.
    #[serde(default)]
    below_zero: Option<Stones>,
    /// The block under each look: an idol fits what it stands on.
    altar: BTreeMap<Style, String>,
    growth: Materials,
    /// The lights, where it is too dark without them.
    #[serde(default)]
    lights: BTreeMap<Part, String>,
}

/// The stones of the floor, the pillars and the slabs.
#[derive(Deserialize)]
struct Stones {
    floor: Materials,
    pillar: Materials,
    slab: Materials,
}

impl Group {
    pub fn ground(&self) -> Ground {
        WORLD.wild.sets[&self.set].ground
    }

    /// The heights of the floor of a cave altar; `None`: any.
    pub fn depth(&self) -> Depth {
        WORLD.wild.sets[&self.set].depth
    }

    /// The heights where the start asks for the biome: the set's depth in the world's.
    pub fn biome_heights(&self, min: i32, max: i32) -> [i32; 2] {
        self.depth()
            .map_or([min, max], |[low, high]| [low.max(min), high.min(max)])
    }

    /// The blocks that the altar clears from its yard. No `minecraft:` in the table; a block of another mod has its
    /// own namespace, and a world without that mod has no such block to clear.
    pub fn clear(&self) -> Vec<String> {
        let names = WORLD.wild.sets[&self.set].clear.iter();
        names
            .map(|name| {
                if name.contains(':') {
                    name.clone()
                } else {
                    format!("minecraft:{name}")
                }
            })
            .collect()
    }

    /// The biome tag of the group.
    pub fn tag(&self) -> String {
        format!("{}:wild_{}", crate::NAMESPACE, self.id)
    }

    /// The names of all its blocks.
    pub fn blocks(&self) -> Vec<String> {
        let deep = self.below_zero.iter().flat_map(|s| [&s.floor, &s.pillar, &s.slab]);
        let all = [&self.floor, &self.pillar, &self.slab, &self.growth];
        let names = all
            .into_iter()
            .chain(deep)
            .flat_map(|materials| materials.keys())
            .chain(self.altar.values())
            .chain(self.lights.values());
        names
            .map(|state| format!("minecraft:{}", state.split('[').next().unwrap_or(state)))
            .collect()
    }

    /// A look of the list, by a random number.
    pub fn look(&self, roll: u32) -> Style {
        *weighted(&self.looks, roll).unwrap_or(&Style::default())
    }

    /// The block under an idol.
    pub fn under(&self, look: Style) -> Option<String> {
        self.altar.get(&look).map(|block| format!("minecraft:{block}"))
    }

    /// The block of a light; none where the group has no lights.
    pub fn light(&self, part: Part) -> Option<String> {
        self.lights.get(&part).map(|state| format!("minecraft:{state}"))
    }

    /// The material of a part at the height `y`, by a random number.
    pub fn material(&self, part: Part, roll: u32, y: i32) -> String {
        let deep = self.below_zero.as_ref().filter(|_| y < 0);
        let materials = match (part, deep) {
            (Part::Growth, _) => &self.growth,
            (Part::Pillar, Some(stones)) => &stones.pillar,
            (Part::Slab, Some(stones)) => &stones.slab,
            (_, Some(stones)) => &stones.floor,
            (Part::Pillar, None) => &self.pillar,
            (Part::Slab, None) => &self.slab,
            (_, None) => &self.floor,
        };
        weighted(materials, roll).map_or_else(String::new, |state| format!("minecraft:{state}"))
    }
}

/// An entry of a list, each as often as its number says.
pub fn weighted<K>(list: &BTreeMap<K, u32>, roll: u32) -> Option<&K> {
    let mut at = roll % list.values().sum::<u32>().max(1);
    list.iter()
        .find(|(_, often)| {
            let found = at < **often;
            at = at.saturating_sub(**often);
            found
        })
        .map(|(entry, _)| entry)
}

pub fn groups() -> impl Iterator<Item = &'static Group> {
    WORLD.wild.groups.iter()
}

pub fn group(id: &str) -> Option<&'static Group> {
    groups().find(|group| group.id == id)
}

#[derive(Deserialize)]
struct Villages {
    altars: Vec<VillageAltar>,
}

#[derive(Deserialize)]
struct VillageAltar {
    idols: Vec<Idols>,
}

/// The looks that stand on one block, each as often as its number says.
#[derive(Deserialize)]
struct Idols {
    looks: BTreeMap<Style, u32>,
}

const TABLE: &str = include_str!("../assets/craftorio_idols/world.json");
static WORLD: LazyLock<Table> = LazyLock::new(|| serde_json::from_str(TABLE).expect("world.json is a table"));

/// The look that players craft.
pub fn crafted() -> Style {
    WORLD.crafted
}

/// Where the world has an idol. World generation writes it into the idol's data; a swap does not change it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Village,
    Wild,
}

impl Place {
    /// The value in the saved data.
    pub fn name(self) -> &'static str {
        match self {
            Place::Village => "village",
            Place::Wild => "wild",
        }
    }

    /// An idol with no mark is a wild one.
    pub fn parse(name: &str) -> Place {
        if name == "village" { Place::Village } else { Place::Wild }
    }

    /// Where an idol that an operator puts into the world belongs: the looks of the villages are theirs.
    pub fn of_look(style: Style) -> Place {
        let mut idols = WORLD.villages.altars.iter().flat_map(|altar| altar.idols.iter());
        if idols.any(|idols| idols.looks.contains_key(&style)) {
            Place::Village
        } else {
            Place::Wild
        }
    }
}

/// The emeralds that an idol of the world has at its first use.
pub const EMERALDS: u32 = 3;
