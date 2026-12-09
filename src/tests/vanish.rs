//! An idol leaves the registry only when its own block goes: a new look, a new charge or another idol does not take it
//! away (the owner's report of 2026-12-05: idols seemed to vanish from the list).

use super::idol;
use crate::game::block::went;
use crate::registry::{Idol, Kind, Registry};
use crate::style::Style;

const ALEX: u128 = 0xA1;

/// A player's idol at `pos`.
fn at(pos: [i32; 3], placer: Option<u128>) -> Idol {
    Idol {
        pos,
        placer,
        ..idol(0, Kind::Player)
    }
}

/// The spawn, three idols of the world and three of a player.
fn world() -> Registry {
    let mut all = Registry::default();
    all.add(Idol {
        pos: [-7, 68, 60],
        ..idol(0, Kind::Global)
    });
    for n in 1..=6 {
        let placer = (n > 3).then_some(ALEX);
        all.add(at([n * 100, 70, -n * 100], placer));
    }
    all
}

#[test]
fn a_new_look_or_charge_keeps_the_idol() {
    // a swap and the core change only the state of the same block
    assert!(!went("craftorio_idols:idol", "craftorio_idols:idol"));
    assert!(went("craftorio_idols:idol", "minecraft:air"));
    assert!(went("minecraft:air", "craftorio_idols:idol"));
    let mut all = world();
    let before: Vec<u32> = all.all().map(|idol| idol.id).collect();
    for id in before.iter().skip(1) {
        let look = Style::all().nth(*id as usize).unwrap_or_default();
        assert!(all.set_look(*id, look));
    }
    assert_eq!(all.all().map(|idol| idol.id).collect::<Vec<_>>(), before);
}

#[test]
fn a_new_idol_keeps_the_others() {
    let mut all = world();
    // the hook hears the new block before the item registers it: nothing stands there yet
    assert!(!all.remove_at("minecraft:overworld", [5, 64, 5]));
    let id = all.add(at([5, 64, 5], Some(ALEX)));
    assert_eq!((id, all.all().count()), (8, 8));
    // its upper half, one cell up, is no idol's place
    assert!(!all.remove_at("minecraft:overworld", [5, 65, 5]));
    assert_eq!(all.all().count(), 8);
}

#[test]
fn a_broken_idol_takes_only_itself() {
    let mut all = world();
    assert!(
        !all.remove_at("minecraft:the_nether", [400, 70, -400]),
        "another dimension"
    );
    assert!(all.remove_at("minecraft:overworld", [400, 70, -400]));
    let left: Vec<u32> = all.all().map(|idol| idol.id).collect();
    assert_eq!(left, [1, 2, 3, 4, 6, 7]);
}

#[test]
fn the_file_keeps_every_idol() {
    let all = world();
    let read = Registry::from_text(&all.to_text()).unwrap();
    assert_eq!(read, all);
    let placed = read.all().filter(|idol| idol.placer == Some(ALEX)).count();
    assert_eq!((read.all().count(), placed), (7, 3));
}
