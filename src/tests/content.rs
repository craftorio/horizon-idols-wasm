//! The blocks, their looks, loot, recipe, tab and tag. Horizon's own loader reads the files only in the game, so the
//! game check loads them.

use super::{BLOCKS, STEPS, json};
use crate::game::creative::rest;
use crate::look;
use crate::registry::{Kind, TOP};
use crate::style::Style;
use crate::world::crafted;
use std::collections::BTreeSet;

fn values(block: &serde_json::Value, property: &str) -> Vec<String> {
    let values = block["state_properties"][property]["values"].as_array();
    let text = |v: &serde_json::Value| v.as_str().unwrap().to_owned();
    values
        .map(|values| values.iter().map(text).collect())
        .unwrap_or_default()
}

fn block(id: &str) -> serde_json::Value {
    json(&format!("data/craftorio_idols/horizon/block/{id}.json"))
}

#[test]
fn a_look_costs_twenty_states() {
    assert_eq!(
        Kind::ALL.map(Kind::block),
        BLOCKS.map(|b| format!("craftorio_idols:{b}"))
    );
    for id in BLOCKS {
        let block = block(id);
        // only the player idol has looks
        let looks: Vec<&str> = if id == "idol" {
            Style::all().map(Style::name).collect()
        } else {
            vec![]
        };
        assert_eq!(values(&block, "style"), looks);
        assert_eq!(values(&block, "charge"), STEPS.map(|(step, _)| step));
        assert_eq!(block["default_state"]["charge"], "c0");
        // the template has the four states of `facing`, and no support on its sides and on top (no torch holds there)
        assert_eq!(block["template"], "minecraft:stonecutter");
        let states = json(&format!("assets/craftorio_idols/blockstates/{id}.json"));
        assert_eq!(
            states["variants"].as_object().unwrap().len(),
            4 * 5 * looks.len().max(1)
        );
        let levels = STEPS.map(|(step, _)| block["state_light"]["values"][step].as_u64().unwrap());
        // the golden idols shine brighter
        let light = if id == "idol" {
            [0, 3, 5, 7, 10]
        } else {
            [0, 4, 7, 9, 12]
        };
        assert_eq!(levels, light, "{id}");
    }
    let top = block(TOP.trim_start_matches("craftorio_idols:"));
    assert_eq!(top["template"], "minecraft:stonecutter");
    assert!(top.get("state_properties").is_none() && top["item"] == false);
}

#[test]
fn the_outlines_are_in_their_cells() {
    for id in ["idol", "global_idol", "departure_idol", "idol_top"] {
        let block = block(id);
        let boxes = block["shapes"]["default"].as_array().expect("boxes");
        assert!(!boxes.is_empty() && boxes.len() <= 16, "{id}");
        for b in boxes {
            let mut b = b.as_array().unwrap().iter().map(|v| v.as_f64().unwrap());
            assert!(b.all(|v| (0.0..=1.0).contains(&v)), "{id}: a box is in the cell");
        }
    }
}

#[test]
fn every_state_has_its_model() {
    let states = json("assets/craftorio_idols/blockstates/idol.json");
    let mut models = BTreeSet::new();
    for style in Style::all().map(Style::name) {
        for (step, ending) in STEPS {
            for (facing, turn) in [
                ("north", None),
                ("east", Some(90)),
                ("south", Some(180)),
                ("west", Some(270)),
            ] {
                let variant = &states["variants"][format!("charge={step},facing={facing},style={style}")];
                let model = format!("craftorio_idols:block/{style}_idol{ending}");
                assert_eq!(variant["model"], model);
                assert_eq!(variant["y"].as_i64(), turn, "the face looks where `facing` says");
                models.insert(model);
            }
        }
    }
    assert_eq!(models.len(), 5 * Style::all().count());
}

