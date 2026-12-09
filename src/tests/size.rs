//! The list goes to the client in pages: one message of CUI has at most 32 KiB, and a player can know any number of idols.

use crate::config::Settings;
use crate::fit::Language;
use crate::list::{Entry, Known, ROWS, Sheet, entries};
use crate::menu::{Page, View, tree};
use crate::name::{LONGEST, Name};
use crate::registry::{Idol, Kind, Registry};
use crate::tests::idol;
use craftorio_ui::wire::{ToClient, pack};
use craftorio_ui::{Node, Place, Target};
use std::collections::BTreeSet;

/// A world of `count` idols beside the source, with the longest names and places far away.
fn world(count: u32) -> (Registry, Known) {
    let mut all = Registry::default();
    for n in 0..=count as i32 {
        all.add(Idol {
            pos: [-20_000_000 - n, -64, -20_000_000],
            dimension: ["minecraft:overworld", "some_mod:a_dimension_with_a_long_name"][n as usize % 2].into(),
            name: Name::typed(&"\"".repeat(LONGEST)).expect("a name"),
            ..idol(0, Kind::Player)
        });
    }
    let known = Known {
        idols: (1..=count + 1).collect(),
        stars: BTreeSet::from([2]),
    };
    (all, known)
}

/// The widgets of page `number`, its idols, and the page.
fn shown(all: &Registry, known: &Known, number: usize) -> (Node, Vec<Entry>, Sheet) {
    let settings = Settings::default();
    let source = all.get(1).expect("the source");
    let mut list = entries(all, &settings, known, source, Language::Ru);
    let sheet = Sheet::cut(&mut list, number);
    let view = View {
        rename: true,
        fuel: true,
        total: 0,
        emeralds: 64,
        source,
        typed: "",
        lang: Language::Ru,
        list: &list,
        sheet,
        settings: &settings,
        price: None,
        refusal: None,
        charging: None,
        pour: Default::default(),
    };
    (tree(&view, Page::List), list, sheet)
}

#[test]
fn the_menu_fits_into_a_message_with_any_number_of_idols() {
    for count in [1, 11, 12, 14, 50, 200] {
        let (all, known) = world(count);
        let of = shown(&all, &known, 0).2.of;
        let mut seen = BTreeSet::new();
        for number in 0..of {
            let (root, list, sheet) = shown(&all, &known, number);
            craftorio_ui::tree::check(&root).expect("CUI takes the tree");
            seen.extend(list.iter().map(|entry| entry.idol.id));
            assert_eq!(root.find("next").is_some(), of > 1, "one page needs no buttons");
            assert_eq!(sheet, Sheet { number, of });
            let message = ToClient::Attach {
                token: u32::MAX,
                owner: crate::NAMESPACE.into(),
                target: Target::menu(Page::List.menu()),
                place: Place::inside(7.0, 6.0),
                room: 0.0,
                stay: false,
                root,
            };
            assert!(pack(&message).is_some(), "{count} idols, page {number}");
        }
        assert_eq!(seen, (2..=count + 1).collect(), "each idol is on a page");
    }
}

#[test]
fn the_pages_turn() {
    let (all, known) = world(14);
    let (root, list, sheet) = shown(&all, &known, 0);
    assert_eq!((list.len(), sheet.of), (ROWS, 3));
    assert!(!root.find("before").unwrap().active && root.find("next").unwrap().active);
    assert_eq!((sheet.turned("before"), sheet.turned("next")), (None, Some(1)));
    // the idols of the last page are gone: the page before it shows
    let (root, list, sheet) = shown(&all, &known, 9);
    assert_eq!((list.len(), sheet.number), (2, 2));
    assert!(root.find("before").unwrap().active && !root.find("next").unwrap().active);
    assert_eq!((sheet.turned("before"), sheet.turned("next")), (Some(1), None));
    assert_eq!(sheet.turned("rename"), None);
}
