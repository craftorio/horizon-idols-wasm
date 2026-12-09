//! The names, the registry of the world, the known list and the menu's list.

use crate::card::{Order as Row, Press, distance, go, order, pressed};
use crate::command::{self, Order};
use crate::config::{Mode, Settings};
use crate::fit::{Language, fit, width};
use crate::game::container;
use crate::game::{known, text};
use crate::list::{Known, Sheet, entries};
use crate::look;
use crate::menu::{Page, View, fuel_layout, list_layout, tree};
use crate::name::Name;
use crate::registry::{Idol, Kind, Registry};
use crate::style::Style;
use crate::swap::Price;
use crate::tests::{idol, json};
use craftorio_ui::Label;
use craftorio_ui::text::resolve;
use std::collections::BTreeSet;

fn named(name: &str) -> Name {
    Name::typed(name).expect("a name")
}

#[test]
fn a_typed_name_is_clean_and_short() {
    assert_eq!(Name::typed("  Mine\n "), Some(Name::Text { text: "Mine".into() }));
    assert_eq!(Name::typed(" \t"), None);
    let long = Name::typed(&"ї".repeat(40));
    assert_eq!(long, Some(Name::Text { text: "ї".repeat(32) }));
}

#[test]
fn a_new_idol_is_named_by_its_look() {
    let desert = Style::parse("desert").expect("a look");
    let read = |lang| resolve(&lang, &Name::of_look(desert).label());
    assert_eq!(Language::ALL.map(read), ["Desert Idol", "Идол пустыни", "Ідол пустелі"]);
    // an idol saved with the place in its name; a name that a player gave stays
    let old = Name::Key {
        key: "craftorio_idols.name.place".into(),
        args: ["desert", "120", "-40"].map(str::to_owned).to_vec(),
    };
    let mut all = Registry::default();
    all.add(Idol {
        name: old,
        ..idol(0, Kind::Player)
    });
    let mine = Idol {
        pos: [5, 5, 5],
        name: named("Mine 120, -40"),
        ..idol(0, Kind::Player)
    };
    all.add(mine.clone());
    let read = Registry::from_text(&all.to_text()).expect("the file");
    assert!(read.get(1).unwrap().name.is_place());
    assert_eq!(read.get(2).unwrap().name, mine.name);
    for lang in ["en_us", "ru_ru", "uk_ua"] {
        let texts = json(&format!("assets/craftorio_idols/lang/{lang}.json"));
        for key in Style::all().map(look::name_key).chain(text::KEYS.map(str::to_owned)) {
            assert!(texts[&key].is_string(), "{lang} {key}");
        }
    }
}

#[test]
fn the_registry_keeps_its_idols() {
    let mut all = Registry::default();
    let a = all.add(idol(0, Kind::Player));
    let b = all.add(Idol {
        pos: [9, 9, 9],
        name: named("Mine"),
        ..idol(0, Kind::Global)
    });
    assert_eq!((a, b), (1, 2));
    assert_eq!(Registry::from_text(&all.to_text()).as_ref(), Ok(&all));
    assert!(!all.remove_at("minecraft:the_nether", [9, 9, 9]), "another dimension");
    assert!(all.remove_at("minecraft:overworld", [9, 9, 9]) && all.get(b).is_none());
    let read = Registry::from_text(&all.to_text()).expect("the file");
    assert_eq!(read, all);
    let mut read = read;
    assert_eq!(read.add(idol(0, Kind::Player)), 3, "an id is not used again");
    assert_eq!(read.all().count(), 1, "one idol at one place");
    assert!(read.rename(3, named("Home")) && !read.rename(1, named("Home")));
}

