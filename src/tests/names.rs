//! The names of places: the lists, and that no two idols have the same.

use super::{ROOT, idol};
use crate::fit::{Language, width};
use crate::made_name::{WIDE, good};
use crate::name::Name;
use crate::place_name::{LISTS, Row, Taken, list};
use crate::registry::{Idol, Kind, Registry};
use crate::style::Style;
use craftorio_ui::text::resolve;
use std::collections::{HashMap, HashSet};

fn rows() -> impl Iterator<Item = (&'static str, &'static Row)> {
    LISTS.iter().flat_map(|list| list.rows.iter().map(|row| (list.id, row)))
}

fn texts(row: &Row) -> [&str; 3] {
    [&row.1, &row.2, &row.3]
}

pub fn letters(text: &str) -> Vec<char> {
    let text = text.to_lowercase().replace('ё', "е");
    text.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// How many letters are different (Levenshtein).
pub fn distance(a: &[char], b: &[char]) -> usize {
    let mut last: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut next = vec![i + 1];
        for (j, y) in b.iter().enumerate() {
            next.push((last[j] + usize::from(x != y)).min(last[j + 1] + 1).min(next[j] + 1));
        }
        last = next;
    }
    last[b.len()]
}

#[test]
fn no_two_names_are_alike() {
    let all: Vec<_> = rows().collect();
    let ids: HashSet<&str> = all.iter().map(|(_, row)| row.0.as_str()).collect();
    assert_eq!(ids.len(), all.len(), "an id is there once");
    for lang in 0..3 {
        let names: Vec<_> = all
            .iter()
            .map(|(list, row)| (*list, letters(texts(row)[lang])))
            .collect();
        for (n, (list, a)) in names.iter().enumerate() {
            for (other, b) in &names[n + 1..] {
                // in one list 4 letters of 10 are different, and 1 of 4 in all the world
                let long = a.len().max(b.len());
                let least = if list == other { long * 4 } else { long * 5 / 2 };
                let near = a.len().abs_diff(b.len()) * 10 < least && distance(a, b) * 10 < least;
                assert!(
                    !near,
                    "{list} {}, {other} {}",
                    String::from_iter(a),
                    String::from_iter(b)
                );
            }
        }
    }
}

#[test]
fn a_word_is_not_in_many_names_of_a_list() {
    for list in LISTS.iter() {
        let mut often: HashMap<(usize, String), u32> = HashMap::new();
        for row in &list.rows {
            for (lang, text) in texts(row).into_iter().enumerate() {
                for word in text.split([' ', '-']).filter(|word| word.chars().count() > 3) {
                    let root = word.to_lowercase().chars().take(5).collect();
                    *often.entry((lang, root)).or_default() += 1;
                }
            }
        }
        let much: Vec<_> = often.iter().filter(|(_, times)| **times > 4).collect();
        assert!(much.is_empty(), "{} {much:?}", list.id);
    }
}

#[test]
fn each_name_is_short_and_in_its_language() {
    for (list, row) in rows() {
        let [en, ru, uk] = texts(row);
        for (text, only) in [(en, ""), (ru, "іїєґ'"), (uk, "ыэёъ")] {
            assert!(width(text) <= WIDE, "{list} {text}: {}", width(text));
            assert!(!text.to_lowercase().contains(|c| only.contains(c)), "{list} {text}");
            let latin = text.contains(|c: char| c.is_ascii_alphabetic());
            assert_eq!(latin, text == en, "{list} {text}");
        }
        let name = Name::of_place(&row.0, 1);
        assert_eq!(
            Language::ALL.map(|lang| resolve(&lang, &name.label())),
            [en, ru, uk],
            "make declare"
        );
    }
    let files = std::fs::read_dir(std::path::Path::new(ROOT).join("assets/craftorio_idols/names"));
    assert_eq!(files.expect("the lists").count(), LISTS.len());
}

