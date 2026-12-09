//! Experience as the fuel (`idols-experience`, `idols-experience-amount`): the settings, the points, a pour of levels,
//! the most that fits, and the rules of the two modes.

use crate::config::{DEFAULT, Mode, Settings};
use crate::experience::{Grey, Offer, Player, Pour, Rate, button, most, pour};
use crate::fuel::Fuel;
use crate::points::{in_bar, needed, of_level, split, take, top, total};
use crate::world::EMERALDS;

#[test]
fn the_settings_choose_the_fuel() {
    let settings = Settings::parse(DEFAULT).unwrap();
    assert_eq!((settings.fuel, settings.experience_per_emerald), (Mode::Emeralds, 50));
    let old = Settings::parse("emerald = 1000\nbase = 50").unwrap();
    assert_eq!(
        (old.fuel, old.experience_per_emerald),
        (Mode::Emeralds, 50),
        "an old file"
    );
    let experience = Settings::parse("fuel = \"experience\"").unwrap();
    assert_eq!(experience.fuel, Mode::Experience);
    assert!(Settings::parse("fuel = \"gold\"").is_err());
    assert!(Settings::parse("experience_per_emerald = 0").is_err());
    assert!(Settings::parse("experience_per_emerald = 10001").is_err());
    assert!(Settings::parse("experience_per_emerald = 1").is_ok());
    assert!(Settings::parse("experience_per_emerald = 10000").is_ok());
}

#[test]
fn levels_have_their_points() {
    let mut sum = 0;
    for level in 0..=100 {
        assert_eq!(of_level(level), sum, "level {level}");
        assert_eq!(split(sum), (level, 0), "back to level {level}");
        assert_eq!(split(sum + u64::from(needed(level)) - 1), (level, needed(level) - 1));
        sum += u64::from(needed(level));
    }
    assert_eq!((needed(0), needed(18), needed(30), needed(40)), (7, 52, 112, 202));
    assert_eq!(of_level(30), 1395);
}

#[test]
fn a_bar_counts_its_points() {
    for level in [0, 15, 29, 30, 60] {
        for points in 0..needed(level) {
            let progress = points as f32 / needed(level) as f32;
            assert_eq!(in_bar(level, progress), points, "level {level}");
        }
    }
    assert_eq!(in_bar(29, 57.6 / 107.0), 57, "a part of a point is the player's loss");
    assert_eq!(in_bar(5, 1.0), needed(5) - 1, "a bar is never full");
    assert_eq!(total(5, 0.0), 55);
}

#[test]
fn a_price_takes_points() {
    assert_eq!(take(30, 0.0, 50), Some((29, 57)));
    assert_eq!(take(5, 0.0, 50), Some((0, 5)));
    assert_eq!(take(18, 0.0, 50), Some((16, 39)));
    assert_eq!(take(0, 0.0, 0), Some((0, 0)));
    assert_eq!(take(0, 0.5, 4), None, "too few points");
    assert_eq!(take(5, 0.0, 56), None);
    for level in 0..60 {
        for price in [1, 7, 50, 333] {
            let before = total(level, 0.3);
            if let Some((after, bar)) = take(level, 0.3, price) {
                let after = of_level(after) + u64::from(bar);
                assert!(after <= before - u64::from(price), "level {level}, price {price}");
            }
        }
    }
}

const RATE: Rate = Rate {
    emerald: 1000,
    points: 50,
};

/// A player at `level` with an empty bar.
fn at(level: u32) -> Player {
    Player { level, progress: 0.0 }
}

#[test]
fn the_top_levels_have_their_points() {
    assert_eq!([1, 3, 30].map(|n| top(30, 0.0, n)), [Some(107), Some(306), Some(1395)]);
    assert_eq!(top(30, 0.5, 1), Some(110), "half a bar");
    assert_eq!(take(30, 0.5, 110), Some((29, 53)), "the bar keeps its share");
    assert_eq!(top(5, 0.0, 5), Some(55));
    assert_eq!(top(18, 0.0, 1), Some(47));
    assert_eq!((top(30, 0.0, 0), top(30, 0.0, 31), top(0, 0.5, 1)), (None, None, None));
    for level in 0..70 {
        for levels in 1..=level {
            for progress in [0.0, 0.3, 0.5, 0.99] {
                let price = top(level, progress, levels).unwrap();
                let after = (level - levels, in_bar(level - levels, progress));
                assert_eq!(take(level, progress, price), Some(after), "{level} {levels} {progress}");
            }
        }
    }
}