#[test]
fn a_broken_file_is_refused() {
    assert!(Registry::from_text("{").is_err());
    assert!(Registry::from_text(r#"{"version": 9, "last": 0, "idols": []}"#).is_err());
}

#[test]
fn the_known_list_survives_a_save() {
    let known = Known {
        idols: BTreeSet::from([1, 7, u32::MAX]),
        stars: BTreeSet::from([7]),
    };
    let saved = known::encode(&known);
    assert_eq!(known::decode(&saved), known);
    assert_eq!(known::decode(&mod_api::Compound::new()), Known::default());
    // a list from before the stars
    let mut old = saved;
    old.remove(&"Stars".into());
    assert_eq!(known::decode(&old).idols, known.idols);
    assert!(known::decode(&old).stars.is_empty());
}

/// Five idols: the source (1), one near (2), one in the Nether (3), a global one (4), a departure one (5), and one
/// the player does not know (6).
fn world() -> Registry {
    let mut all = Registry::default();
    let mut add = |kind, x, dimension: &str, name: &str| {
        all.add(Idol {
            pos: [x, 64, 0],
            dimension: dimension.into(),
            name: named(name),
            ..idol(0, kind)
        })
    };
    add(Kind::Player, 0, "minecraft:overworld", "Source");
    add(Kind::Player, 100, "minecraft:overworld", "Zoo");
    add(Kind::Player, 0, "minecraft:the_nether", "Aft");
    add(Kind::Global, 5000, "minecraft:the_end", "Spawn");
    add(Kind::Departure, 10, "minecraft:overworld", "Gate");
    add(Kind::Player, 20, "minecraft:overworld", "Secret");
    add(Kind::Player, 2000, "minecraft:overworld", "Barn");
    all
}

fn knows<const N: usize>(idols: [u32; N]) -> Known {
    Known {
        idols: BTreeSet::from(idols),
        stars: BTreeSet::new(),
    }
}

#[test]
fn the_list_has_what_the_player_knows() {
    let all = world();
    // 99: an idol that is gone
    let mut known = knows([1, 2, 3, 5, 7, 99]);
    let seen = |known: &Known| -> Vec<(u32, u32)> {
        let list = entries(&all, &Settings::default(), known, all.get(1).unwrap(), Language::En);
        list.iter().map(|e| (e.idol.id, e.cost)).collect()
    };
    assert_eq!(
        seen(&known),
        [(4, 3000), (2, 150), (7, 1000), (3, 3000)],
        "the nearest first"
    );
    // the marked ones stand first, and each group keeps its order
    known.turn_star(3);
    known.turn_star(2);
    assert_eq!(seen(&known), [(2, 150), (3, 3000), (4, 3000), (7, 1000)]);
    known.turn_star(4);
    assert_eq!(seen(&known), [(4, 3000), (2, 150), (3, 3000), (7, 1000)]);
    known.turn_star(2);
    known.forget(3);
    assert_eq!(seen(&known), [(4, 3000), (2, 150), (7, 1000)]);
    assert!(!known.stars.contains(&3) && !known.idols.contains(&3));
}

#[test]
fn the_menu_greys_what_is_too_dear() {
    let all = world();
    let settings = Settings::default();
    let list = entries(&all, &settings, &knows([2, 3]), all.get(1).unwrap(), Language::En);
    let view = |rename| View {
        source: all.get(1).unwrap(),
        typed: "",
        lang: Language::En,
        rename,
        fuel: true,
        total: 300,
        emeralds: 0,
        list: &list,
        sheet: Sheet::default(),
        settings: &settings,
        price: Some(Price {
            levels: 3,
            enough: rename,
        }),
        refusal: None,
        charging: None,
        pour: Default::default(),
    };
    let root = tree(&view(false), Page::List);
    let active: Vec<bool> = [4, 2, 3]
        .map(|id| root.find(&go(id)).expect("a button").active)
        .to_vec();
    // the spawn in the End costs 3000 as any idol there, more than the 300 in the idol
    assert_eq!(active, [false, true, false]);
    assert!(
        root.find("name").is_none() && root.find("rename").is_none(),
        "another player has no field for the name"
    );
    for (page, has, not) in [(Page::List, "fuel", "back"), (Page::Fuel, "back", "fuel")] {
        let root = tree(&view(true), page);
        craftorio_ui::tree::check(&root).expect("CUI takes the tree");
        assert!(root.find("name").is_some() && root.find(has).is_some() && root.find(not).is_none());
        let menu = page.menu().trim_start_matches("craftorio_idols:");
        let menu = json(&format!("data/craftorio_idols/horizon/menu/{menu}.json"));
        assert!(menu["slots"].as_u64().is_some());
    }
    // an idol that needs no fuel shows its list alone
    let root = tree(
        &View {
            fuel: false,
            ..view(true)
        },
        Page::List,
    );
    craftorio_ui::tree::check(&root).expect("CUI takes the tree");
    assert!(root.find("fuel").is_none() && root.find("energy").is_none() && root.find(&go(2)).is_some());
    for kind in Kind::ALL {
        let menu = json("data/craftorio_idols/horizon/menu/idol.json");
        assert_eq!(menu["slots"], container(kind).slots);
        assert_eq!(container(kind).menu.is_some(), kind == Kind::Player, "{kind:?}");
    }
    assert_eq!(fuel_layout(Mode::Emeralds).slots(), container(Kind::Player).slots);
    // both views have a panel of the same size
    let (list, fuel) = (list_layout(), fuel_layout(Mode::Experience));
    assert_eq!((list.width, list.height), (fuel.width, fuel.height));
    for (node, press) in [
        ("go_12", Press::Go),
        ("star_12", Press::Star),
        ("cross_12", Press::Cross),
    ] {
        assert_eq!(pressed(node), Some((press, 12)));
    }
    assert_eq!(
        (pressed("rename"), pressed("name_12"), pressed("none_12")),
        (None, None, None)
    );
    assert!(view(true).list.len() == 3 && root_has_cross(&view(true)) == [false, true, true]);
}

/// Whether the rows of the global idol and of two others have the cross.
fn root_has_cross(view: &View) -> [bool; 3] {
    let root = tree(view, Page::List);
    [4, 2, 3].map(|id| root.find(&format!("star_{id}")).is_some() && root.find(&format!("cross_{id}")).is_some())
}

#[test]
fn one_wrong_click_forgets_nothing() {
    assert_eq!(order(Press::Cross, false), Row::Ask);
    assert_eq!(order(Press::Cross, true), Row::Keep, "a double click");
    assert_eq!(order(Press::Go, true), Row::Keep, "no jump from a row that asks");
    assert_eq!(order(Press::Star, true), Row::Forget);
    assert_eq!(
        (order(Press::Star, false), order(Press::Go, false)),
        (Row::Star, Row::Go)
    );
}

#[test]
fn a_long_text_is_cut_for_the_player() {
    let key = |text: &str| Label::key(&format!("craftorio_idols.{text}"));
    for lang in Language::ALL {
        for style in Style::all() {
            let label = Name::of_look(style).label();
            assert_eq!(
                fit(lang, label.clone(), 129.0),
                label,
                "a look's name fits into the list"
            );
            let Label::Text { text } = fit(lang, label, 30.0) else {
                panic!("cut")
            };
            assert!(text.ends_with('…') && width(&text) <= 30, "{text}");
        }
        for text in [
            "menu.empty",
            "menu.rename",
            "menu.emerald",
            "menu.back",
            "no_levels",
            "not_swapper",
            "same_look",
        ] {
            assert!(width(&resolve(&lang, &key(text))) <= 162, "{lang:?} {text}");
        }
    }
    assert_eq!(Language::of("uk_ua"), Language::Uk);
    assert_eq!(Language::of("de_de"), Language::En);
}

#[test]
fn the_admin_command_reads_its_order() {
    let order = Order::parse("global", "south", Some("plains"), Some("craftorio_idols.name.spawn")).expect("an order");
    assert_eq!(
        order.state(Style::default()),
        "craftorio_idols:global_idol[facing=south]"
    );
    let spawn = order.name(Style::default());
    assert!(matches!(&spawn, Name::Key { key, args } if key == "craftorio_idols.name.spawn" && args.is_empty()));
    let end = Style::parse("end").expect("a look");
    let plain = Order::parse("player", "east", None, None).expect("an order");
    assert_eq!(
        plain.state(end),
        "craftorio_idols:idol[charge=c2,facing=east,style=end]"
    );
    assert_eq!((plain.style, plain.name(end)), (None, Name::of_look(end)));
    for (kind, front, style) in [
        ("big", "south", None),
        ("global", "up", None),
        ("player", "south", Some("moss")),
    ] {
        assert!(
            Order::parse(kind, front, style, None).is_err(),
            "{kind} {front} {style:?}"
        );
    }
    let global = Order::parse("global", "south", None, None).expect("an order");
    let name = resolve(&Language::En, &global.name(Style::default()).label());
    assert_eq!(name, "Global Idol");
    let line = command::line(&idol(4, Kind::Global));
    assert_eq!(
        line,
        "4: craftorio_idols.look.straw (Global) at 1 64 1 in minecraft:overworld"
    );
}

#[test]
fn the_second_line_of_an_idol_fits() {
    for lang in Language::ALL {
        let read = |blocks, room| distance(lang, blocks, room).map(|text| resolve(&lang, &text));
        let unit = if lang == Language::En { "km" } else { "км" };
        assert_eq!(read(12_345, 60.0), Some(format!("12345 {}", &unit[unit.len() / 2..])));
        assert_eq!(read(12_345, 38.0), Some(format!("12.3 {unit}")));
        assert_eq!(read(12_345, 30.0), Some(format!("12 {unit}")));
        assert_eq!(read(12_345, 12.0), None, "the tooltip has it");
        assert_eq!(read(950, 20.0), None);
    }
    // the longest line: an idol in another dimension, beside a scroll bar
    let room = 162 - 8 - 9 - 16 - 6;
    assert!(8 + 1 + width("3000") + 3 + 8 + 3 + width("-12345,-12345") <= room);
}