/// An idol of the world at `x`.
fn wild(x: i32, look: &str) -> Idol {
    let style = Style::parse(look).expect("a look");
    Idol {
        pos: [x, 64, 0],
        style,
        name: Name::of_look(style),
        ..idol(0, Kind::Player)
    }
}

fn read(lang: Language, name: &Name) -> String {
    resolve(&lang, &name.label())
}

/// Every idol has a name of its own, in each language.
fn check(all: &Registry) {
    for lang in Language::ALL {
        let mut seen = HashSet::new();
        for idol in all.all() {
            let name = read(lang, &idol.name).to_lowercase();
            assert!(!name.contains("craftorio"), "{name}");
            assert!(seen.insert(name.clone()), "{name} is there twice");
        }
    }
}

#[test]
fn the_name_fits_the_place() {
    let of = |look: &str| list(&wild(0, look)).id;
    let looks = [
        "villager_spruce",
        "iron_golem",
        "weaponsmith_iron",
        "pig",
        "goat",
        "polar_bear",
        "desert",
    ];
    let lists = ["village", "village", "village", "meadow", "mountain", "snowy", "desert"];
    assert_eq!(looks.map(of), lists);
    let looks = [
        "witch",
        "piglin_blackstone",
        "end",
        "dragon_obsidian",
        "creeper",
        "skeleton",
    ];
    assert_eq!(looks.map(of), ["swamp", "nether", "end", "end", "dungeon", "dungeon"]);
    // the new looks of the villages take the village names, the witch the swamp's, the netherrack piglin the Nether's
    let villagers = [
        "villager_oak",
        "weaponsmith_stone",
        "villager_sandstone",
        "weaponsmith_terracotta",
    ];
    assert_eq!(villagers.map(of), ["village"; 4]);
    assert_eq!(["witch", "nether"].map(of), ["swamp", "nether"]);
    // the frog by its group, the fox and the wolf in the woodland names of the meadows
    assert_eq!(["frog", "fox", "wolf"].map(of), ["swamp", "meadow", "meadow"]);
    for look in ["pig", "frog", "fox", "wolf"] {
        let placed = Idol {
            placer: Some(7),
            ..wild(0, look)
        };
        assert_eq!(list(&placed).id, "home");
    }
}

#[test]
fn no_two_idols_have_the_same_name() {
    let mut all = Registry::default();
    let looks: Vec<&str> = Style::all().map(Style::name).collect();
    for n in 0..800 {
        let dimension = ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"][n % 3];
        all.add(Idol {
            dimension: dimension.into(),
            placer: (n % 4 == 0).then_some(7),
            // the same place in each dimension
            ..wild(n as i32 / 3, looks[n % looks.len()])
        });
    }
    check(&all);
    let again = Registry::from_text(&all.to_text()).expect("the file");
    assert_eq!(again, all, "a restart changes nothing");
}

#[test]
fn a_made_name_comes_when_the_list_is_in_use_and_a_number_last() {
    let rows = &LISTS.iter().find(|list| list.id == "dungeon").expect("a list").rows;
    let listed = |count| rows.iter().map(move |row| Name::of_place(&row.0, count));
    let mut all = Registry::default();
    let ids: Vec<u32> = (0..60).map(|x| all.add(wild(x, "creeper"))).collect();
    let name = |all: &Registry, id| all.get(id).unwrap().name.clone();
    for (n, id) in ids.iter().enumerate() {
        let from_list = listed(1).any(|row| row == name(&all, *id));
        assert_eq!(from_list, n < rows.len());
        assert!(from_list || good("dungeon").contains(&name(&all, *id)));
    }
    check(&all);
    assert_eq!(Registry::from_text(&all.to_text()).as_ref(), Ok(&all), "a restart");
    // a name is free again when its idol is gone
    let (gone, pos) = (name(&all, 3), all.get(3).unwrap().pos);
    all.remove_at("minecraft:overworld", pos);
    let new = all.add(wild(-50, "skeleton"));
    assert_eq!(name(&all, new), gone);
    // the last way out
    let mut names: Vec<Name> = listed(1).chain(good("dungeon").iter().cloned()).collect();
    let next = |names: &[Name]| Taken::of(names).free(&wild(7, "creeper"));
    let second = next(&names);
    assert!(read(Language::En, &second).ends_with(" II"), "{second:?}");
    names.extend(listed(2));
    assert!(read(Language::Ru, &next(&names)).ends_with(" III"));
}

