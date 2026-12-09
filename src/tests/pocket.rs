//! The totems' rules without the game (`idols-totems`): what a stack keeps, the tooltip, the price from a spot, the
//! channel and its cancels, the settings.

use crate::config::Settings;
use crate::cost::{Start, cost, cost_from};
use crate::name::Name;
use crate::pocket::channel::{self, Seen, Step, Why};
use crate::pocket::data::{self, Held};
use crate::pocket::{Kind, lore, most};
use crate::registry::{Idol, Kind as Idols};
use crate::tests::idol;
use mod_api::{Compound, Tag};

fn custom(ours: Compound) -> Compound {
    let mut custom = Compound::new();
    custom.insert("craftorio_idols".into(), Tag::Compound(ours));
    custom.insert("other".into(), Tag::Int(7));
    let mut all = Compound::new();
    all.insert(data::CUSTOM_DATA.into(), Tag::Compound(custom));
    all
}

#[test]
fn an_empty_stack_keeps_nothing() {
    assert_eq!(data::read(None), Held::default());
    assert_eq!(data::read(Some(&Compound::new())), Held::default());
}

#[test]
fn each_key_reads_and_wrong_types_read_as_none() {
    let mut ours = Compound::new();
    ours.insert("charge".into(), Tag::Int(2500));
    ours.insert("bound".into(), Tag::Int(4));
    ours.insert("home".into(), Tag::String("9".into()));
    let held = data::read(Some(&custom(ours)));
    assert_eq!(
        held,
        Held {
            charge: 2500,
            bound: Some(4),
            home: None,
            near: false,
        }
    );
    let mut negative = Compound::new();
    negative.insert("charge".into(), Tag::Int(-5));
    assert_eq!(data::read(Some(&custom(negative))).charge, 0);
}

#[test]
fn a_patch_round_trips_and_keeps_other_custom_data() {
    let held = Held {
        charge: 3000,
        bound: Some(12),
        home: Some(3),
        near: false,
    };
    let before = custom(Compound::new());
    let patch = data::patch(
        Some(&before),
        held,
        Some("desert"),
        0,
        lore::lines(Kind::Straw, held, None),
    );
    assert_eq!(data::read(Some(&patch)), held);
    let Some(Tag::Compound(custom)) = patch.get(&data::CUSTOM_DATA.into()) else {
        panic!()
    };
    assert_eq!(custom.get(&"other".into()), Some(&Tag::Int(7)));
    let Some(Tag::Compound(model)) = patch.get(&data::MODEL.into()) else {
        panic!()
    };
    assert_eq!(
        model.get(&"strings".into()),
        Some(&Tag::List(vec![Tag::String("desert".into())]))
    );
    assert!(data::same(Some(&patch), &patch));
}

#[test]
fn an_unbound_patch_removes_the_look() {
    let patch = data::patch(None, Held::default(), None, 0, Vec::new());
    assert!(patch.contains_key(&format!("!{}", data::MODEL).as_str().into()));
    assert!(data::same(Some(&patch), &patch));
    let mut with_look = patch.clone();
    with_look.insert(data::MODEL.into(), Tag::Compound(Compound::new()));
    assert!(!data::same(Some(&with_look), &patch));
}

