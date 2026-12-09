//! The menu in the two fuel modes (`idols-experience`, `idols-experience-amount`): the charge button left of the bar,
//! the way to the second view right of it, the fuel slot, and the texts.

use crate::charging::{BUTTON, Charging, slot_hint};
use crate::config::{Mode, Settings};
use crate::experience::{Grey, Offer, Player};
use crate::fit::Language;
use crate::list::{Sheet, entries};
use crate::menu::{EDGE, INNER, Page, View, fuel_layout, tree};
use crate::name::Name;
use crate::registry::{Idol, Kind, Registry};
use crate::taker::FUEL_SLOT;
use crate::tests::{idol, json};
use craftorio_ui::{Kind as Widget, Label, Node};
use std::collections::BTreeSet;

fn world() -> Registry {
    let mut all = Registry::default();
    all.add(idol(0, Kind::Player));
    all.add(Idol {
        pos: [2001, 64, 1],
        name: Name::typed("Far").unwrap(),
        ..idol(0, Kind::Player)
    });
    all
}

/// The view at the first idol of `world`, with `total` energy and `emeralds` in the slot.
fn view<'a>(all: &'a Registry, settings: &'a Settings, list: &'a [crate::list::Entry], total: u32) -> View<'a> {
    View {
        rename: true,
        fuel: true,
        total,
        emeralds: 0,
        source: all.get(1).unwrap(),
        typed: "",
        lang: Language::En,
        list,
        sheet: Sheet::default(),
        settings,
        price: None,
        refusal: None,
        charging: None,
        pour: Default::default(),
    }
}

fn settings(fuel: Mode) -> Settings {
    Settings {
        fuel,
        ..Settings::FALLBACK
    }
}

/// Every key of the labels and tooltips of a tree.
fn keys(node: &Node, out: &mut BTreeSet<String>) {
    fn label(text: &Label, out: &mut BTreeSet<String>) {
        if let Label::Key { key, args } = text {
            // the game's own keys are not the mod's
            if key.starts_with("craftorio_idols.") {
                out.insert(key.clone());
            }
            args.iter().for_each(|arg| label(arg, out));
        }
    }
    node.tooltip.iter().for_each(|line| label(line, out));
    match &node.kind {
        Widget::Label { text, .. } | Widget::Button { label: text, .. } => label(text, out),
        _ => {}
    }
    node.children().into_iter().for_each(|child| keys(child, out));
}

/// The item of an icon in a tree.
fn icons(node: &Node, out: &mut Vec<String>) {
    if let Widget::Icon { item: Some(item), .. } = &node.kind {
        out.push(item.clone());
    }
    node.children().into_iter().for_each(|child| icons(child, out));
}

fn tooltip(node: &Node) -> Vec<String> {
    let line = |label: &Label| match label {
        Label::Key { key, args } => {
            let args: Vec<String> = args.iter().map(|arg| format!("{arg:?}")).collect();
            format!("{key} {}", args.join(" "))
        }
        Label::Text { text } => text.clone(),
    };
    node.tooltip.iter().map(line).collect()
}

/// A player at `level` with an empty bar.
pub fn at(level: u32) -> Player {
    Player { level, progress: 0.0 }
}

/// The ids in the bar's row, from the left: the first id in each part, "" for a spacer.
fn bar_row(node: &Node) -> Option<Vec<String>> {
    fn first(node: &Node) -> Option<String> {
        node.id.clone().or_else(|| node.children().into_iter().find_map(first))
    }
    if let Widget::Row(group) = &node.kind
        && group.children.iter().any(|child| child.find("charge").is_some())
    {
        return Some(
            group
                .children
                .iter()
                .map(|child| first(child).unwrap_or_default())
                .collect(),
        );
    }
    node.children().into_iter().find_map(bar_row)
}

#[test]
fn the_button_is_left_of_the_bar_only_in_experience_mode() {
    let all = world();
    let known = crate::list::Known {
        idols: BTreeSet::from([1, 2]),
        stars: BTreeSet::new(),
    };
    let langs = ["en_us", "ru_ru", "uk_ua"].map(|lang| json(&format!("assets/craftorio_idols/lang/{lang}.json")));
    for fuel in [Mode::Emeralds, Mode::Experience] {
        let settings = settings(fuel);
        let list = entries(&all, &settings, &known, all.get(1).unwrap(), Language::En);
        let charging = (fuel == Mode::Experience).then(|| Charging::new(at(30), 0, &settings, false));
        for page in [Page::List, Page::Fuel, Page::Charge] {
            let shown = View {
                charging,
                ..view(&all, &settings, &list, 0)
            };
            let root = tree(&shown, page);
            craftorio_ui::tree::check(&root).expect("CUI takes the tree");
            let row = bar_row(&root).unwrap();
            let expected: Vec<&str> = match (fuel, page) {
                (Mode::Emeralds, Page::Fuel) => vec!["", "energy"],
                (Mode::Emeralds, _) => vec!["fuel", "energy"],
                (Mode::Experience, Page::Fuel) => vec![BUTTON, "energy", ""],
                (Mode::Experience, _) => vec![BUTTON, "energy", "fuel"],
            };
            assert_eq!(row, expected, "{fuel:?} {page:?}");
            let mut all_keys = BTreeSet::new();
            keys(&root, &mut all_keys);
            for (lang, key) in langs
                .iter()
                .flat_map(|lang| all_keys.iter().map(move |key| (lang, key)))
            {
                assert!(lang[key].is_string(), "{key}");
            }
        }
        let mut items = Vec::new();
        icons(&tree(&view(&all, &settings, &list, 0), Page::List), &mut items);
        let way = if fuel == Mode::Emeralds {
            "minecraft:emerald"
        } else {
            "craftorio_idols:idol"
        };
        assert!(items.contains(&way.to_owned()), "{fuel:?}");
    }
}

