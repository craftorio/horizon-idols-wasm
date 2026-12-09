//! The name of an idol (design D6): a player's text, or a translation key that each player reads in his language.

use crate::fit::Language;
use crate::registry::Kind;
use crate::style::Style;
use craftorio_ui::Label;
use craftorio_ui::text::resolve;
use serde::{Deserialize, Serialize};

/// The longest name a player gives.
pub const LONGEST: usize = 32;

/// The default name of an idol saved before 2026-12-05: the look (its first argument), x and z.
const OLD: &str = "craftorio_idols.name.place";
/// The key of a look's name, before its id.
pub const LOOK: &str = "craftorio_idols.look.";
/// The key of a place's name, before its id (`crate::place_name`).
pub const PLACE: &str = "craftorio_idols.place.";
/// A place's name that is there already, with a number. Its arguments: the key of the place, and the number.
const AGAIN: &str = "craftorio_idols.name.again";

/// Whether an argument of a name is a translation key: all others are plain text.
pub fn is_key(arg: &str) -> bool {
    arg.starts_with(PLACE)
}

/// The key and the arguments that a player's game shows.
pub fn shown(key: &str, args: &[String]) -> (String, Vec<String>) {
    crate::made_name::shown(key).unwrap_or_else(|| (key.to_owned(), args.to_vec()))
}

/// The letters in the order of the Russian and the Ukrainian alphabet.
const LETTERS: &str = "абвгґдеёєжзиіїйклмнопрстуфхцчшщъыьэюя";

/// What texts sort by.
fn collate(text: &str) -> Vec<u32> {
    let letter = |c: char| match LETTERS.chars().position(|letter| letter == c) {
        Some(at) => u32::from('а') + at as u32,
        None => u32::from(c),
    };
    text.to_lowercase().chars().map(letter).collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Name {
    Text {
        text: String,
    },
    Key {
        key: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        args: Vec<String>,
    },
}

impl Name {
    /// The name of an idol that nobody named: its look. The registry gives a player idol the name of a place for it.
    pub fn of_look(style: Style) -> Name {
        Name::Key {
            key: format!("{LOOK}{}", style.name()),
            args: Vec::new(),
        }
    }

    /// The name of a place; `count`: how many idols have it then.
    pub fn of_place(id: &str, count: u32) -> Name {
        let key = format!("{PLACE}{id}");
        if count < 2 {
            return Name::Key { key, args: Vec::new() };
        }
        Name::Key {
            key: AGAIN.to_owned(),
            args: vec![key, roman(count)],
        }
    }

    /// Nobody named the idol, and it has no place's name yet.
    pub fn is_look(&self) -> bool {
        matches!(self, Name::Key { key, .. } if key.starts_with(LOOK))
    }

    pub fn is_place(&self) -> bool {
        matches!(self, Name::Key { key, .. } if key == AGAIN || is_key(key))
    }

    /// The name of an idol of a kind that nobody named: an admin idol has its block's name.
    pub fn of(kind: Kind, style: Style) -> Name {
        match kind {
            Kind::Player => Name::of_look(style),
            _ => Name::Key {
                key: format!("block.{}", kind.block().replace(':', ".")),
                args: Vec::new(),
            },
        }
    }

    /// The name as it is now: an old default name loses its place.
    pub fn renewed(self) -> Name {
        match &self {
            Name::Key { key, args } if key == OLD => {
                Name::of_look(args.first().and_then(|look| Style::parse(look)).unwrap_or_default())
            }
            _ => self,
        }
    }

    /// The name a player typed: no line breaks, no spaces at the ends, at most 32 characters. None for nothing.
    pub fn typed(text: &str) -> Option<Name> {
        let clean: String = text.chars().filter(|c| !c.is_control()).collect();
        let text: String = clean.trim().chars().take(LONGEST).collect();
        let text = text.trim_end().to_owned();
        (!text.is_empty()).then_some(Name::Text { text })
    }

    /// The name as CUI shows it.
    pub fn label(&self) -> Label {
        match self {
            Name::Text { text } => Label::text(text),
            Name::Key { key, args } => {
                let (key, args) = shown(key, args);
                let args = args
                    .iter()
                    .map(|arg| if is_key(arg) { Label::key(arg) } else { Label::text(arg) });
                Label::key_with(&key, args.collect())
            }
        }
    }

    /// What the list sorts by. A player reads his list in the order of his own alphabet.
    pub fn sort_key(&self, lang: Language) -> Vec<u32> {
        collate(&resolve(&lang, &self.label()))
    }
}

/// A Roman number.
fn roman(mut number: u32) -> String {
    let signs = [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];
    let mut out = String::new();
    for (value, sign) in signs {
        while number >= value {
            out += sign;
            number -= value;
        }
    }
    out
}
