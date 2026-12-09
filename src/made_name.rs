//! Names made of two parts, for when all names of a list are in use: "Quiet Porch", "Porch of the Owl". The parts of each
//! kind of place are in `assets/craftorio_idols/name_parts.json`. An idol keeps the ids of its two parts, so its name
//! stays, and each player reads it in his language.

use crate::fit::{Language, width};
use crate::name::{Name, PLACE};
use crate::place_name::Taken;
use craftorio_ui::text::resolve;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The genders, and the plural, in the order of an adjective's forms.
pub const GENDERS: [char; 4] = ['m', 'f', 'n', 'p'];
/// What a name may be wide in the menu's list.
pub const WIDE: u32 = 113;

/// The id, English, Russian and its gender, Ukrainian and its gender.
pub type Noun = (String, String, String, char, String, char);
/// The id, English, and the forms in Russian and Ukrainian.
pub type Adjective = (String, String, [String; 4], [String; 4]);

#[derive(Deserialize)]
pub struct Parts {
    pub nouns: Vec<Noun>,
    pub adjectives: Vec<Adjective>,
    /// The id, and the genitive in each language.
    pub owners: Vec<(String, String, String, String)>,
}

/// By the list of names that they follow.
pub static PARTS: LazyLock<BTreeMap<String, Parts>> = LazyLock::new(|| {
    let file = include_str!("../assets/craftorio_idols/name_parts.json");
    serde_json::from_str(file).expect("the parts of names")
});

/// What a made name is as a text: the key of the order of its parts, and their keys. `key` is the saved one,
/// `<PLACE><list>.<adjective>.<noun>` or `<PLACE><list>.<noun>.<owner>`.
pub fn shown(key: &str) -> Option<(String, Vec<String>)> {
    let mut words = key.strip_prefix(PLACE)?.split('.');
    let (list, first, second) = (words.next()?, words.next()?, words.next()?);
    let parts = PARTS.get(list)?;
    let part = |id: &str| format!("{PLACE}part.{list}.{id}");
    let noun = |id: &str| parts.nouns.iter().find(|noun| noun.0 == id);
    if noun(first).is_some() {
        let owner = "craftorio_idols.name.owner".to_owned();
        return Some((owner, vec![part(first), part(second)]));
    }
    // the adjective has the gender of the noun, which each language has its own
    let noun = noun(second)?;
    let adjective = format!("{}.{}{}", part(first), noun.3, noun.5);
    Some((
        "craftorio_idols.name.adjective".to_owned(),
        vec![adjective, part(second)],
    ))
}

/// All names that the parts of a list make.
pub fn all(list: &str) -> impl Iterator<Item = Name> {
    let pairs = PARTS.get(list).into_iter().flat_map(|parts| {
        parts.nouns.iter().flat_map(|noun| {
            let adjectives = parts.adjectives.iter().map(|part| (&part.0, &noun.0));
            adjectives.chain(parts.owners.iter().map(|part| (&noun.0, &part.0)))
        })
    });
    pairs.map(move |(first, second)| Name::of_place(&format!("{list}.{first}.{second}"), 1))
}

/// The names that idols get: those that fit into the menu and are in no list.
pub fn good(list: &str) -> &'static [Name] {
    static GOOD: LazyLock<BTreeMap<&str, Vec<Name>>> = LazyLock::new(|| {
        let listed = Taken::listed();
        let fits = |name: &Name| {
            let text = |lang| resolve(&lang, &name.label());
            Language::ALL.into_iter().all(|lang| width(&text(lang)) <= WIDE)
        };
        let good = |list: &str| all(list).filter(|name| fits(name) && !listed.has(name)).collect();
        PARTS.keys().map(|list| (list.as_str(), good(list))).collect()
    });
    GOOD.get(list).map_or(&[], Vec::as_slice)
}
