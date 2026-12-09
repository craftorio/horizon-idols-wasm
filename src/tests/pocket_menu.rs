//! The totems' menus without the game (`idols-totems`): the straw totem's go button, the wither totem's rows with the
//! house, the binding's screen, the emerald chooser, the texts and the item models.

use crate::card::{self, Order, Press};
use crate::config::Settings;
use crate::cost::Start;
use crate::fit::Language;
use crate::list::{Entry, Sheet, entries_from};
use crate::menu::{Chosen, INNER};
use crate::name::Name;
use crate::pocket::Kind;
use crate::pocket::confirm::{self, Ask};
use crate::pocket::data::Held;
use crate::pocket::view::{self, GO, Page, View};
use crate::registry::{Idol, Kind as Idols, Registry};
use crate::tests::{ROOT, idol, json};
use craftorio_ui::{Kind as Widget, Node};

fn world() -> Registry {
    let mut all = Registry::default();
    all.add(Idol {
        name: Name::typed("Village").unwrap(),
        ..idol(0, Idols::Player)
    });
    all.add(Idol {
        pos: [1, 64, 301],
        name: Name::typed("Farm").unwrap(),
        ..idol(0, Idols::Player)
    });
    all
}

fn view<'a>(
    kind: Kind,
    held: Held,
    settings: &'a Settings,
    start: &'a Start,
    target: Option<&'a Idol>,
    list: &'a [Entry],
) -> View<'a> {
    View {
        kind,
        held,
        settings,
        lang: Language::En,
        start,
        target,
        list,
        sheet: Sheet::default(),
        charging: None,
        emeralds: 10,
        creative: false,
        chosen: Chosen::default(),
    }
}

fn texts(node: &Node) -> String {
    format!("{node:?}")
}

#[test]
fn go_home_is_grey_unbound_and_with_too_little_charge() {
    let (settings, all) = (Settings::default(), world());
    let start = Start::spot("minecraft:overworld", [1, 64, 101]);
    let base = all.get(1).unwrap();
    let unbound = view::tree(
        &view(Kind::Straw, Held::default(), &settings, &start, None, &[]),
        Page::Main,
    );
    assert!(!unbound.find(GO).unwrap().active);
    let poor = Held {
        charge: 100,
        bound: Some(1),
        home: None,
        near: false,
    };
    let tree = view::tree(&view(Kind::Straw, poor, &settings, &start, Some(base), &[]), Page::Main);
    let go = tree.find(GO).unwrap();
    assert!(!go.active && texts(go).contains("totem_short"));
    // 50 + 100 blocks
    assert!(texts(&tree).contains("totem_price") && texts(&tree).contains("150"));
    let rich = Held { charge: 3000, ..poor };
    assert!(
        view::tree(&view(Kind::Straw, rich, &settings, &start, Some(base), &[]), Page::Main)
            .find(GO)
            .unwrap()
            .active
    );
}

#[test]
fn the_wither_list_has_a_house_in_each_row_and_fits() {
    let (settings, all) = (Settings::default(), world());
    let start = Start::spot("minecraft:overworld", [1, 64, 1]);
    let mut known = crate::list::Known::default();
    known.idols.extend([1, 2]);
    let list = entries_from(&all, &settings, &known, &start, None, Language::En);
    assert_eq!(list.len(), 2, "a totem's list skips no idol");
    let held = Held {
        charge: 5000,
        bound: None,
        home: Some(2),
        near: false,
    };
    let tree = view::tree(
        &view(Kind::Wither, held, &settings, &start, all.get(2), &list),
        Page::Main,
    );
    for id in [1, 2] {
        assert!(tree.find(&format!("home_{id}")).is_some());
        assert!(tree.find(&format!("star_{id}")).is_some());
    }
    assert!(texts(tree.find("home_2").unwrap()).contains("home_clear"));
    assert!(texts(tree.find("home_1").unwrap()).contains("home_set"));
    assert!(texts(tree.find("home").unwrap()).contains("totem_home"));
    // the row: the card, the star column and the house, as wide as the panel's inside
    let seen = card::Seen {
        start,
        lang: Language::En,
        total: 0,
        settings: &settings,
        home: Some(None),
    };
    let Widget::Row(row) = &card::card(&seen, &list[0], INNER).kind else {
        panic!()
    };
    let width = |node: &Node| match node.width {
        craftorio_ui::Size::Fixed(w) => w,
        _ => 12.0,
    };
    assert_eq!(row.children.iter().map(width).sum::<f32>(), INNER);
}

#[test]
fn without_a_home_the_header_gives_the_hint() {
    let settings = Settings::default();
    let start = Start::spot("minecraft:overworld", [1, 64, 1]);
    let tree = view::tree(
        &view(Kind::Wither, Held::default(), &settings, &start, None, &[]),
        Page::Main,
    );
    let hint = texts(tree.find("home").unwrap());
    assert!(hint.contains("totem_hint"), "fits whole: {hint}");
}

#[test]
fn the_house_is_a_press_of_its_own() {
    assert_eq!(card::pressed("home_7"), Some((Press::Home, 7)));
    assert_eq!(card::order(Press::Home, false), Order::Home);
    // a row that asks whether to forget takes the house as a no
    assert_eq!(card::order(Press::Home, true), Order::Keep);
}

#[test]
fn what_a_click_on_an_idol_asks() {
    let player = idol(3, Idols::Player);
    assert_eq!(confirm::ask(None, &player), Ask::Screen);
    assert_eq!(confirm::ask(Some(9), &player), Ask::Screen);
    assert_eq!(confirm::ask(Some(3), &player), Ask::Same);
    assert_eq!(confirm::ask(None, &idol(4, Idols::Global)), Ask::Screen);
    assert_eq!(confirm::ask(None, &idol(5, Idols::Departure)), Ask::Nobody);
}

