//! Every idol of the world, in all dimensions (design D2): one file in the world's data folder for this mod.

use crate::name::Name;
use crate::place_name::{self, Taken};
use crate::style::Style;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The file (`<world>/horizon-mod-data/craftorio_idols/idols.json`), and where a file that cannot be read is kept.
pub const FILE: &str = "idols.json";
pub const BAD_FILE: &str = "idols.json.bad";
/// The format that this mod writes.
const VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Players craft it and learn it.
    Player,
    /// Every player knows it, and a jump to it is free.
    Global,
    /// Players leave from it; nobody travels to it.
    Departure,
}

/// The block of every idol's upper half: only an outline. The lower half draws the idol.
pub const TOP: &str = "craftorio_idols:idol_top";

impl Kind {
    pub const ALL: [Kind; 3] = [Kind::Player, Kind::Global, Kind::Departure];

    /// The block's id.
    pub fn block(self) -> &'static str {
        match self {
            Kind::Player => "craftorio_idols:idol",
            Kind::Global => "craftorio_idols:global_idol",
            Kind::Departure => "craftorio_idols:departure_idol",
        }
    }

    /// The icon of an idol in the list: an admin idol has one look of its own (`admin.json`).
    pub fn icon(self, style: Style) -> &'static str {
        match self {
            Kind::Player => style.name(),
            Kind::Global => "steve",
            Kind::Departure => "alex",
        }
    }

    pub fn of_block(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.block() == id)
    }

    /// The kind as the admin command names it.
    pub fn parse(name: &str) -> Option<Kind> {
        Some(match name {
            "player" => Kind::Player,
            "global" => Kind::Global,
            "departure" => Kind::Departure,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Idol {
    /// Given by the registry; an id is never used again.
    #[serde(default)]
    pub id: u32,
    pub kind: Kind,
    pub dimension: String,
    /// The lower half.
    pub pos: [i32; 3],
    /// Where the face looks: `north`, `east`, `south` or `west`.
    pub front: String,
    pub style: Style,
    /// The player who placed it; none for an idol of the server.
    #[serde(default)]
    pub placer: Option<u128>,
    pub name: Name,
}

#[derive(Debug, Default, PartialEq)]
pub struct Registry {
    last: u32,
    idols: BTreeMap<u32, Idol>,
}

#[derive(Deserialize, Serialize)]
struct Saved {
    version: u32,
    last: u32,
    idols: Vec<Idol>,
}

impl Registry {
    pub fn get(&self, id: u32) -> Option<&Idol> {
        self.idols.get(&id)
    }

    pub fn all(&self) -> impl Iterator<Item = &Idol> {
        self.idols.values()
    }

    /// The idol whose lower half is at `pos`.
    pub fn at(&self, dimension: &str, pos: [i32; 3]) -> Option<&Idol> {
        self.all().find(|idol| idol.pos == pos && idol.dimension == dimension)
    }

    /// Adds an idol and gives it an id, and the name of a place when nobody named it. An older idol at the same place goes.
    pub fn add(&mut self, idol: Idol) -> u32 {
        self.remove_at(&idol.dimension, idol.pos);
        self.last += 1;
        let id = self.last;
        self.idols.insert(id, Idol { id, ..idol });
        self.name_places();
        self.give_way(id);
        id
    }

    /// Removes the idol whose lower half was at `pos`.
    pub fn remove_at(&mut self, dimension: &str, pos: [i32; 3]) -> bool {
        let id = self.at(dimension, pos).map(|idol| idol.id);
        id.is_some_and(|id| self.idols.remove(&id).is_some())
    }

    pub fn rename(&mut self, id: u32, name: Name) -> bool {
        let idol = self.idols.get_mut(&id);
        let done = idol.map(|idol| idol.name = name).is_some();
        self.give_way(id);
        done
    }

    /// Gives each player idol that nobody named the name of a place.
    fn name_places(&mut self) {
        if self.idols.values().any(place_name::missing) {
            let mut taken = Taken::of(self.idols.values().map(|idol| &idol.name));
            for idol in self.idols.values_mut().filter(|idol| place_name::missing(idol)) {
                idol.name = taken.free(idol);
                taken.add(&idol.name);
            }
        }
    }

    /// A name that a player gave wins: an idol that has the same one from the lists gets another.
    fn give_way(&mut self, id: u32) {
        let given = self.idols.get(&id).filter(|idol| !idol.name.is_place());
        let Some(given) = given.map(|idol| Taken::of([&idol.name])) else {
            return;
        };
        let same = |idol: &Idol| idol.id != id && idol.name.is_place() && given.has(&idol.name);
        let ids: Vec<u32> = self.all().filter(|idol| same(idol)).map(|idol| idol.id).collect();
        for id in ids {
            let taken = Taken::of(self.idols.values().map(|idol| &idol.name));
            if let Some(idol) = self.idols.get_mut(&id) {
                idol.name = taken.free(idol);
            }
        }
    }

    /// The idol has another look; its name and all else stay.
    pub fn set_look(&mut self, id: u32, style: Style) -> bool {
        let idol = self.idols.get_mut(&id);
        idol.map(|idol| idol.style = style).is_some()
    }

    pub fn to_text(&self) -> String {
        serde_json::to_string_pretty(&Saved {
            version: VERSION,
            last: self.last,
            idols: self.all().cloned().collect(),
        })
        .unwrap_or_default()
    }

    pub fn from_text(text: &str) -> Result<Registry, String> {
        let saved: Saved = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if saved.version != VERSION {
            return Err(format!("version {}, this mod reads {VERSION}", saved.version));
        }
        let most = saved.idols.iter().map(|idol| idol.id).max().unwrap_or(0);
        let mut registry = Registry {
            last: saved.last.max(most),
            idols: saved
                .idols
                .into_iter()
                .map(|idol| {
                    let name = idol.name.clone().renewed();
                    (idol.id, Idol { name, ..idol })
                })
                .collect(),
        };
        registry.name_places();
        Ok(registry)
    }
}
