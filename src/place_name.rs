//! The names of places: each idol that nobody named gets one of its own from `assets/craftorio_idols/names/`
//! (`tools/places.py`). No two idols of a world have the same, in any language.

use crate::fit::Language;
use crate::made_name;
use crate::name::Name;
use crate::registry::{Idol, Kind};
use crate::style::Style;
use crate::world::{Place, groups};
use craftorio_ui::text::resolve;
use std::collections::HashSet;
use std::sync::LazyLock;

/// A name's id, and its text in each language.
pub type Row = (String, String, String, String);

pub struct List {
    pub id: &'static str,
    pub rows: Vec<Row>,
}

macro_rules! lists {
    ($($id:literal)*) => {
        [$(($id, include_str!(concat!("../assets/craftorio_idols/names/", $id, ".json")))),*]
    };
}

pub static LISTS: LazyLock<Vec<List>> = LazyLock::new(|| {
    let files = lists!("home" "village" "meadow" "mountain" "snowy" "desert" "swamp" "nether" "end" "dungeon");
    let list = |(id, text)| List {
        id,
        rows: serde_json::from_str(text).expect("a list of names"),
    };
    files.into_iter().map(list).collect()
});

/// The lists of the world's idols, by how the name of a look or of its group in `world.json` begins. All others stand in
/// meadows.
const LANDS: [(&str, &str); 11] = [
    ("village", "village"),
    ("weaponsmith", "village"),
    ("mountain", "mountain"),
    ("snowy", "snowy"),
    ("desert", "desert"),
    ("nether", "nether"),
    ("end", "end"),
    ("witch", "swamp"),
    ("swamp", "swamp"),
    ("creeper", "dungeon"),
    ("skeleton", "dungeon"),
];

fn land(style: Style) -> &'static str {
    if Place::of_look(style) == Place::Village {
        return "village";
    }
    let group = groups().find(|group| group.looks.contains_key(&style));
    let words = [style.name(), group.map_or("", |group| &group.id)];
    let found = LANDS
        .iter()
        .find(|(begin, _)| words.iter().any(|word| word.starts_with(begin)));
    found.map_or("meadow", |(_, list)| list)
}

/// The list of an idol's names. An idol that a player placed is at a home.
pub fn list(idol: &Idol) -> &'static List {
    let id = if idol.placer.is_some() {
        "home"
    } else {
        land(idol.style)
    };
    LISTS.iter().find(|list| list.id == id).expect("a list for each land")
}

/// An idol that must get the name of a place.
pub fn missing(idol: &Idol) -> bool {
    idol.kind == Kind::Player && idol.name.is_look()
}

/// Only the letters and the numbers: "Old Mill" and "old mill!" are the same name.
fn bare(text: &str) -> String {
    let text = text.to_lowercase().replace('ё', "е");
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

fn texts(name: &Name) -> impl Iterator<Item = String> {
    let label = name.label();
    Language::ALL.into_iter().map(move |lang| bare(&resolve(&lang, &label)))
}

/// The names that idols have, as players of each language read them.
#[derive(Default)]
pub struct Taken(HashSet<String>);

impl Taken {
    pub fn of<'a>(names: impl IntoIterator<Item = &'a Name>) -> Taken {
        let mut taken = Taken::default();
        names.into_iter().for_each(|name| taken.add(name));
        taken
    }

    /// Every name of the lists.
    pub fn listed() -> Taken {
        let rows = LISTS.iter().flat_map(|list| &list.rows);
        let names: Vec<Name> = rows.map(|row| Name::of_place(&row.0, 1)).collect();
        Taken::of(&names)
    }

    pub fn add(&mut self, name: &Name) {
        self.0.extend(texts(name));
    }

    pub fn has(&self, name: &Name) -> bool {
        texts(name).any(|text| self.0.contains(&text))
    }

    /// A name for `idol` that no other idol has: one of its list; when all of them are in use, one made of two parts; and
    /// only when these are in use too, one of the list with a number.
    pub fn free(&self, idol: &Idol) -> Name {
        let list = list(idol);
        let free = |names: Vec<Name>| -> Vec<Name> { names.into_iter().filter(|name| !self.has(name)).collect() };
        let listed = |count| list.rows.iter().map(|row| Name::of_place(&row.0, count)).collect();
        let mut names = free(listed(1));
        if names.is_empty() {
            names = free(made_name::good(list.id).to_vec());
        }
        let mut count = 1;
        while names.is_empty() {
            count += 1;
            names = free(listed(count));
        }
        names.swap_remove(number(idol) as usize % names.len())
    }
}

/// A number made from the idol's place (FNV-1a).
fn number(idol: &Idol) -> u32 {
    let place = idol.pos.iter().flat_map(|at| at.to_le_bytes());
    let hash = place.chain(idol.dimension.bytes()).fold(0x811C_9DC5_u32, |hash, byte| {
        (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
    });
    hash ^ hash >> 15
}
