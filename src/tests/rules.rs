//! The style, the charge, the fuel, the cost and the settings.

use crate::charge::step;
use crate::config::{DEFAULT, Settings};
use crate::cost::cost;
use crate::fuel::Fuel;
use crate::particles::{chance, idle, learned};
use crate::registry::{Idol, Kind};
use crate::tests::idol;

#[test]
fn the_core_has_five_steps() {
    let steps = [
        (0, "c0"),
        (1, "c1"),
        (1_279, "c1"),
        (1_280, "c2"),
        (3_000, "c2"),
        (24_000, "c2"),
        (24_001, "c3"),
        (48_000, "c3"),
        (48_001, "c4"),
        (65_000, "c4"),
    ];
    for (total, name) in steps {
        assert_eq!(step(total, 1000), name, "{total}");
    }
}

fn fuel(emeralds: u32, rest: u32) -> Fuel {
    Fuel { emeralds, rest }
}

#[test]
fn a_jump_pays_from_the_rest_then_burns_emeralds() {
    assert_eq!(fuel(3, 400).pay(150, 1000), Some(fuel(3, 250)), "from the rest");
    assert_eq!(fuel(3, 100).pay(700, 1000), Some(fuel(2, 400)), "burns one");
    assert_eq!(fuel(0, 200).pay(600, 1000), None, "not enough");
    assert_eq!(fuel(9, 0).pay(3000, 1000), Some(fuel(6, 0)), "another dimension");
    assert_eq!(fuel(2, 999).pay(2999, 1000), Some(fuel(0, 0)), "all of it");
    assert_eq!(fuel(2, 999).pay(3000, 1000), None, "one too little");
    assert_eq!(fuel(0, 0).pay(0, 1000), Some(fuel(0, 0)), "free");
}

#[test]
fn the_rest_stays_under_an_emerald() {
    for rest in [0, 1, 500, 999] {
        for cost in (0..4000).step_by(37) {
            let before = fuel(5, rest);
            let after = before.pay(cost, 1000).expect("five emeralds are enough");
            assert!(after.rest < 1000);
            assert_eq!(after.total(1000) + cost, before.total(1000));
        }
    }
}

#[test]
fn the_slot_holds_64() {
    assert_eq!(fuel(60, 0).fits(10), 4);
    assert_eq!(fuel(64, 0).fits(1), 0);
    assert_eq!(fuel(0, 0).fits(64), 64);
}

fn far(x: i32) -> Idol {
    Idol {
        pos: [x, 64, 0],
        ..idol(2, Kind::Player)
    }
}

#[test]
fn a_jump_costs_its_way() {
    let settings = Settings::default();
    let from = Idol {
        pos: [0, 64, 0],
        ..idol(1, Kind::Player)
    };
    assert_eq!(cost(&settings, &from, &far(200)), 250);
    assert_eq!(cost(&settings, &from, &far(950)), 1000);
    assert_eq!(cost(&settings, &from, &far(5000)), 1000);
    let nether = Idol {
        dimension: "minecraft:the_nether".into(),
        ..far(1)
    };
    assert_eq!(cost(&settings, &from, &nether), 3000);
    let global = Idol {
        kind: Kind::Global,
        ..nether
    };
    assert_eq!(cost(&settings, &from, &global), 3000, "to the spawn, as to any idol");
    // an idol of the server is free, unless the settings make it pay with its own emeralds
    assert_eq!(cost(&settings, &global, &from), 0);
    assert!(settings.free(Kind::Departure) && !settings.free(Kind::Player));
    let pays = Settings {
        admin_idols_free: false,
        ..settings
    };
    assert_eq!(cost(&pays, &global, &from), 3000);
    assert!(!pays.free(Kind::Global));
}

#[test]
fn the_settings_file_has_the_owners_numbers() {
    assert_eq!(Settings::parse(DEFAULT), Ok(Settings::FALLBACK));
    assert_eq!(
        Settings::parse(""),
        Ok(Settings::FALLBACK),
        "a missing key has its default"
    );
    assert!(Settings::parse("base = \"much\"").is_err());
    assert!(Settings::parse("emerald = 0").is_err());
}

#[test]
fn particles_stay_round_the_idol_and_near_the_player() {
    // the game's own odds: about one look in 5 ticks beside the block, none from 32 blocks away
    assert!((0.15..0.25).contains(&chance([0, 0, 0])) && chance([8, 0, 0]) < chance([2, 0, 0]));
    assert_eq!((chance([32, 0, 0]), chance([0, -40, 0])), (0.0, 0.0));
    let mut draws = [0.0, 0.0, 0.999, 0.5, 0.5].into_iter().cycle();
    let mut rand = || draws.next().unwrap();
    let shown = idle([10, 64, -5], [0, 0, 0], &mut rand).expect("a draw of 0 shows them");
    for [x, y, z] in shown {
        assert!((9.75..=11.25).contains(&x) && y == 64.5 && (-5.25..=-3.75).contains(&z));
    }
    assert!(idle([0, 0, 0], [0, 0, 0], &mut || 0.9).is_none());
    assert_eq!(learned([0, 0, 0], &mut || 0.5).len(), 64);
}
