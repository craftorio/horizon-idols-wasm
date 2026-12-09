//! The plants on an idol take the colours of the biome (tools/plants.py): a copy of each element with plants, with only
//! the faces that have plants, the overlay texture and a tint index; the block registers what each index takes.

use super::{BLOCKS, STEPS, idols, json};
use crate::tint;
use mod_api::{TintLayer, VanillaTint};
use serde_json::Value;

const MODELS: &str = "assets/craftorio_idols/models";

/// The looks with plants on them, as the generator writes them.
const GROWN: [&str; 6] = ["creeper", "skeleton", "mossy_sheep", "mossy_cow", "pig", "iron_golem"];

fn elements(rel: &str) -> Vec<Value> {
    json(rel)["elements"].as_array().expect("elements").clone()
}

fn copies(rel: &str) -> Vec<Value> {
    let all = elements(rel);
    all.into_iter()
        .filter(|e| e["name"].as_str().unwrap().ends_with("_plants"))
        .collect()
}

/// Every model of a look: each step of the block, and the item.
fn models(idol: &str) -> Vec<String> {
    let mut out: Vec<String> = STEPS
        .iter()
        .map(|(_, ending)| format!("{MODELS}/block/{idol}{ending}.json"))
        .collect();
    out.push(format!("{MODELS}/item/{idol}.json"));
    out
}

#[test]
fn the_block_takes_the_grass_and_the_foliage_colour() {
    assert_eq!(tint::BLOCK, format!("craftorio_idols:{}", BLOCKS[0]));
    // no colour on the bits of a broken idol: they are stone
    assert_eq!(tint::TINTS, [VanillaTint::GrassBlock, VanillaTint::Foliage]);
    let layers = tint::layers();
    assert_eq!(layers.len(), 2);
    for (layer, want) in layers.iter().zip(tint::TINTS) {
        assert!(matches!(layer, TintLayer::Vanilla(got) if *got == want));
    }
}

#[test]
fn a_tinted_face_is_on_a_copy_with_the_rect_of_its_element() {
    for idol in idols() {
        for rel in models(idol) {
            let all = elements(&rel);
            for e in &all {
                let name = e["name"].as_str().unwrap();
                for (face, f) in e["faces"].as_object().unwrap() {
                    let Some(index) = f.get("tintindex") else {
                        continue;
                    };
                    assert!(name.ends_with("_plants"), "{rel}: {name} {face}");
                    assert!(index == 0 || index == 1, "{rel}: {name} {face}: {index}");
                    let own = name.trim_end_matches("_plants");
                    let of = all.iter().find(|o| o["name"] == own).expect(own);
                    assert_eq!((&e["from"], &e["to"]), (&of["from"], &of["to"]), "{rel}: {name}");
                    assert_eq!(f["uv"], of["faces"][face]["uv"], "{rel}: {name} {face}");
                    assert_eq!(
                        f.get("cullface"),
                        of["faces"][face].get("cullface"),
                        "{rel}: {name} {face}"
                    );
                    assert_eq!(e.get("light_emission"), of.get("light_emission"), "{rel}: {name}");
                    let texture = f["texture"].as_str().unwrap();
                    assert_eq!(
                        texture,
                        of["faces"][face]["texture"].as_str().unwrap().replace('#', "#plants_")
                    );
                }
            }
        }
    }
}

#[test]
fn only_the_looks_with_plants_have_copies() {
    for idol in idols() {
        let look = idol.trim_end_matches("_idol");
        for rel in models(idol) {
            let found = copies(&rel);
            assert_eq!(!found.is_empty(), GROWN.contains(&look), "{rel}");
            let index = u64::from(look == "iron_golem");
            for e in found {
                for f in e["faces"].as_object().unwrap().values() {
                    assert_eq!(f["tintindex"], index, "{rel}");
                }
            }
        }
    }
}

#[test]
fn the_item_of_a_look_with_plants_has_the_colours_of_the_plains() {
    let items = json(&format!("assets/craftorio_idols/items/{}.json", BLOCKS[0]));
    for case in items["model"]["cases"].as_array().unwrap() {
        let look = case["when"].as_str().unwrap();
        let tints = case["model"].get("tints");
        if !GROWN.contains(&look) {
            assert!(tints.is_none(), "{look}");
            continue;
        }
        let tints = tints.expect(look).as_array().unwrap();
        assert_eq!(tints.len(), 2, "{look}");
        assert_eq!(tints[0]["type"], "minecraft:grass");
        assert_eq!(
            (&tints[0]["temperature"], &tints[0]["downfall"]),
            (&0.8.into(), &0.4.into())
        );
        assert_eq!(
            tints[1],
            serde_json::json!({"type": "minecraft:constant", "value": 0x77AB2F})
        );
    }
}
