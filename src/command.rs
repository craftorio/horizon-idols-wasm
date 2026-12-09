//! `/idols`, for operators and the console (design D10): the usages, what an invocation asks, and the fixed answers.
//! Craftorio Spawn runs `idols place` from the console and reads the answer.

use crate::arrive::side;
use crate::name::Name;
use crate::registry::{Idol, Kind};
use crate::style::Style;

pub const USAGES: [&str; 3] = [
    "idols place <kind:word> <pos:block_pos> <front:word> [style:word] [name:word]",
    "idols list",
    "idols rename <id:integer> <name:text>",
];

/// What `/idols place` asks. `front`: where the idol looks.
#[derive(Clone, Debug, PartialEq)]
pub struct Order {
    pub kind: Kind,
    pub front: String,
    /// None: the biome's.
    pub style: Option<Style>,
    /// A translation key; none: the default name.
    pub key: Option<String>,
}

impl Order {
    pub fn parse(kind: &str, front: &str, style: Option<&str>, key: Option<&str>) -> Result<Order, String> {
        let names = || Style::all().map(Style::name).collect::<Vec<_>>().join(", ");
        let kind = Kind::parse(kind).ok_or_else(|| format!("no kind {kind}: player, global or departure"))?;
        // an admin idol has no styles: Craftorio Spawn may name one that is gone
        let style = style.filter(|_| kind == Kind::Player);
        Ok(Order {
            kind,
            front: side(front)
                .map(str::to_owned)
                .ok_or_else(|| format!("no side {front}: north, east, south or west"))?,
            style: style
                .map(|style| Style::parse(style).ok_or_else(|| format!("no style {style}: {}", names())))
                .transpose()?,
            key: key.map(str::to_owned),
        })
    }

    /// The state of the lower half. An admin idol has no styles; an idol of the world gets emeralds at its first use.
    pub fn state(&self, style: Style) -> String {
        let (block, front) = (self.kind.block(), &self.front);
        match self.kind {
            Kind::Player => format!("{block}[charge=c2,facing={front},style={}]", style.name()),
            _ => format!("{block}[facing={front}]"),
        }
    }

    pub fn name(&self, style: Style) -> Name {
        match &self.key {
            Some(key) => Name::Key {
                key: key.clone(),
                args: Vec::new(),
            },
            None => Name::of(self.kind, style),
        }
    }
}

/// `at 3 70 -8`.
fn place(idol: &Idol) -> String {
    let [x, y, z] = idol.pos;
    format!("at {x} {y} {z} in {}", idol.dimension)
}

pub fn placed(idol: &Idol) -> String {
    format!("Idol {} placed {}", idol.id, place(idol))
}

pub fn there(idol: &Idol) -> String {
    format!("Idol {} is already there, {}", idol.id, place(idol))
}

/// A line of `/idols list`.
pub fn line(idol: &Idol) -> String {
    let name = match &idol.name {
        Name::Text { text } => text.clone(),
        Name::Key { key, args } => format!("{key} {}", args.join(" ")),
    };
    format!("{}: {} ({:?}) {}", idol.id, name.trim_end(), idol.kind, place(idol))
}
