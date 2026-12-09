//! The light strip flows: its texture is a column of frames with a `.mcmeta`. An empty strip (`core_c0`) stands still.

use super::{ROOT, idols, json};
use std::path::Path;

/// The width and the height of a PNG, from its header.
fn size(path: &Path) -> (u32, u32) {
    let bytes = std::fs::read(path).expect("a picture");
    let number = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    (number(16), number(20))
}

#[test]
fn every_strip_with_charge_flows() {
    for idol in idols() {
        // a look can have the strip of another one
        let model = json(&format!("assets/craftorio_idols/models/block/{idol}.json"));
        let core = model["textures"]["core"].as_str().unwrap();
        let rel = core.replace("craftorio_idols:", "assets/craftorio_idols/textures/");
        for step in ["", "_c0", "_c1", "_c2", "_c3"] {
            let name = format!("{rel}{step}.png");
            let path = Path::new(ROOT).join(&name);
            let (width, height) = size(&path);
            let animated = Path::new(ROOT).join(format!("{name}.mcmeta")).exists();
            assert_eq!(animated, step != "_c0", "{name}");
            if animated {
                assert_eq!(height, width * 12, "{name}: 12 frames");
                let animation = json(&format!("{name}.mcmeta"))["animation"].clone();
                assert_eq!(animation["interpolate"], true, "{name}");
                // a breath is the whole loop: 4 to 5 seconds
                let ticks = animation["frametime"].as_u64().unwrap() * 12;
                assert!((80..=100).contains(&ticks), "{name}: {ticks} ticks");
            }
        }
    }
}
