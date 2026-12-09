//! The styles of an idol (its looks): the rows of `assets/craftorio_idols/looks.json`, which the generator of the art
//! reads too. A style is a value of the block state `style`. A new one costs a row and its art (design D1).
//! `world.json` says where the world has a style (a crafted idol is always the straw one).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Row {
    id: String,
    /// Its own particles, in place of the portal's and the enchanting table's.
    #[serde(default)]
    particle: Option<String>,
}

const TABLE: &str = include_str!("../assets/craftorio_idols/looks.json");
static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| serde_json::from_str(TABLE).expect("looks.json is a list of looks"));

/// A row of the table. The default is the first one, the straw idol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Style(u16);

impl Style {
    pub fn all() -> impl Iterator<Item = Style> {
        (0..ROWS.len() as u16).map(Style)
    }

    /// The value of the block state.
    pub fn name(self) -> &'static str {
        &ROWS[usize::from(self.0)].id
    }

    /// The particle of the look, when it has one of its own.
    pub fn particle(self) -> Option<&'static str> {
        ROWS[usize::from(self.0)].particle.as_deref()
    }

    pub fn parse(name: &str) -> Option<Style> {
        Style::all().find(|style| style.name() == name)
    }
}

impl Serialize for Style {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.serialize_str(self.name())
    }
}

/// A style that this version does not know is the straw one.
impl<'de> Deserialize<'de> for Style {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Style, D::Error> {
        Ok(Style::parse(&String::deserialize(from)?).unwrap_or_default())
    }
}
