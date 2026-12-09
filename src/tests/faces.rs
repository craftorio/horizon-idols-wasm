//! No hole in a model: a face is left out only where another element covers it fully, or where the element goes
//! on over the model's height; a cullface is only on the block's edge (the owner saw the top of the shaft missing round
//! the neck, 2026-12-04).

use super::{idols, json};
use serde_json::Value;

const FACES: [(&str, usize, bool); 6] = [
    ("west", 0, false),
    ("east", 0, true),
    ("down", 1, false),
    ("up", 1, true),
    ("north", 2, false),
    ("south", 2, true),
];

fn corner(e: &Value, key: &str) -> [f64; 3] {
    let v: Vec<f64> = e[key].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
    [v[0], v[1], v[2]]
}

/// Whether other lies on the plane of e's face and covers all of it.
fn covers(other: &Value, e: &Value, axis: usize, high: bool) -> bool {
    let (ef, et, of, ot) = (
        corner(e, "from"),
        corner(e, "to"),
        corner(other, "from"),
        corner(other, "to"),
    );
    let plane = if high { et[axis] } else { ef[axis] };
    let touch = if high { of[axis] } else { ot[axis] };
    (touch - plane).abs() < 1e-6
        && (0..3)
            .filter(|&a| a != axis)
            .all(|a| of[a] <= ef[a] + 1e-6 && ot[a] >= et[a] - 1e-6)
}

fn elements(rel: &str) -> Vec<Value> {
    json(rel)["elements"].as_array().expect("elements").clone()
}

/// The faces missing from a model that nothing explains; `cut` allows the faces on the cell boundary. The copies with
/// plants (`<element>_plants`) have only the faces with plants on them, so they are left out.
fn holes(rel: &str, cut: Option<(&str, f64)>) -> Vec<String> {
    let all: Vec<Value> = elements(rel)
        .into_iter()
        .filter(|e| !e["name"].as_str().unwrap().ends_with("_plants"))
        .collect();
    let mut out = Vec::new();
    for e in &all {
        for (face, axis, high) in FACES {
            if e["faces"].get(face).is_some() {
                continue;
            }
            let covered = all.iter().any(|o| !std::ptr::eq(o, e) && covers(o, e, axis, high));
            let at = if high {
                corner(e, "to")[axis]
            } else {
                corner(e, "from")[axis]
            };
            let boundary = cut.is_some_and(|(f, y)| f == face && (at - y).abs() < 1e-6);
            if !covered && !boundary {
                out.push(format!("{rel}: {} {face}", e["name"]));
            }
        }
    }
    out
}

#[test]
fn every_face_that_shows_is_drawn() {
    for idol in idols() {
        let base = "assets/craftorio_idols/models";
        let mut found = holes(&format!("{base}/item/{idol}.json"), None);
        found.extend(holes(&format!("{base}/block/{idol}.json"), Some(("up", 32.0))));
        assert!(found.is_empty(), "faces missing: {found:?}");
    }
}

#[test]
fn a_cullface_is_only_on_the_block_edge() {
    for idol in idols() {
        {
            let rel = format!("assets/craftorio_idols/models/block/{idol}.json");
            for e in elements(&rel) {
                for (face, axis, high) in FACES {
                    let Some(cull) = e["faces"].get(face).and_then(|f| f.get("cullface")) else {
                        continue;
                    };
                    let at = if high {
                        corner(&e, "to")[axis]
                    } else {
                        corner(&e, "from")[axis]
                    };
                    let edge = if high { 16.0 } else { 0.0 };
                    assert_eq!(cull, face, "{rel}: {} {face}", e["name"]);
                    assert!(
                        (at - edge).abs() < 1e-6,
                        "{rel}: {} {face} is not on the edge",
                        e["name"]
                    );
                }
            }
        }
    }
}