#[test]
fn points_give_energy_rounded_down() {
    assert_eq!(RATE.energy(107), 2140);
    assert_eq!(
        Rate {
            emerald: 1000,
            points: 30
        }
        .energy(107),
        3566
    );
    assert_eq!(
        Rate {
            emerald: 100_000,
            points: 1
        }
        .energy(u32::MAX),
        u32::MAX
    );
    let pour_of = |player, levels| pour(player, levels, RATE).unwrap();
    assert_eq!(
        pour_of(at(30), 3),
        Pour {
            levels: 3,
            points: 306,
            energy: 6120
        }
    );
    assert_eq!(
        pour_of(at(30), 10),
        Pour {
            levels: 10,
            points: 845,
            energy: 16_900
        }
    );
    assert_eq!(
        pour_of(at(5), 5),
        Pour {
            levels: 5,
            points: 55,
            energy: 1100
        }
    );
    assert_eq!(pour_of(at(18), 1).energy, 940);
    assert_eq!(
        pour_of(
            Player {
                level: 30,
                progress: 0.5
            },
            1
        )
        .energy,
        2200
    );
    assert_eq!(pour(at(3), 4, RATE), None);
}

#[test]
fn the_most_fits_the_idol() {
    assert_eq!(most(at(45), 0, RATE), 21);
    assert_eq!(pour(at(45), 21, RATE).unwrap().energy, 63_840);
    assert_eq!(pour(at(45), 22, RATE).unwrap().energy, 65_380);
    assert_eq!(most(at(40), 63_000, RATE), 0);
    assert_eq!(most(at(30), 60_000, RATE), 1, "nearly full");
    assert_eq!(most(at(30), 0, RATE), 30);
    assert_eq!(most(at(0), 0, RATE), 0);
    // old emeralds count: 63 of them leave room for 1000
    let old = Fuel { emeralds: 63, rest: 0 }.total(1000);
    assert_eq!(most(at(10), old, RATE), 2);
}

#[test]
fn the_button_says_why_it_is_grey() {
    assert_eq!(button(at(30), 0, RATE, false), Ok(Offer::Levels(30)));
    assert_eq!(button(at(0), 0, RATE, false), Err(Grey::TooLittle));
    assert_eq!(button(at(40), 63_000, RATE, false), Err(Grey::NoWhole));
    assert_eq!(button(at(30), 64_000, RATE, false), Err(Grey::Full));
    assert_eq!(button(at(30), 65_000, RATE, false), Err(Grey::Full));
    assert_eq!(
        button(at(0), 1000, RATE, true),
        Ok(Offer::Fill(63_000)),
        "creative fills"
    );
    assert_eq!(button(at(0), 64_000, RATE, true), Err(Grey::Full));
}

#[test]
fn emeralds_go_in_only_in_emerald_mode() {
    assert!(Mode::Emeralds.takes_emeralds());
    assert!(!Mode::Experience.takes_emeralds());
}

#[test]
fn an_idol_of_the_world_gets_its_first_fuel() {
    let empty = Fuel::default();
    let emeralds = empty.stocked(Mode::Emeralds, EMERALDS, 1000);
    assert_eq!(emeralds, Fuel { emeralds: 3, rest: 0 });
    let energy = empty.stocked(Mode::Experience, EMERALDS, 1000);
    assert_eq!(
        energy,
        Fuel {
            emeralds: 0,
            rest: 3000
        }
    );
    let full = Fuel { emeralds: 63, rest: 10 };
    assert_eq!(full.stocked(Mode::Emeralds, 3, 1000), Fuel { emeralds: 64, rest: 10 });
}

#[test]
fn a_rest_from_experience_pays_first() {
    let fuel = Fuel { emeralds: 5, rest: 200 };
    assert_eq!(fuel.pay(700, 1000), Some(Fuel { emeralds: 4, rest: 500 }));
    let charged = Fuel {
        emeralds: 0,
        rest: 3000,
    };
    assert_eq!(
        charged.pay(1000, 1000),
        Some(Fuel {
            emeralds: 0,
            rest: 2000
        })
    );
    let both = Fuel {
        emeralds: 2,
        rest: 3000,
    };
    assert_eq!(both.pay(3500, 1000), Some(Fuel { emeralds: 1, rest: 500 }));
}