#[test]
fn the_tooltip_names_the_idol_or_says_none() {
    let name = Name::typed("Base").unwrap();
    let held = Held {
        charge: 2550,
        ..Held::default()
    };
    fn flat(tag: &Tag) -> String {
        match tag {
            Tag::String(text) => text.to_string_lossy(),
            Tag::List(all) => all.iter().map(flat).collect::<Vec<_>>().join(" "),
            Tag::Compound(all) => all.values().map(flat).collect::<Vec<_>>().join(" "),
            _ => String::new(),
        }
    }
    let text = |kind, idol| {
        lore::lines(kind, held, idol)
            .iter()
            .map(flat)
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert!(text(Kind::Straw, Some(&name)).contains(lore::BOUND) && text(Kind::Straw, Some(&name)).contains("Base"));
    assert!(text(Kind::Straw, None).contains(lore::UNBOUND));
    assert!(text(Kind::Wither, Some(&name)).contains(lore::HOME));
    assert!(text(Kind::Wither, None).contains(lore::NO_HOME));
    assert!(text(Kind::Wither, None).contains("2550"));
}

fn far(dimension: &str, pos: [i32; 3]) -> Idol {
    Idol {
        dimension: dimension.into(),
        pos,
        ..idol(5, Idols::Player)
    }
}

#[test]
fn a_jump_from_a_spot_costs_as_from_an_idol() {
    let settings = Settings::default();
    let spot = Start::spot("minecraft:overworld", [1, 64, 401]);
    let base = far("minecraft:overworld", [1, 64, 1]);
    // 50 + 400 blocks: a straw totem with 3000 keeps 2550 (spec totem-charge)
    assert_eq!(cost_from(&settings, &spot, &base), 450);
    assert_eq!(
        3000 - Kind::Straw.price(cost_from(&settings, &spot, &base), &settings),
        2550
    );
    let from_idol = Idol {
        pos: [1, 64, 401],
        ..idol(1, Idols::Player)
    };
    assert_eq!(cost(&settings, &from_idol, &base), 450);
}

#[test]
fn a_spot_never_jumps_free_and_the_wither_pays_three_times() {
    let settings = Settings::default();
    let nether = far("minecraft:the_nether", [0, 64, 0]);
    let spot = Start::spot("minecraft:overworld", [0, 64, 0]);
    assert_eq!(
        Kind::Wither.price(cost_from(&settings, &spot, &nether), &settings),
        9000
    );
    // a spot is no idol of the server; only the short way is free
    let near = far("minecraft:overworld", [0, 64, 10]);
    assert_eq!(cost_from(&settings, &spot, &near), 0);
    let no_free_way = Settings {
        free_distance: 0,
        ..settings.clone()
    };
    assert_eq!(cost_from(&no_free_way, &spot, &near), 60);
    let far_away = far("minecraft:overworld", [0, 64, 100_000]);
    assert_eq!(
        Kind::Wither.price(cost_from(&settings, &spot, &far_away), &settings),
        3000
    );
    assert_eq!(Kind::Wither.price(u32::MAX, &settings), u32::MAX);
}

#[test]
fn a_totem_holds_a_full_slot() {
    assert_eq!(most(&Settings::default()), 64_000);
}

fn seen(elapsed: u32) -> Seen {
    Seen {
        elapsed,
        moved: 0.0,
        hurt: false,
        in_hand: true,
        here: true,
    }
}

#[test]
fn a_channel_waits_then_jumps() {
    let settings = Settings::default();
    assert_eq!(channel::ticks(&settings), 80);
    assert_eq!(channel::step(seen(40), &settings), Step::Wait(0.5));
    assert_eq!(channel::step(seen(80), &settings), Step::Jump);
}

#[test]
fn each_cancel_and_its_setting() {
    let on = Settings::default();
    let moved = Seen { moved: 0.6, ..seen(40) };
    let hurt = Seen { hurt: true, ..seen(79) };
    assert_eq!(channel::step(moved, &on), Step::Cancel(Why::Moved));
    assert_eq!(channel::step(Seen { moved: 0.4, ..seen(40) }, &on), Step::Wait(0.5));
    assert_eq!(channel::step(hurt, &on), Step::Cancel(Why::Hurt));
    assert_eq!(
        channel::step(
            Seen {
                in_hand: false,
                ..seen(10)
            },
            &on
        ),
        Step::Cancel(Why::Hand)
    );
    assert_eq!(
        channel::step(
            Seen {
                here: false,
                ..seen(10)
            },
            &on
        ),
        Step::Cancel(Why::Gone)
    );
    let off = Settings {
        totem_cancel_on_move: false,
        totem_cancel_on_damage: false,
        ..on
    };
    assert_eq!(channel::step(moved, &off), Step::Wait(0.5));
    assert_eq!(channel::step(Seen { hurt: true, ..seen(80) }, &off), Step::Jump);
    // the hand and leaving cancel whatever the settings say
    assert_eq!(
        channel::step(
            Seen {
                in_hand: false,
                ..seen(10)
            },
            &off
        ),
        Step::Cancel(Why::Hand)
    );
}

#[test]
fn a_short_use_is_a_click() {
    assert!(channel::is_click(0) && channel::is_click(5));
    assert!(!channel::is_click(6));
}

#[test]
fn the_view_narrows_smoothly_to_the_end() {
    assert_eq!(channel::view(0.0), 1.0);
    assert!((channel::view(1.0) - channel::NARROW).abs() < 1e-6);
    assert!(channel::view(0.5) < channel::view(0.25) && channel::view(0.5) > channel::NARROW);
    assert_eq!(channel::view(2.0), channel::view(1.0));
}

#[test]
fn the_six_settings_and_their_ranges() {
    let settings = Settings::parse(crate::config::DEFAULT).unwrap();
    assert_eq!(settings, Settings::default());
    assert_eq!(Kind::Straw.cooldown(&settings), 600);
    assert_eq!(Kind::Wither.cooldown(&settings), 600);
    let with = |line: &str| {
        Settings::parse(&format!(
            "{}\n{line}\n",
            crate::config::DEFAULT.replace(line.split(" =").next().unwrap(), "# was")
        ))
    };
    assert!(with("totem_channel_seconds = 0").is_err());
    assert!(with("totem_channel_seconds = 60").is_ok());
    assert!(with("straw_totem_cooldown_seconds = 3601").is_err());
    assert!(with("wither_totem_cooldown_seconds = 0").is_ok());
    assert!(with("wither_totem_price_factor = 0").is_err());
    assert!(with("wither_totem_price_factor = 100").is_ok());
    assert!(!with("totem_cancel_on_move = false").unwrap().totem_cancel_on_move);
    assert!(!with("totem_cancel_on_damage = false").unwrap().totem_cancel_on_damage);
}

#[test]
fn the_items_are_known_by_their_ids() {
    for kind in Kind::ALL {
        assert_eq!(Kind::of_item(kind.item()), Some(kind));
    }
    assert_eq!(Kind::of_item("minecraft:stick"), None);
}

#[test]
fn a_channel_shivers_harder_toward_its_end_and_then_stills() {
    use crate::game::pocket::cast::shiver;
    assert_eq!([0.0, 0.2, 0.4, 0.7, 1.0].map(shiver), [1, 1, 2, 3, 3]);
    let wither = data::patch(None, Held::default(), None, 2, Vec::new());
    let Some(Tag::Compound(model)) = wither.get(&data::MODEL.into()) else {
        panic!()
    };
    assert_eq!(
        model.get(&"floats".into()),
        Some(&Tag::List(vec![Tag::Float(2.0f32.to_bits())]))
    );
    assert!(model.get(&"strings".into()).is_none());
    let desert = data::patch(None, Held::default(), Some("desert"), 3, Vec::new());
    let Some(Tag::Compound(model)) = desert.get(&data::MODEL.into()) else {
        panic!()
    };
    assert!(model.get(&"strings".into()).is_some() && model.get(&"floats".into()).is_some());
    let still = data::patch(Some(&desert), Held::default(), Some("desert"), 0, Vec::new());
    assert!(!data::same(Some(&desert), &still));
    let Some(Tag::Compound(model)) = still.get(&data::MODEL.into()) else {
        panic!()
    };
    assert!(model.get(&"floats".into()).is_none());
}

#[test]
fn a_charged_totem_glints_and_an_empty_one_does_not() {
    let charged = Held {
        charge: 1,
        ..Held::default()
    };
    let lit = data::patch(None, charged, None, 0, Vec::new());
    assert_eq!(lit.get(&data::GLINT.into()), Some(&Tag::Byte(1)));
    let empty = data::patch(Some(&lit), Held::default(), None, 0, Vec::new());
    assert!(!empty.contains_key(&data::GLINT.into()));
    assert!(empty.contains_key(&format!("!{}", data::GLINT).as_str().into()));
    // an old charged stack without the glint is written again
    let mut old = lit.clone();
    old.remove(&data::GLINT.into());
    assert!(!data::same(Some(&old), &lit));
    assert!(data::same(Some(&lit), &lit));
}

#[test]
fn a_jump_of_at_most_48_blocks_is_free_for_idols_and_totems() {
    let settings = Settings::default();
    assert_eq!(settings.free_distance, 48);
    let spot = Start::spot("minecraft:overworld", [0, 64, 0]);
    let from_idol = Idol {
        pos: [0, 64, 0],
        ..idol(1, Idols::Player)
    };
    for (blocks, energy) in [(47, 0), (48, 0), (49, 99)] {
        let to = far("minecraft:overworld", [0, 64, blocks]);
        assert_eq!(cost(&settings, &from_idol, &to), energy, "{blocks} blocks from an idol");
        assert_eq!(cost_from(&settings, &spot, &to), energy, "{blocks} blocks by totem");
        assert_eq!(
            Kind::Wither.price(cost_from(&settings, &spot, &to), &settings),
            energy * 3,
            "{blocks} blocks by wither totem"
        );
    }
    // the way is straight: up and down count too
    let above = far("minecraft:overworld", [0, 64 + 40, 30]);
    assert_eq!(cost_from(&settings, &spot, &above), 100);
    // another dimension is never near
    let nether = far("minecraft:the_nether", [0, 64, 1]);
    assert_eq!(cost_from(&settings, &spot, &nether), 3000);
    let off = Settings {
        free_distance: 0,
        ..settings
    };
    assert_eq!(cost(&off, &from_idol, &far("minecraft:overworld", [0, 64, 1])), 51);
}

#[test]
fn an_empty_totem_holds_when_its_way_is_free() {
    use crate::game::pocket::item::can_hold;
    let empty = Held {
        bound: Some(3),
        home: Some(3),
        ..Held::default()
    };
    let near = Held { near: true, ..empty };
    for kind in Kind::ALL {
        assert!(!can_hold(kind, empty), "{kind:?}: empty and far opens the menu");
        assert!(can_hold(kind, near), "{kind:?}: empty and near holds");
        assert!(can_hold(kind, Held { charge: 1, ..empty }), "{kind:?}: charged holds");
        assert!(
            !can_hold(
                kind,
                Held {
                    near: true,
                    ..Held::default()
                }
            ),
            "{kind:?}: no idol, no hold"
        );
    }
    // the flag goes with the stack, and goes away
    let patch = data::patch(None, near, None, 0, Vec::new());
    assert!(data::read(Some(&patch)).near);
    let off = data::patch(Some(&patch), empty, None, 0, Vec::new());
    assert!(!data::read(Some(&off)).near);
    assert!(!data::same(Some(&patch), &off));
}