#[test]
fn the_screen_says_what_the_totem_forgets() {
    let all = world();
    let (old, new) = (all.get(1).unwrap(), all.get(2).unwrap());
    let unbound = texts(&confirm::tree(None, new, Language::En));
    assert!(unbound.contains("totem_unbound") && !unbound.contains("totem_bind_forgets"));
    let bound = confirm::tree(Some(old), new, Language::En);
    assert!(texts(&bound).contains("totem_bind_forgets") && texts(&bound).contains("Village"));
    assert!(bound.find(confirm::BIND).is_some() && bound.find(confirm::CANCEL).is_some());
}

#[test]
fn the_emerald_chooser_offers_what_fits_and_what_he_has() {
    let settings = Settings::default();
    assert_eq!(view::gems_most(0, 10, &settings, false), 10);
    assert_eq!(view::gems_most(63_500, 10, &settings, false), 0);
    assert_eq!(view::gems_most(60_000, 10, &settings, true), 4);
    assert_eq!(view::gems_chosen("gems_5", 3), Some(3));
    assert_eq!(view::gems_chosen("gems_all", 8), Some(8));
    assert_eq!(view::gems_chosen("go_home", 8), None);
}

#[test]
fn every_text_of_the_totems_is_in_the_three_files() {
    let mut keys: Vec<String> = [
        crate::pocket::lore::BOUND,
        crate::pocket::lore::UNBOUND,
        crate::pocket::lore::HOME,
        crate::pocket::lore::NO_HOME,
        crate::pocket::lore::CHARGE,
        confirm::SAME,
        confirm::NOBODY,
        crate::game::pocket::cast::CANCELLED,
        crate::game::pocket::cast::SHORT,
        crate::game::pocket::cast::BOUND_GONE,
    ]
    .map(String::from)
    .to_vec();
    for file in [
        "src/pocket/view.rs",
        "src/pocket/confirm.rs",
        "src/card.rs",
        "src/game/pocket/cast.rs",
    ] {
        let text = std::fs::read_to_string(std::path::Path::new(ROOT).join(file)).unwrap();
        for part in text.split("key(\"").skip(1) {
            keys.push(format!("craftorio_idols.menu.{}", part.split('"').next().unwrap()));
        }
    }
    keys.extend(Kind::ALL.map(|kind| format!("item.{}", kind.item().replace(':', "."))));
    for code in ["en_us", "ru_ru", "uk_ua"] {
        let lang = json(&format!("assets/craftorio_idols/lang/{code}.json"));
        for key in &keys {
            assert!(lang[key].is_string(), "{key} in {code}.json");
        }
    }
}

#[test]
fn every_look_has_its_totem() {
    let items = json("assets/craftorio_idols/items/straw_totem.json");
    let cases = items["model"]["cases"].as_array().unwrap();
    let looks = json("assets/craftorio_idols/looks.json");
    let names = looks
        .as_array()
        .unwrap()
        .iter()
        .map(|look| look["id"].as_str().unwrap().to_owned());
    for name in names.chain(["steve".into(), "alex".into()]) {
        assert!(
            cases.iter().any(|case| case["when"] == name.as_str()),
            "{name} has no case"
        );
        let model = json(&format!("assets/craftorio_idols/models/item/pocket/{name}.json"));
        assert!(
            model["elements"].as_array().unwrap().len() > 3,
            "{name}: a cross and a head"
        );
    }
    assert_eq!(
        items["model"]["fallback"]["fallback"]["model"],
        "craftorio_idols:item/pocket/unbound"
    );
    let wither = json("assets/craftorio_idols/items/wither_totem.json");
    assert_eq!(
        wither["model"]["fallback"]["model"],
        "craftorio_idols:item/pocket/wither"
    );
    // the shiver: three steps of the server's float, each a ring of turned poses of the same model
    let steps = wither["model"]["entries"].as_array().unwrap();
    assert_eq!(steps.len(), 3);
    for step in steps {
        assert_eq!(step["model"]["property"], "minecraft:time");
        let poses = step["model"]["entries"].as_array().unwrap();
        assert!(
            poses
                .iter()
                .all(|pose| pose["model"]["transformation"].as_array().unwrap().len() == 16)
        );
    }
}

#[test]
fn a_long_comment_breaks_between_words() {
    use crate::fit::{width, wrap};
    let long = craftorio_ui::Label::text("The totem will lead to this idol only, and to no other idol in the world.");
    let lines = wrap(Language::En, long, 100.0);
    assert!(lines.len() > 2);
    for line in &lines {
        let craftorio_ui::Label::Text { text } = line else {
            panic!()
        };
        assert!(width(text) <= 100 && !text.contains('…'), "{text}");
    }
    let short = craftorio_ui::Label::key("craftorio_idols.menu.totem_bind");
    assert_eq!(wrap(Language::En, short.clone(), 100.0), vec![short]);
}

#[test]
fn the_straw_totems_cross_is_wood_and_the_others_are_of_their_material() {
    let stick = |name: &str| {
        let model = json(&format!("assets/craftorio_idols/models/item/pocket/{name}.json"));
        model["elements"][0]["faces"]["north"]["texture"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(stick("straw"), "#cross");
    assert_eq!(stick("unbound"), "#cross");
    assert_eq!(stick("creeper"), "#body");
    assert_eq!(stick("desert"), "#body");
}