#[test]
fn the_button_greys_and_says_why() {
    let all = world();
    let settings = settings(Mode::Experience);
    let root = |charging, total| {
        let shown = View {
            charging: Some(charging),
            ..view(&all, &settings, &[], total)
        };
        tree(&shown, Page::List)
    };
    let ready = root(Charging::new(at(30), 0, &settings, false), 0);
    let node = ready.find(BUTTON).unwrap();
    assert!(node.active);
    let lines = tooltip(node);
    assert!(
        lines[1].contains("charge_levels") && lines[1].contains("30"),
        "{lines:?}"
    );
    assert!(lines[2].contains("107") && lines[2].contains("2140"), "{lines:?}");
    assert!(lines[3].contains("charge_kept"), "{lines:?}");
    for (player, total, grey) in [
        (at(0), 0, "charge_short"),
        (at(40), 63_000, "charge_whole"),
        (at(30), 64_000, "charge_full"),
    ] {
        let charging = Charging::new(player, total, &settings, false);
        let shown = root(charging, total);
        let node = shown.find(BUTTON).unwrap();
        assert!(
            !node.active && tooltip(node).iter().any(|line| line.contains(grey)),
            "{grey}"
        );
    }
    let creative = Charging::new(at(0), 1000, &settings, true);
    assert_eq!(creative.button, Ok(Offer::Fill(63_000)));
    let shown = root(creative, 1000);
    let node = shown.find(BUTTON).unwrap();
    assert!(node.active && !tooltip(node).iter().any(|line| line.contains("charge_levels")));
    let full = Charging::new(at(0), 64_000, &settings, true);
    assert_eq!(full.button, Err(Grey::Full));
    let rate = Settings {
        experience_per_emerald: 30,
        ..settings.clone()
    };
    let shown = View {
        charging: Some(Charging::new(at(30), 0, &rate, false)),
        ..view(&all, &rate, &[], 0)
    };
    assert!(tooltip(tree(&shown, Page::List).find(BUTTON).unwrap())[2].contains("3566"));
}

#[test]
fn an_idol_without_a_slot_gets_the_button_where_it_needs_fuel() {
    let all = world();
    let settings = Settings {
        admin_idols_free: false,
        ..settings(Mode::Experience)
    };
    let admin = View {
        fuel: false,
        charging: Some(Charging::new(at(30), 0, &settings, false)),
        ..view(&all, &settings, &[], 0)
    };
    for page in [Page::List, Page::Charge] {
        let root = tree(&admin, page);
        craftorio_ui::tree::check(&root).expect("CUI takes the tree");
        assert_eq!(bar_row(&root).unwrap(), [BUTTON, "energy"], "{page:?}");
    }
    let free = View {
        charging: None,
        ..admin
    };
    let root = tree(&free, Page::List);
    assert!(root.find(BUTTON).is_none() && root.find("energy").is_none());
}

#[test]
fn old_emeralds_show_on_the_right_button_and_slot() {
    let all = world();
    let settings = settings(Mode::Experience);
    let shown = View {
        emeralds: 4,
        charging: Some(Charging::new(at(30), 4000, &settings, false)),
        ..view(&all, &settings, &[], 4000)
    };
    let root = tree(&shown, Page::List);
    let mut items = Vec::new();
    icons(&root, &mut items);
    assert!(items.contains(&"minecraft:emerald".to_owned()) && root.find("count").is_some());
    assert!(tooltip(root.find("fuel").unwrap())[0].contains("menu.swap"));
    // the slot sits under the spacer at the right end of the row, and its hint follows it
    let at = |mode| fuel_layout(mode).grids[FUEL_SLOT as usize].at;
    assert_eq!(at(Mode::Emeralds), [EDGE[0] + 1.0, 30.0]);
    assert_eq!(at(Mode::Experience), [EDGE[0] + INNER - 17.0, 30.0]);
    assert_eq!(slot_hint([155.0, 32.0]), Some("craftorio_idols.menu.old_emeralds"));
    assert_eq!(slot_hint([10.0, 32.0]), None);
    assert_eq!(slot_hint([60.0, 32.0]), None);
}

#[test]
fn the_worth_of_experience_fits_the_fuel_view() {
    let settings = settings(Mode::Experience);
    for lang in [Language::En, Language::Ru, Language::Uk] {
        let text = craftorio_ui::text::resolve(&lang, &crate::charging::worth(&settings));
        assert!(
            crate::fit::width(&text) <= crate::menu::INNER as u32,
            "{lang:?}: {text}"
        );
    }
}
