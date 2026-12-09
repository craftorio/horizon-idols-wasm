//! The models: one model for the two blocks, the glow on the light strip and the eyes, every state drawn.

use super::{STEPS, head, idols, json};
use crate::tall;
use mod_api::{Compound, Tag};

fn elements(rel: &str) -> Vec<serde_json::Value> {
    json(rel)["elements"].as_array().expect("elements").clone()
}

fn corner(e: &serde_json::Value, key: &str) -> Vec<f64> {
    e[key].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

/// How tall an idol is, with its ears or horns: the highest box or quad of its model.
fn height(idol: &str) -> f64 {
    let item = elements(&format!("assets/craftorio_idols/models/item/{idol}.json"));
    let top = item.iter().map(|e| corner(e, "to")[1]).fold(0.0, f64::max);
    top - item.iter().map(|e| corner(e, "from")[1]).fold(0.0, f64::min)
}

/// The parts that only some heads have.
fn own(idol: &str) -> &'static [&'static str] {
    match head(idol) {
        "desert_jackal" => &["face", "muzzle", "ear_0", "ear_1"],
        "nether_piglin" => &["face", "muzzle", "tusk_0", "tusk_1", "ear0_0", "ear2_1"],
        "end_idol" => &["face", "muzzle", "horn_0", "horn_1"],
        "village_villager" => &["face", "muzzle", "brow"],
        "village_weaponsmith" => &["face", "muzzle"],
        "witch" => &["face", "muzzle", "wart", "brow", "hat_0", "hat_2"],
        "creeper" | "stone_creeper" | "skeleton" => &["face", "eye_inside"],
        "straw" => &[],
        "cow" => &["face", "muzzle", "horn_0", "horn_1"],
        "pig" => &["face", "muzzle"],
        "iron_golem" => &["face", "muzzle"],
        "goat" => &["face", "muzzle", "beard", "horn_0", "ear_0"],
        "polar_bear" => &["face", "muzzle", "ear_0", "ear_1"],
        "sheep" => &["face", "muzzle"],
        "fox" | "wolf" => &["face", "muzzle", "ear_0", "ear_1"],
        "frog" => &["face", "jaw", "bulge_0", "bulge_1"],
        other => panic!("what has the head {other}?"),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_lower_block_draws_the_whole_idol() {
    for idol in idols() {
        let height = height(idol);
        let rel = format!("assets/craftorio_idols/models/block/{idol}.json");
        let model = json(&rel);
        // the game refuses a box outside -16 to 32: the rest is quads for the mod's model loader
        let boxes = elements(&rel).iter().map(|e| corner(e, "to")[1]).fold(0.0, f64::max);
        assert!(near(boxes, (height).min(32.0)), "{rel}: {boxes}");
        let config = Tag::Compound(quads_config(&model));
        let quads = tall::quads(&config);
        assert_eq!(quads.len(), model["quads"].as_array().map_or(0, Vec::len));
        assert_eq!(quads.is_empty(), model.get("loader").is_none());
        for quad in quads {
            assert!(quad.positions.iter().all(|[_, y, _]| (2.0..=2.25).contains(y)), "{rel}");
            assert!(model["textures"].get(&quad.texture).is_some());
            assert!(quad.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v)));
        }
    }
}

#[test]
fn the_loader_reads_the_quads_over_two_blocks() {
    // no idol needs it at the present size, but a bigger SCALE does
    let quad = serde_json::json!({"texture": "head", "positions": [[0, 2, 0], [1, 2, 0], [1, 2.25, 0], [0, 2.25, 0]],
                                  "uvs": [[0, 1], [1, 1], [1, 0], [0, 0]]});
    let quads = tall::quads(&Tag::Compound(quads_config(&serde_json::json!({ "quads": [quad] }))));
    assert_eq!(quads.len(), 1);
    assert_eq!(quads[0].positions[2], [1.0, 2.25, 0.0]);
    assert_eq!((quads[0].texture.as_str(), quads[0].uvs[1]), ("head", [1.0, 1.0]));
}

/// The quads of a model as the game gives them to the loader.
fn quads_config(model: &serde_json::Value) -> Compound {
    fn tag(value: &serde_json::Value) -> Tag {
        match value {
            serde_json::Value::Array(list) => Tag::List(list.iter().map(tag).collect()),
            serde_json::Value::Object(map) => {
                let mut out = Compound::new();
                for (key, value) in map {
                    out.insert(key.as_str().into(), tag(value));
                }
                Tag::Compound(out)
            }
            serde_json::Value::String(text) => Tag::String(text.as_str().into()),
            other => Tag::Double(other.as_f64().unwrap_or_default().to_bits()),
        }
    }
    let mut out = Compound::new();
    if let Some(quads) = model.get("quads") {
        out.insert("quads".into(), tag(quads));
    }
    out
}

