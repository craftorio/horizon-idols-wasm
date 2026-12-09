//! Who takes emeralds out, the answer of Grief Protection, and where a player arrives.

use crate::arrive::{Ground, Spot, in_front, spot, top, yaw};
use crate::config::Settings;
use crate::game::blast::damage;
use crate::game::guard::dug;
use crate::game::solid::factor;
use crate::game::swap::refusal;
use crate::game::text;
use crate::game::wither::{Curse, Next, Now};
use crate::land::{answer, question};
use crate::registry::Kind;
use crate::swap::{IN, OUT, Price, Touch, price, touch};
use crate::taker::{Asker, Click, Land, Maker, is_own, may_break, may_take, takes};
use crate::world::Place;
use std::collections::{BTreeSet, HashMap};

const ALEX: u128 = 0xA1;
const STEVE: u128 = 0x57;

fn asker(player: u128) -> Asker {
    Asker {
        player,
        operator: false,
    }
}

#[test]
fn the_owner_of_the_land_takes_the_emeralds() {
    // Alex placed the idol.
    let take = |land, player| may_take(Kind::Player, Maker::Player(ALEX), land, asker(player));
    assert!(take(Land::Player(STEVE), STEVE));
    assert!(!take(Land::Player(STEVE), ALEX), "the placer on another player's land");
    assert!(take(Land::Free, ALEX) && !take(Land::Free, STEVE));
    assert!(!take(Land::Server, ALEX) && !take(Land::Unknown, ALEX));
    for kind in [Kind::Global, Kind::Departure] {
        for maker in [Maker::Player(ALEX), Maker::World { locked: false }] {
            assert!(!may_take(kind, maker, Land::Free, asker(ALEX)));
            assert!(!may_take(kind, maker, Land::Player(ALEX), asker(ALEX)));
        }
    }
    let operator = Asker {
        player: STEVE,
        operator: true,
    };
    for land in [Land::Free, Land::Server, Land::Player(ALEX), Land::Unknown] {
        assert!(may_take(Kind::Global, Maker::World { locked: true }, land, operator));
    }
}

#[test]
fn an_idol_that_is_not_the_players_own_is_destroyed() {
    let operator = |player| Asker { player, operator: true };
    let placed = Maker::Player(ALEX);
    let own = |land, player| is_own(Kind::Player, placed, land, asker(player));
    assert!(
        own(Land::Free, ALEX) && !own(Land::Free, STEVE),
        "outside a claim the placer"
    );
    assert!(own(Land::Player(STEVE), STEVE), "in a claim its owner");
    assert!(!own(Land::Player(STEVE), ALEX), "a trusted builder, also the placer");
    for land in [Land::Free, Land::Player(STEVE), Land::Server] {
        assert!(is_own(Kind::Player, placed, land, operator(STEVE)), "an operator");
        // an idol of the world is nobody's
        for maker in [Maker::World { locked: false }, Maker::World { locked: true }] {
            assert!(!is_own(Kind::Player, maker, land, asker(STEVE)));
            assert!(!is_own(Kind::Player, maker, land, operator(STEVE)));
        }
        let admin = Maker::World { locked: false };
        assert!(is_own(Kind::Global, admin, land, operator(STEVE)) && !is_own(Kind::Global, admin, land, asker(STEVE)));
    }
}

#[test]
fn an_idol_of_the_world_belongs_to_everyone() {
    let (open, locked) = (Maker::World { locked: false }, Maker::World { locked: true });
    let take = |maker, land, player| may_take(Kind::Player, maker, land, asker(player));
    // the setting off: anyone outside a claim, in a claim its owner
    assert!(take(open, Land::Free, ALEX) && take(open, Land::Player(ALEX), ALEX));
    assert!(!take(open, Land::Player(ALEX), STEVE) && !take(open, Land::Server, ALEX));
    assert!(may_break(open, asker(ALEX)) && may_break(Maker::Player(STEVE), asker(ALEX)));
    // the setting on: operators only, not the owner of the claim either
    let operator = Asker {
        player: ALEX,
        operator: true,
    };
    for land in [Land::Free, Land::Player(ALEX), Land::Server, Land::Unknown] {
        assert!(!take(locked, land, ALEX) && may_take(Kind::Player, locked, land, operator));
    }
    assert!(!may_break(locked, asker(ALEX)) && may_break(locked, operator));
}

#[test]
fn each_setting_is_for_its_own_idols() {
    let settings = Settings::parse("village_idols_need_operator = true").expect("settings");
    assert!(settings.locked(Place::Village) && !settings.locked(Place::Wild));
    let settings = Settings::parse("wild_idols_need_operator = true").expect("settings");
    assert!(!settings.locked(Place::Village) && settings.locked(Place::Wild));
    for place in [Place::Village, Place::Wild] {
        assert_eq!(Place::parse(place.name()), place);
        assert!(
            !Settings::parse(crate::config::DEFAULT)
                .expect("the default")
                .locked(place)
        );
    }
}