#[test]
fn a_broken_idol_keeps_its_look() {
    let item = json("assets/craftorio_idols/items/idol.json");
    let model = format!("craftorio_idols:item/{}_idol", crafted().name());
    assert_eq!(item["model"]["fallback"]["model"], model);
    let loot = json("data/craftorio_idols/loot_table/blocks/idol.json");
    let mut keeps = loot["pools"][0]["entries"][0]["modifier"].as_array().unwrap().iter();
    for (n, style) in Style::all().filter(|style| *style != crafted()).enumerate() {
        assert_eq!(item["model"]["cases"][n]["when"], style.name());
        let copy = keeps.next().expect("the look");
        assert_eq!(copy["properties"], serde_json::json!(look::PROPERTIES));
        assert_eq!(copy["condition"]["state"]["style"], style.name());
        assert_eq!(
            keeps.next().expect("a name")["name"]["translate"],
            look::name_key(style)
        );
        assert_eq!(look::style(Some(&look::components(style))), style);
        assert!(look::shown_wrong(Some(&look::components(style))));
    }
    assert!(keeps.next().is_none());
    // Jade names an idol by its look, on both halves
    let texts = json("assets/craftorio_idols/lang/ru_ru.json");
    for style in Style::all() {
        let jade = format!("block.craftorio_idols.idol.style.{}", style.name());
        assert_eq!(texts[jade], texts[look::name_key(style)]);
    }
    let tag = json("data/c/tags/block/upper_halves.json");
    assert_eq!(tag["values"], serde_json::json!([TOP]));
    // the crafted idol is the plain item, so it stacks with a broken one
    assert_eq!(look::components(crafted()), mod_api::Compound::new());
    assert!(!look::shown_wrong(None));
    assert_eq!(look::style(None), crafted());
    let texts = json("assets/craftorio_idols/lang/en_us.json");
    assert_eq!(texts["block.craftorio_idols.idol"], texts[look::name_key(crafted())]);
}

#[test]
fn every_particle_of_the_mod_has_its_sprites() {
    let own = |style: Style| style.particle()?.strip_prefix("craftorio_idols:");
    let names: BTreeSet<&str> = Style::all().filter_map(own).collect();
    assert!(names.len() > 5);
    for name in names {
        let particle = json(&format!("assets/craftorio_idols/particles/{name}.json"));
        for sprite in particle["textures"].as_array().unwrap() {
            let sprite = sprite.as_str().unwrap().trim_start_matches("craftorio_idols:");
            let path = format!("{}/assets/craftorio_idols/textures/particle/{sprite}.png", super::ROOT);
            assert!(std::path::Path::new(&path).exists(), "{path}");
        }
    }
}

/// The vanilla particles of the looks: Horizon has each one
/// (`horizon/crates/horizon-client-core/src/particle_type.rs`: 74, 140, 150).
const VANILLA_PARTICLES: [&str; 3] = [
    "minecraft:orange_poplar_leaves",
    "minecraft:reverse_portal",
    "minecraft:firefly",
];

#[test]
fn every_particle_is_the_mods_own_or_one_that_horizon_has() {
    for style in Style::all() {
        let Some(particle) = style.particle() else {
            continue;
        };
        let own = particle.starts_with("craftorio_idols:");
        assert!(own || VANILLA_PARTICLES.contains(&particle), "{particle}");
    }
    let of = |name| Style::parse(name).and_then(Style::particle);
    assert_eq!(of("fox"), Some("minecraft:orange_poplar_leaves"));
    assert_eq!(of("frog"), Some("minecraft:firefly"));
    assert_eq!(of("wolf"), None);
}

#[test]
fn an_admin_idol_has_a_look_of_its_own() {
    for kind in [Kind::Global, Kind::Departure] {
        let look = kind.icon(Style::default());
        assert!(Style::parse(look).is_none(), "no other idol has the look {look}");
        let block = kind.block().trim_start_matches("craftorio_idols:");
        let item = json(&format!("assets/craftorio_idols/items/{block}.json"));
        assert_eq!(item["model"]["model"], format!("craftorio_idols:item/{look}_idol"));
        let icon = format!(
            "{}/assets/craftorio_idols/textures/gui/sprites/style/{look}.png",
            super::ROOT
        );
        assert!(std::path::Path::new(&icon).exists(), "{icon}");
    }
}

