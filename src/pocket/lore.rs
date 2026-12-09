//! The tooltip of a totem (design D1): `minecraft:lore` lines, written by the server with each change of the stack. Each
//! is a text component that the client translates, so every player reads it in his language.

use super::Kind;
use super::data::Held;
use crate::name::{Name, is_key, shown};
use mod_api::{Compound, Tag};

pub const BOUND: &str = "craftorio_idols.totem.bound";
pub const UNBOUND: &str = "craftorio_idols.totem.unbound";
pub const HOME: &str = "craftorio_idols.totem.home";
pub const NO_HOME: &str = "craftorio_idols.totem.no_home";
pub const CHARGE: &str = "craftorio_idols.totem.charge";

fn text(text: &str) -> Tag {
    let mut out = Compound::new();
    out.insert("text".into(), Tag::String(text.into()));
    Tag::Compound(out)
}

fn translate(key: &str, args: Vec<Tag>) -> Compound {
    let mut out = Compound::new();
    out.insert("translate".into(), Tag::String(key.into()));
    if !args.is_empty() {
        out.insert("with".into(), Tag::List(args));
    }
    out
}

/// The name of an idol as a text component.
pub fn name(name: &Name) -> Tag {
    match name {
        Name::Text { text: own } => text(own),
        Name::Key { key, args } => {
            let (key, args) = shown(key, args);
            let args = args.iter().map(|arg| match is_key(arg) {
                true => Tag::Compound(translate(arg, Vec::new())),
                false => text(arg),
            });
            Tag::Compound(translate(&key, args.collect()))
        }
    }
}

/// A grey line, not italic (lore is italic and purple by default).
fn line(key: &str, args: Vec<Tag>) -> Tag {
    let mut out = translate(key, args);
    out.insert("color".into(), Tag::String("gray".into()));
    out.insert("italic".into(), Tag::Byte(0));
    Tag::Compound(out)
}

/// The lines of a totem: its idol or home (`idol` is its name, none when it has none), and its charge.
pub fn lines(kind: Kind, held: Held, idol: Option<&Name>) -> Vec<Tag> {
    let first = match (kind, idol) {
        (Kind::Straw, Some(idol)) => line(BOUND, vec![name(idol)]),
        (Kind::Straw, None) => line(UNBOUND, Vec::new()),
        (Kind::Wither, Some(idol)) => line(HOME, vec![name(idol)]),
        (Kind::Wither, None) => line(NO_HOME, Vec::new()),
    };
    vec![first, line(CHARGE, vec![text(&held.charge.to_string())])]
}