#[test]
fn an_idol_of_others_is_twice_as_hard_as_obsidian() {
    // the share of a block that a tool breaks in a tick: speed / hardness / 30, or / 100 without the right tool
    let idol = |right_for_obsidian: bool| factor(true, right_for_obsidian) / 1.5 / 30.0;
    assert!((idol(true) - 1.0 / 100.0 / 30.0).abs() < 1e-7, "a diamond pickaxe");
    assert!((idol(false) - 1.0 / 100.0 / 100.0).abs() < 1e-7, "an iron pickaxe");
    assert!(
        (factor(false, false) / 1.5 / 100.0 - 1.0 / 100.0 / 100.0).abs() < 1e-7,
        "a hand"
    );
}

#[test]
fn a_swap_costs_levels() {
    let costs = |level, enough| assert_eq!(price(3, level, false), Some(Price { levels: 3, enough }));
    costs(3, true);
    costs(2, false);
    assert_eq!(price(3, 0, true), None, "a creative player");
    assert_eq!(price(0, 0, false), None, "free by the setting");
    assert_eq!(Settings::default().swap_levels, 3);
}

#[test]
fn the_wither_waits_for_a_rescue() {
    let now = |health, withers, heals| Now { health, withers, heals };
    let fresh = || Curse::new(4, 30);
    let mut curse = fresh();
    let blows = (0..20)
        .filter(|_| curse.next(now(20.0, true, false)) == Next::Hurt)
        .count();
    assert_eq!(blows, 4, "a blow each 5 ticks");
    assert_eq!(fresh().next(now(7.5, false, false)), Next::End, "milk");
    assert_eq!(fresh().next(now(1.0, false, true)), Next::End, "a totem");
    // Knockout keeps a downed player at 1 health, without effects
    assert_eq!(curse.next(now(1.0, false, false)), Next::Weaken(579));
    assert_eq!(curse.next(now(1.0, true, false)), Next::Wait, "he bleeds out slowly");
    assert_eq!(curse.next(now(6.0, true, false)), Next::End, "somebody got him up");
    assert_eq!(Curse::new(1, 0).next(now(20.0, true, false)), Next::End);
    // the explosion: a creeper's power at 3, nothing far away
    assert!((damage(6.0, 2.5) - 60.5).abs() < 0.5 && damage(3.0, 2.5) < 25.0);
    assert_eq!(damage(6.0, 12.0), 1.0);
}

#[test]
fn every_click_on_the_slots_of_a_swap_is_known() {
    // 1: the idol on the cursor; 2: the one in the clicked slot
    let idol = |slot, mode, carried, clicked| touch(slot, mode, carried, clicked);
    assert_eq!(idol(IN, 0, Some(1), None), Some(Touch::Puts(Some(1))));
    assert_eq!(idol(20, 1, None, Some(2)), Some(Touch::Puts(Some(2))), "shift-click");
    assert_eq!(idol(IN, 2, None, None), Some(Touch::Puts(None)), "a number key");
    for (slot, mode) in [(OUT, 0), (OUT, 1), (OUT, 2), (OUT, 4), (IN, 0), (IN, 1), (IN, 4)] {
        assert_eq!(idol(slot, mode, None, Some(2)), Some(Touch::Takes), "{slot} {mode}");
    }
    assert_eq!(idol(OUT, 0, Some(1), Some(2)), Some(Touch::Takes));
    assert_eq!(idol(20, 6, Some(1), None), Some(Touch::Takes), "a double-click");
    // the emeralds, and another item in the inventory
    for mode in [0, 1, 2, 4] {
        assert_eq!(idol(0, mode, Some(1), None), None, "{mode}");
        assert_eq!(idol(20, mode, Some(1), None), None, "{mode}");
    }
}

#[test]
fn a_player_reads_why_he_cannot_swap() {
    let price = |enough| Some(Price { levels: 3, enough });
    assert_eq!(refusal(true, price(true)), None);
    assert_eq!(refusal(true, None), None, "a free swap");
    assert_eq!(refusal(true, price(false)), Some(text::NO_LEVELS));
    assert_eq!(refusal(false, price(true)), Some(text::NOT_SWAPPER));
}