#[test]
fn a_name_that_a_player_gave_wins() {
    let rows = &LISTS.iter().find(|list| list.id == "dungeon").expect("a list").rows;
    let mut all = Registry::default();
    let mine = |text: &str, x| Idol {
        name: Name::typed(text).unwrap(),
        ..wild(x, "pig")
    };
    // typed before: the lists do not give it, in any language
    for (n, row) in rows[1..].iter().enumerate() {
        all.add(mine(&texts(row)[n % 3].to_lowercase(), n as i32));
    }
    let only = all.add(wild(100, "creeper"));
    let name = |all: &Registry, id| all.get(id).unwrap().name.clone();
    assert_eq!(name(&all, only), Name::of_place(&rows[0].0, 1));
    // typed after, in an anvil or in the menu: the idol from the list gets another one
    let anvil = all.add(mine(&rows[0].2, 200));
    assert_eq!(read(Language::Ru, &name(&all, anvil)), rows[0].2);
    assert_ne!(name(&all, only), Name::of_place(&rows[0].0, 1));
    let taken = read(Language::Uk, &name(&all, only));
    assert!(all.rename(anvil, Name::typed(&taken).unwrap()));
    assert_eq!(read(Language::En, &name(&all, anvil)), taken);
    assert_ne!(read(Language::Uk, &name(&all, only)), taken);
    // a name typed for its own idol stays
    let own = read(Language::En, &name(&all, only));
    assert!(all.rename(only, Name::typed(&own).unwrap()));
    assert_eq!(name(&all, only), Name::Text { text: own });
}

#[test]
fn old_idols_get_names_once() {
    let key = |key: &str, args: &[&str]| Name::Key {
        key: key.into(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
    };
    let mut idols: Vec<Idol> = (1..=14)
        .map(|x| Idol {
            id: x as u32,
            ..wild(x, "pig")
        })
        .collect();
    idols[0].name = Name::typed("Mine").unwrap();
    idols[1].name = key("craftorio_idols.name.place", &["pig", "120", "-40"]);
    idols[2].kind = Kind::Global;
    idols[2].name = key("craftorio_idols.name.spawn", &[]);
    idols[3].kind = Kind::Departure;
    idols[3].name = Name::of(Kind::Departure, Style::default());
    let saved = serde_json::json!({"version": 1, "last": 14, "idols": idols}).to_string();
    let all = Registry::from_text(&saved).expect("the file");
    for old in &idols {
        let new = &all.get(old.id).unwrap().name;
        let stays = [1, 3, 4].contains(&old.id);
        assert_eq!((new == &old.name, new.is_place()), (stays, !stays), "{new:?}");
    }
    check(&all);
    assert_eq!(Registry::from_text(&all.to_text()), Ok(all));
}

#[test]
fn the_list_is_in_the_order_of_the_alphabet() {
    let sorted = |lang, names: [&str; 5]| {
        let mut out = names.map(|name| Name::typed(name).unwrap());
        out.sort_by_key(|name| name.sort_key(lang));
        assert_eq!(out.map(|name| read(lang, &name)), names);
    };
    sorted(Language::Uk, ["Гай", "Ґанок", "Єнот", "Їжак", "Яр"]);
    sorted(Language::Ru, ["Ежи", "Ёлка", "Жук", "Юг", "Яма"]);
    sorted(Language::En, ["Ash", "barn", "Mill", "mill II", "Яма"]);
    let mill = Name::of_place("old_mill", 1);
    let key = |lang| mill.sort_key(lang);
    assert!(key(Language::En) < Name::typed("P").unwrap().sort_key(Language::En));
    assert!(key(Language::Ru) > Name::typed("П").unwrap().sort_key(Language::Ru));
}
