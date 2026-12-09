//! Who may rename an idol (the setting `rename_by`), and that a rename keeps the binding.

use super::idol;
use crate::config::{RenameBy, Settings, bad_rename_by};
use crate::fit::Language;
use crate::list::{Known, entries};
use crate::name::Name;
use crate::registry::{Idol, Kind, Registry};
use crate::taker::{Asker, may_rename};
use craftorio_ui::text::resolve;
use std::collections::BTreeSet;

const ALEX: u128 = 0xA1;
const STEVE: u128 = 0x57;

fn who(player: u128, operator: bool) -> Asker {
    Asker { player, operator }
}

fn placed(placer: Option<u128>) -> Idol {
    Idol {
        placer,
        ..idol(2, Kind::Player)
    }
}

#[test]
fn own_lets_only_the_placer_rename() {
    let by = RenameBy::Own;
    assert!(may_rename(&placed(Some(ALEX)), who(ALEX, false), by), "the placer");
    assert!(
        may_rename(&placed(Some(ALEX)), who(ALEX, true), by),
        "an operator, his own"
    );
    assert!(
        !may_rename(&placed(Some(ALEX)), who(STEVE, false), by),
        "another player"
    );
    assert!(
        !may_rename(&placed(Some(ALEX)), who(STEVE, true), by),
        "an operator, not his own"
    );
    for idol in [placed(None), idol(1, Kind::Global), idol(3, Kind::Departure)] {
        for asker in [who(ALEX, false), who(STEVE, true)] {
            assert!(!may_rename(&idol, asker, by), "an idol with no placer");
        }
    }
}

#[test]
fn operators_lets_the_placer_and_an_operator_rename() {
    let by = RenameBy::Operators;
    assert!(may_rename(&placed(Some(ALEX)), who(ALEX, false), by), "the placer");
    assert!(
        !may_rename(&placed(Some(ALEX)), who(STEVE, false), by),
        "another player"
    );
    assert!(
        may_rename(&placed(Some(ALEX)), who(STEVE, true), by),
        "an operator, any idol"
    );
    for idol in [placed(None), idol(1, Kind::Global)] {
        assert!(!may_rename(&idol, who(ALEX, false), by), "a player, no placer");
        assert!(may_rename(&idol, who(STEVE, true), by), "an operator, no placer");
    }
}

#[test]
fn anyone_lets_every_player_rename() {
    let by = RenameBy::Anyone;
    for idol in [placed(Some(ALEX)), placed(None), idol(1, Kind::Global)] {
        assert!(may_rename(&idol, who(STEVE, false), by));
    }
}

#[test]
fn the_setting_reads_three_words_and_falls_back_to_own() {
    assert_eq!(Settings::default().rename_by, RenameBy::Own);
    let parse = |text: &str| Settings::parse(text).unwrap().rename_by;
    assert_eq!(parse(""), RenameBy::Own);
    assert_eq!(parse("rename_by = \"operators\""), RenameBy::Operators);
    assert_eq!(parse("rename_by = \"anyone\""), RenameBy::Anyone);
    assert_eq!(parse("rename_by = \"nobody\""), RenameBy::Own);
    assert_eq!(bad_rename_by("rename_by = \"nobody\""), Some("nobody".into()));
    assert_eq!(bad_rename_by("rename_by = \"own\""), None);
    assert_eq!(bad_rename_by("emerald = 5"), None);
    assert_eq!(Settings::parse(crate::config::DEFAULT).unwrap(), Settings::default());
}

#[test]
fn a_rename_keeps_the_binding() {
    let mut all = Registry::default();
    let mut add = |x| {
        all.add(Idol {
            pos: [x, 64, 0],
            placer: Some(ALEX),
            ..idol(0, Kind::Player)
        })
    };
    let (mine, near, far) = (add(0), add(10), add(20));
    let mut known = Known {
        idols: BTreeSet::from([mine, near, far]),
        stars: BTreeSet::from([mine]),
    };
    let place = |all: &Registry, id| all.get(id).unwrap().name.clone();
    let read = |name: &Name| resolve(&Language::En, &name.label());
    let taken = read(&place(&all, near));

    // Alex renames his idol to the place name of another one
    let before = all.get(mine).unwrap().clone();
    assert!(may_rename(&before, who(ALEX, false), RenameBy::Own));
    assert!(all.rename(mine, Name::typed(&taken).unwrap()));

    let after = all.get(mine).unwrap();
    assert_eq!(
        (after.id, after.pos, &after.dimension),
        (before.id, before.pos, &before.dimension)
    );
    assert_eq!(read(&after.name), taken);
    assert_eq!(
        all.at("minecraft:overworld", [0, 64, 0]).map(|idol| idol.id),
        Some(mine)
    );
    // the other idol gave the name way, and kept its own id
    assert_ne!(read(&place(&all, near)), taken);
    assert_eq!(all.all().count(), 3);
    // the lists and the stars are by id: nothing changed
    assert_eq!(known.idols, BTreeSet::from([mine, near, far]));
    assert_eq!(known.stars, BTreeSet::from([mine]));
    let source = all.get(far).unwrap();
    let ids: Vec<u32> = entries(&all, &Settings::default(), &known, source, Language::En)
        .iter()
        .map(|entry| entry.idol.id)
        .collect();
    assert_eq!(ids[0], mine, "still marked with a star, and first");
    assert!(ids.contains(&near));
    known.turn_star(mine);
    assert!(known.stars.is_empty());
}