#[test]
fn every_click_that_takes_is_known() {
    let click = |slot, mode, same_on_cursor| {
        takes(Click {
            slot,
            mode,
            same_on_cursor,
        })
    };
    assert!(click(0, 0, false), "pickup");
    assert!(!click(0, 0, true), "puts emeralds in");
    assert!(
        click(0, 1, false) && click(0, 2, false) && click(0, 4, false),
        "shift, a number key, Q"
    );
    assert!(click(12, 6, true), "a double-click in the inventory");
    assert!(!click(12, 6, false) && !click(12, 0, false) && !click(12, 1, false));
}

#[test]
fn the_answers_of_grief_protection() {
    let question = question("minecraft:the_nether", [4, 70, -9]);
    assert_eq!(question, "adminclaim owner 4 -9 minecraft:the_nether");
    let read = |line: &str| answer(&[line.to_owned()]);
    assert_eq!(read("claim owner: none"), Land::Free);
    assert_eq!(read("claim owner: server"), Land::Server);
    let uuid = "claim owner: dd823a0c-b94a-369f-acd6-ddd287e3180e";
    assert_eq!(read(uuid), Land::Player(0xdd82_3a0c_b94a_369f_acd6_ddd2_87e3_180e));
    assert_eq!(read("claim owner: Steve"), Land::Unknown);
    assert_eq!(read("Incorrect argument for command"), Land::Unknown);
    assert_eq!(answer(&[]), Land::Unknown);
}

/// A flat floor at y 64, with blocks by place: 1.0 a full block, 0.5 a slab, 0.0 a hole under the cell.
#[derive(Default)]
struct Grid(HashMap<[i32; 3], f64>);

impl Grid {
    fn solid(&self, pos: [i32; 3]) -> f64 {
        self.0.get(&pos).copied().unwrap_or(if pos[1] < 64 { 1.0 } else { 0.0 })
    }
}

impl Ground for Grid {
    fn floor(&self, pos: [i32; 3]) -> Option<f64> {
        let below = self.solid([pos[0], pos[1] - 1, pos[2]]);
        match self.solid(pos) {
            0.0 => (below >= 1.0).then_some(0.0),
            height => Some(height),
        }
    }
    fn room(&self, [x, y, z]: Spot) -> bool {
        let cell = |y: f64| [x, y, z].map(|c| c.floor() as i32);
        let feet = self.solid(cell(y)) <= y - y.floor();
        feet && self.solid(cell(y + 1.0)) == 0.0 && self.solid(cell(y + 1.8)) == 0.0
    }
}

const IDOL: [i32; 3] = [0, 64, 0];

#[test]
fn a_player_arrives_in_front() {
    assert_eq!(spot(&Grid::default(), IDOL, "south"), [0.5, 64.0, 1.5]);
    assert_eq!(in_front(IDOL, "north"), [0.5, 64.0, -0.5]);
    assert_eq!((yaw("south"), yaw("north"), yaw("west")), (0.0, 180.0, 90.0));
}

#[test]
fn a_wall_in_front_sends_him_to_a_side() {
    let wall = HashMap::from([([0, 64, 1], 1.0), ([0, 65, 1], 1.0)]);
    assert_eq!(spot(&Grid(wall), IDOL, "south"), [-0.5, 64.0, 0.5]);
    let low = HashMap::from([([0, 65, 1], 1.0)]);
    assert_eq!(
        spot(&Grid(low), IDOL, "south"),
        [-0.5, 64.0, 0.5],
        "no room for the head"
    );
}

#[test]
fn walls_all_round_send_him_to_the_top() {
    let sides = [[0, 1], [0, -1], [1, 0], [-1, 0]];
    let walls = sides
        .iter()
        .flat_map(|[x, z]| [([*x, 64, *z], 1.0), ([*x, 65, *z], 1.0)]);
    assert_eq!(spot(&Grid(walls.collect()), IDOL, "south"), top(IDOL));
}

#[test]
fn a_slab_is_a_floor() {
    let slab = HashMap::from([([0, 64, 1], 0.5)]);
    assert_eq!(spot(&Grid(slab), IDOL, "south"), [0.5, 64.5, 1.5]);
}

#[test]
fn an_idol_on_a_pedestal_has_its_spot_at_the_foot() {
    let on = [0, 66, 0];
    let pedestal = HashMap::from([([0, 64, 0], 1.0), ([0, 65, 0], 1.0)]);
    assert_eq!(spot(&Grid(pedestal), on, "south"), [0.5, 64.0, 1.5]);
}

#[test]
fn a_players_own_idols_are_only_those_that_stand() {
    let old = BTreeSet::from([1, 2, 3]);
    let stands = |id: u32| id != 1;
    assert_eq!(dug(&old, 4, true, stands), BTreeSet::from([2, 3, 4]));
    assert_eq!(
        dug(&old, 3, false, stands),
        BTreeSet::from([2]),
        "the land is another player's now"
    );
}
