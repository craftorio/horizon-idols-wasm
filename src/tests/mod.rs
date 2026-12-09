//! Tests without the game: the rules, the generated files, the models and the language files.

mod access;
mod cave;
mod charging;
mod content;
mod deep;
mod experience;
mod faces;
mod flow;
mod forwards;
mod generated;
mod lists;
mod made_names;
mod models;
mod names;
mod plants;
mod pocket;
mod pocket_menu;
mod pour;
mod rare_looks;
mod rename;
mod rules;
mod size;
mod spot;
mod swamp;
mod vanish;
mod wild;

use crate::name::Name;
use crate::registry::{Idol, Kind};
use crate::style::Style;
use std::path::Path;
use std::sync::LazyLock;

pub const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A JSON file of the repository.
pub fn json(rel: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(Path::new(ROOT).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The looks of the mod: the names of their models and their heads.
static IDOLS: LazyLock<Vec<(String, String)>> = LazyLock::new(|| {
    let looks = json("assets/craftorio_idols/looks.json");
    let text = |look: &serde_json::Value, key: &str| look[key].as_str().unwrap().to_owned();
    let all = looks.as_array().unwrap().iter();
    all.map(|look| (format!("{}_idol", text(look, "id")), text(look, "head")))
        .collect()
});

pub fn idols() -> impl Iterator<Item = &'static str> {
    IDOLS.iter().map(|(idol, _)| idol.as_str())
}

pub fn head(idol: &str) -> &'static str {
    &IDOLS.iter().find(|(name, _)| name == idol).unwrap().1
}
/// The blocks.
pub const BLOCKS: [&str; 3] = ["idol", "global_idol", "departure_idol"];

/// The steps of the charge, and the ending of the models of each.
pub const STEPS: [(&str, &str); 5] = [("c0", "_c0"), ("c1", "_c1"), ("c2", "_c2"), ("c3", "_c3"), ("c4", "")];

/// An idol of `kind` in the Overworld.
pub fn idol(id: u32, kind: Kind) -> Idol {
    Idol {
        id,
        kind,
        dimension: "minecraft:overworld".into(),
        pos: [1, 64, 1],
        front: "north".into(),
        style: Style::default(),
        placer: None,
        name: Name::of_look(Style::default()),
    }
}