#[test]
fn only_the_player_idol_has_a_recipe() {
    let recipe = json("data/craftorio_idols/recipe/idol.json");
    assert_eq!(recipe["result"]["id"], "craftorio_idols:idol");
    let table = json("assets/craftorio_idols/world.json");
    assert_eq!(recipe["result"]["count"], table["crafted_count"]);
    assert_eq!(recipe["pattern"], serde_json::json!(["HOH", "HEH", "PEP"]));
    let key = |letter: &str| {
        recipe["key"][letter]
            .as_str()
            .unwrap()
            .trim_start_matches("minecraft:")
            .to_owned()
    };
    assert_eq!(
        ["O", "E", "H", "P"].map(key),
        ["ender_pearl", "emerald", "wheat", "#minecraft:planks"]
    );
    // and the two totems (`idols-totems`)
    let dir = std::path::Path::new(super::ROOT).join("data/craftorio_idols/recipe");
    assert_eq!(std::fs::read_dir(dir).unwrap().count(), 3);
}

#[test]
fn an_idol_drops_itself_once() {
    for id in BLOCKS {
        let loot = json(&format!("data/craftorio_idols/loot_table/blocks/{id}.json"));
        // The format of 26.3: one `condition` with a `type`.
        let pool = &loot["pools"][0];
        assert_eq!(pool["condition"]["type"], "minecraft:survives_explosion");
        assert_eq!(pool["entries"][0]["name"], format!("craftorio_idols:{id}"));
    }
    let top = json("data/craftorio_idols/loot_table/blocks/idol_top.json");
    assert!(top.get("pools").is_none(), "the upper half drops nothing");
}

#[test]
fn no_explosion_and_no_boss_destroys_an_idol() {
    for id in BLOCKS.iter().chain(&["idol_top"]) {
        let block = json(&format!("data/craftorio_idols/horizon/block/{id}.json"));
        // as bedrock
        assert_eq!(block["properties"]["explosion_resistance"], 3_600_000.0, "{id}");
        for tag in ["wither_immune", "dragon_immune"] {
            let tag = json(&format!("data/minecraft/tags/block/{tag}.json"));
            let id = serde_json::Value::from(format!("craftorio_idols:{id}"));
            assert!(tag["values"].as_array().unwrap().contains(&id), "{id}");
        }
    }
}

#[test]
fn the_tab_and_the_tag_list_every_idol() {
    let tag = json("data/minecraft/tags/block/mineable/pickaxe.json");
    for idol in BLOCKS {
        let id = serde_json::Value::from(format!("craftorio_idols:{idol}"));
        assert!(
            tag["values"].as_array().unwrap().contains(&id),
            "{idol} in the pickaxe tag"
        );
    }
    // the creative tab: the crafted idol and the totems, each other look once, the admin idols last
    let tab = json("data/craftorio_idols/horizon/creative_tab/idols.json");
    let first = [
        "craftorio_idols:idol",
        "craftorio_idols:straw_totem",
        "craftorio_idols:wither_totem",
    ];
    assert_eq!(tab["items"], serde_json::json!(first));
    let rest = rest();
    let looks: BTreeSet<Style> = rest
        .iter()
        .filter(|(kind, _)| *kind == Kind::Player)
        .map(|(_, s)| *s)
        .collect();
    let all: BTreeSet<Style> = Style::all().filter(|style| *style != crafted()).collect();
    assert_eq!(looks, all);
    assert_eq!(rest.len(), all.len() + 2, "nothing twice");
    let last: Vec<Kind> = rest[all.len()..].iter().map(|(kind, _)| *kind).collect();
    assert_eq!(last, [Kind::Global, Kind::Departure]);
}
