//! The chooser of levels (`idols-experience-amount`): its widgets at a most of 1, 7 and 30, what its widgets ask for,
//! and that its texts fit.

use crate::charging::Charging;
use crate::config::{Mode, Settings};
use crate::experience::{Player, Pour};
use crate::fit::{Language, width};
use crate::menu::{Chosen, INNER, Page, View, tree};
use crate::name::Name;
use crate::pour::{Ask, GO, LESS, MORE, QUICK, SLIDER, SUM, SUM_ENERGY, ask, sum};
use crate::registry::{Idol, Kind, Registry};
use crate::tests::{idol, json};
use craftorio_ui::text::resolve;
use craftorio_ui::{Kind as Widget, Label, Node};
use std::collections::BTreeMap;

fn experience() -> Settings {
    Settings {
        fuel: Mode::Experience,
        ..Settings::FALLBACK
    }
}

/// The chooser of a player at `level` with an empty bar, at an idol with `total` energy, set to `levels`.
fn chooser(level: u32, total: u32, levels: u32, why: Option<&'static str>) -> Node {
    let settings = experience();
    let mut all = Registry::default();
    all.add(Idol {
        name: Name::typed("Home").unwrap(),
        ..idol(0, Kind::Player)
    });
    let player = Player { level, progress: 0.0 };
    let view = View {
        rename: false,
        fuel: true,
        total,
        emeralds: 0,
        source: all.get(1).unwrap(),
        typed: "",
        lang: Language::En,
        list: &[],
        sheet: Default::default(),
        settings: &settings,
        price: None,
        refusal: None,
        charging: Some(Charging::new(player, total, &settings, false)),
        pour: Chosen { levels, why },
    };
    let root = tree(&view, Page::Charge);
    craftorio_ui::tree::check(&root).expect("CUI takes the tree");
    root
}

fn text(node: &Node) -> String {
    match &node.kind {
        Widget::Label { text, .. } => resolve(&Language::En, text),
        _ => String::new(),
    }
}

#[test]
fn the_chooser_has_a_slider_only_with_a_range() {
    // a most of 30: all widgets, the quick buttons up to 30
    let root = chooser(30, 0, 3, None);
    let Widget::Slider { min, max, value, .. } = root.find(SLIDER).unwrap().kind else {
        panic!("a slider");
    };
    assert_eq!((min, max, value), (1.0, 30.0, 3.0));
    assert!(QUICK.iter().all(|(id, _)| root.find(id).unwrap().active));
    assert_eq!(text(root.find(SUM).unwrap()), "Levels: 3 = points: 306");
    assert_eq!(text(root.find(SUM_ENERGY).unwrap()), "= energy: 6120");
    assert!(root.find(GO).unwrap().active && root.find("back").is_some());
    assert!(root.find(LESS).is_some() && root.find(MORE).is_some());
    assert_eq!(text(root.find("why").unwrap()), "");
    // a most of 7 (a player at level 7): 10 is grey
    let root = chooser(7, 0, 1, None);
    let active: Vec<bool> = QUICK.iter().map(|(id, _)| root.find(id).unwrap().active).collect();
    assert_eq!(active, [true, true, false, true]);
    // a most of 1: no slider, no quick buttons
    let root = chooser(30, 60_000, 1, None);
    assert!(root.find(SLIDER).is_none() && root.find(LESS).is_none());
    assert!(QUICK.iter().all(|(id, _)| root.find(id).is_none()));
    assert_eq!(text(root.find(SUM).unwrap()), "Levels: 1 = points: 107");
    assert!(root.find(GO).unwrap().active);
}

#[test]
fn the_chooser_keeps_its_levels_in_range_and_says_why() {
    let root = chooser(45, 0, 50, Some("craftorio_idols.menu.pour_changed"));
    let Widget::Slider { max, value, .. } = root.find(SLIDER).unwrap().kind else {
        panic!("a slider");
    };
    assert_eq!((max, value), (21.0, 21.0));
    assert_eq!(text(root.find(SUM_ENERGY).unwrap()), "= energy: 63840");
    assert_eq!(text(root.find("why").unwrap()), "Your level or the idol changed");
}

#[test]
fn the_widgets_ask_for_levels() {
    assert_eq!(ask(SLIDER, Some(10.0), 3, 30), Some(Ask::Levels(10)));
    assert_eq!(ask(SLIDER, Some(40.0), 3, 30), Some(Ask::Levels(30)));
    assert_eq!(ask(LESS, None, 1, 30), Some(Ask::Levels(1)));
    assert_eq!(ask(LESS, None, 5, 30), Some(Ask::Levels(4)));
    assert_eq!(ask(MORE, None, 30, 30), Some(Ask::Levels(30)));
    assert_eq!(ask("pour_5", None, 1, 30), Some(Ask::Levels(5)));
    assert_eq!(ask("pour_10", None, 1, 7), Some(Ask::Levels(7)));
    assert_eq!(ask("pour_all", None, 1, 21), Some(Ask::Levels(21)));
    assert_eq!(ask(GO, None, 3, 30), Some(Ask::Confirm));
    assert_eq!((ask("back", None, 3, 30), ask("fuel", None, 3, 30)), (None, None));
}

#[test]
fn the_chooser_texts_fit() {
    let most = Pour {
        levels: 999,
        points: 99_999,
        energy: 99_999,
    };
    for lang in Language::ALL {
        let mut lines: Vec<Label> = sum(Some(most)).to_vec();
        lines.extend(["charge_kept", "pour_changed", "pour_go", "back"].map(|key| crate::menu::key(key, Vec::new())));
        lines.push(crate::menu::key("charge_levels", vec![Label::text("999")]));
        for line in lines {
            let text = resolve(&lang, &line);
            assert!(width(&text) <= INNER as u32, "{lang:?}: {text}");
        }
    }
}

#[test]
fn ru_and_uk_have_every_en_key_with_the_same_places() {
    let lang = |code: &str| -> BTreeMap<String, String> {
        serde_json::from_value(json(&format!("assets/craftorio_idols/lang/{code}.json"))).unwrap()
    };
    let en = lang("en_us");
    for code in ["ru_ru", "uk_ua"] {
        let other = lang(code);
        for (key, text) in &en {
            let places = |text: &str| text.matches('%').count();
            assert_eq!(places(text), places(&other[key]), "{key} in {code}");
        }
        assert_eq!(en.len(), other.len(), "{code}");
    }
    for gone in ["charge_price", "charge_have"] {
        assert!(!en.contains_key(&format!("craftorio_idols.menu.{gone}")));
    }
}