#[test]
fn the_item_is_the_whole_idol() {
    for idol in idols() {
        let height = height(idol);
        let all = elements(&format!("assets/craftorio_idols/models/item/{idol}.json"));
        let top = all.iter().map(|e| corner(e, "to")[1]).fold(0.0, f64::max);
        let bottom = all.iter().map(|e| corner(e, "from")[1]).fold(0.0, f64::min);
        assert!(near(top - bottom, height), "{idol}: {top} - {bottom}");
        // the game refuses a model with a box outside -16 to 32
        assert!(top <= 32.0 && bottom >= -16.0, "{idol}: {bottom} to {top}");
    }
}

#[test]
fn every_style_has_its_head_on_the_same_body() {
    let body = |idol: &str| -> Vec<_> {
        elements(&format!("assets/craftorio_idols/models/block/{idol}.json"))
            .iter()
            .filter(|e| corner(e, "to")[1] <= 18.0)
            .filter(|e| !e["name"].as_str().unwrap().ends_with("_plants")) // tests/plants.rs
            .map(|e| (e["name"].clone(), corner(e, "from"), corner(e, "to")))
            .collect()
    };
    for idol in idols() {
        let all = elements(&format!("assets/craftorio_idols/models/item/{idol}.json"));
        let names: Vec<_> = all.iter().map(|e| e["name"].as_str().unwrap()).collect();
        for part in own(idol) {
            assert!(names.contains(part), "{idol} has a {part}");
        }
        assert_eq!(body(idol), body("straw_idol"), "{idol}: the same body");
    }
}

#[test]
fn the_strip_and_the_eyes_glow() {
    for idol in idols() {
        let all = elements(&format!("assets/craftorio_idols/models/item/{idol}.json"));
        let glowing: Vec<_> = all.iter().filter(|e| e["light_emission"] == 15).collect();
        let names: Vec<_> = glowing.iter().map(|e| e["name"].as_str().unwrap()).collect();
        // the eyes of the jackal and of the villagers do not glow, as on the concept
        let eyes: &[&str] = match head(idol) {
            "desert_jackal"
            | "stone_creeper"
            | "village_villager"
            | "village_weaponsmith"
            | "skeleton"
            | "creeper"
            | "straw"
            | "pig" => &[],
            _ => &["eye_0", "eye_1"],
        };
        assert_eq!(names, ["core"], "{idol}");
        // the eyes glow only with a charge
        let lit = |ending: &str| -> Vec<String> {
            let all = elements(&format!("assets/craftorio_idols/models/block/{idol}{ending}.json"));
            let lit = all.iter().filter(|e| e["light_emission"] == 14);
            lit.map(|e| e["name"].as_str().unwrap().to_owned()).collect()
        };
        let mut eyes = eyes.to_vec();
        if ["creeper", "stone_creeper", "skeleton"].contains(&head(idol)) {
            eyes.push("eye_inside");
        }
        assert_eq!(lit(""), eyes, "{idol}");
        assert!(lit("_c0").is_empty(), "{idol}");
        let core = glowing[0];
        assert_eq!(core["shade_direction_override"], "up");
        for face in ["north", "south", "east", "west"] {
            assert_eq!(core["faces"][face]["texture"], "#core", "{idol} {face}");
        }
    }
}

#[test]
fn an_idol_is_on_the_pixels_of_the_world() {
    for idol in idols() {
        for e in elements(&format!("assets/craftorio_idols/models/item/{idol}.json")) {
            let name = e["name"].as_str().unwrap();
            let (from, to) = (corner(&e, "from"), corner(&e, "to"));
            // the light of an eye stands a little before the face, and a ledge of the heart half a pixel behind it
            let part = (0..3)
                .filter(|i| from[*i].fract() != 0.0 || to[*i].fract() != 0.0)
                .count();
            assert!(
                part <= usize::from(name.starts_with("eye") || name.starts_with("ledge")),
                "{idol}: {name}"
            );
            if name == "face" {
                // vanilla's sizes: a skull, a villager and a piglin; the fox's and the wolf's 8 x 6, and the frog's crown
                let size = (to[0] - from[0], to[1] - from[1]);
                assert!(
                    [(8.0, 8.0), (8.0, 10.0), (10.0, 8.0), (8.0, 6.0), (8.0, 3.0)].contains(&size),
                    "{idol}: {size:?}"
                );
            }
        }
    }
}

#[test]
fn the_core_dims_with_the_charge() {
    for idol in idols() {
        let glow = STEPS.map(|(_, ending)| {
            let all = elements(&format!("assets/craftorio_idols/models/block/{idol}{ending}.json"));
            let core = all.iter().find(|e| e["name"] == "core").expect("a core");
            core["light_emission"].as_u64()
        });
        assert_eq!(glow, [None, Some(12), Some(13), Some(14), Some(15)], "{idol}");
    }
}
