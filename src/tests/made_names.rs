//! The names made of two parts: their grammar in every combination, and that they are no one else's.

use crate::fit::Language;
use crate::made_name::{GENDERS, Noun, PARTS, all, good};
use crate::name::Name;
use crate::place_name::{LISTS, Taken};
use crate::tests::names::{distance, letters};
use craftorio_ui::text::resolve;
use std::collections::{BTreeMap, HashMap, HashSet};

/// The endings of an adjective in the nominative, by gender. Each form has one of its own.
const ENDINGS: [[&[&str]; 4]; 2] = [
    [
        &["ый", "ий", "ой", "ин"],
        &["ая", "яя", "ья", "ина"],
        &["ое", "ее", "ье", "ино"],
        &["ые", "ие", "ьи", "ины"],
    ],
    [&["ий", "ій", "ин"], &["а", "я"], &["е", "є"], &["і"]],
];

/// Russian and Ukrainian nouns that do not show their gender by their last letter.
const SOFT: [(&str, char); 14] = [
    ("Фонарь", 'm'),
    ("Площадь", 'f'),
    ("Пень", 'm'),
    ("Камень", 'm'),
    ("Степь", 'f'),
    ("Камінь", 'm'),
    ("Ель", 'f'),
    ("Заводь", 'f'),
    ("Печь", 'f'),
    ("Піч", 'f'),
    ("Крепость", 'f'),
    ("Корабль", 'm'),
    ("Корабель", 'm'),
    ("Дверь", 'f'),
];
const MORE: [(&str, char); 6] = [
    ("Гавань", 'f'),
    ("Ворота", 'p'),
    ("Врата", 'p'),
    ("Двері", 'p'),
    ("Узлісся", 'n'),
    ("Вогнище", 'n'),
];

/// The gender of a noun by its last letter, where that says it.
fn gender(noun: &str) -> char {
    if let Some((_, gender)) = SOFT.iter().chain(&MORE).find(|(word, _)| *word == noun) {
        return *gender;
    }
    match noun.chars().last() {
        Some('а' | 'я') => 'f',
        Some('о' | 'е') => 'n',
        Some('и' | 'ы') => 'p',
        Some('ь') => panic!("{noun}: say its gender"),
        _ => 'm',
    }
}

fn read(lang: Language, name: &Name) -> String {
    resolve(&lang, &name.label())
}

/// The gender in a language: 0 is Russian.
fn saved(noun: &Noun, lang: usize) -> char {
    [noun.3, noun.5][lang]
}

#[test]
fn every_combination_is_right() {
    for (list, parts) in PARTS.iter() {
        let names: Vec<Name> = all(list).collect();
        let (adjectives, owners) = (parts.adjectives.len(), parts.owners.len());
        assert_eq!(names.len(), parts.nouns.len() * (adjectives + owners));
        for (noun, names) in parts.nouns.iter().zip(names.chunks(adjectives + owners)) {
            for (lang, text) in [&noun.2, &noun.4].into_iter().enumerate() {
                let gender = gender(text);
                assert_eq!(saved(noun, lang), gender, "{text}");
                let at = GENDERS.iter().position(|one| *one == gender).expect("a gender");
                let language = [Language::Ru, Language::Uk][lang];
                for name in &names[..adjectives] {
                    let full = read(language, name);
                    let adjective = full.strip_suffix(text.as_str()).and_then(|rest| rest.strip_suffix(' '));
                    let adjective = adjective.unwrap_or_else(|| panic!("{full}: no {text}"));
                    let ends = |form: usize| ENDINGS[lang][form].iter().any(|end| adjective.ends_with(end));
                    let forms: Vec<usize> = (0..4).filter(|form| ends(*form)).collect();
                    assert_eq!(forms, [at], "{full}");
                }
                for (name, owner) in names[adjectives..].iter().zip(&parts.owners) {
                    let owner = [&owner.2, &owner.3][lang];
                    assert_eq!(read(language, name), format!("{text} {owner}"));
                }
            }
            for name in names {
                let en = read(Language::En, name);
                assert!(
                    en.contains(&noun.1) && en.is_ascii() && !en.contains("craftorio"),
                    "{en}"
                );
            }
        }
    }
}

#[test]
fn the_forms_of_an_adjective_are_of_one_word() {
    for adjective in PARTS.values().flat_map(|parts| &parts.adjectives) {
        for forms in [&adjective.2, &adjective.3] {
            let root: String = forms[0].chars().take(forms[0].chars().count() - 2).collect();
            assert!(forms.iter().all(|form| form.starts_with(&root)), "{forms:?}");
        }
    }
}

#[test]
fn no_two_parts_of_a_place_are_alike() {
    for (list, parts) in PARTS.iter() {
        let nouns = parts.nouns.iter().map(|part| [&part.0, &part.1, &part.2, &part.4]);
        let adjectives = parts.adjectives.iter();
        let adjectives = adjectives.map(|part| [&part.0, &part.1, &part.2[0], &part.3[0]]);
        let owners = parts.owners.iter().map(|part| [&part.0, &part.1, &part.2, &part.3]);
        let kinds: [Vec<[&String; 4]>; 3] = [nouns.collect(), adjectives.collect(), owners.collect()];
        let ids: HashSet<&String> = kinds.iter().flatten().map(|part| part[0]).collect();
        assert_eq!(ids.len(), kinds.iter().flatten().count(), "{list}: an id is there once");
        for part in &kinds {
            for (n, a) in part.iter().enumerate() {
                for (b, lang) in part[n + 1..].iter().flat_map(|b| (1..4).map(move |lang| (b, lang))) {
                    let (x, y) = (letters(a[lang]), letters(b[lang]));
                    // 3 letters of 10 are different
                    let far = distance(&x, &y) * 10 >= x.len().max(y.len()) * 3;
                    assert!(far, "{list}: {}, {}", a[lang], b[lang]);
                }
            }
        }
    }
}

#[test]
fn a_made_name_is_there_once_and_in_no_list() {
    let listed = Taken::listed();
    let mut seen: [HashMap<String, &str>; 3] = Default::default();
    let mut many = BTreeMap::new();
    for list in LISTS.iter() {
        for name in good(list.id) {
            assert!(!listed.has(name) && name.is_place(), "{name:?}");
            for (lang, seen) in Language::ALL.into_iter().zip(&mut seen) {
                let text = read(lang, name).to_lowercase().replace('ё', "е");
                let other = seen.insert(text.clone(), list.id);
                assert!(other.is_none(), "{text}: {}, {other:?}", list.id);
            }
        }
        many.insert(list.id, good(list.id).len());
    }
    assert!(many.values().all(|many| *many >= 300), "{many:?}");
}

#[test]
fn a_saved_name_has_the_gender_of_each_language() {
    let name: Name = serde_json::from_str(r#"{"key": "craftorio_idols.place.home.quiet.porch"}"#).expect("a name");
    let texts = Language::ALL.map(|lang| read(lang, &name));
    assert_eq!(texts, ["Quiet Porch", "Тихое Крыльцо", "Тихий Ґанок"]);
    let name = Name::of_place("meadow.grassland.foxes", 1);
    let texts = Language::ALL.map(|lang| read(lang, &name));
    assert_eq!(texts, ["Grassland of Foxes", "Степь Лисиц", "Степ Лисиць"]);
}
