//! The rare village looks and the new wild looks of the table.

use super::json;
use crate::world::group;

#[test]
fn the_rare_village_looks_and_the_new_wild_looks_are_in_the_table() {
    let table = json("assets/craftorio_idols/world.json");
    let villages = table["villages"]["altars"].as_array().unwrap();
    for (kind, look) in [
        ("plains", "oak"),
        ("desert", "sandstone"),
        ("savanna", "terracotta"),
        ("taiga", "stone"),
    ] {
        let altar = villages.iter().find(|altar| altar["id"] == kind).unwrap();
        let mut total = 0;
        let mut pair = 0;
        for group in altar["idols"].as_array().unwrap() {
            for (name, weight) in group["looks"].as_object().unwrap() {
                let weight = weight.as_u64().unwrap();
                total += weight;
                if name == &format!("villager_{look}") || name == &format!("weaponsmith_{look}") {
                    pair += weight;
                }
            }
        }
        // the pair is about one altar in ten, as the iron golem is
        assert!(
            pair > 0 && (8..=12).contains(&(pair * 100 / total)),
            "{kind}: {pair} of {total}"
        );
    }
    let swamp = group("swamp").unwrap();
    let weight = |look: &str| swamp.looks.iter().find(|(l, _)| l.name() == look).map(|(_, w)| *w);
    assert_eq!((weight("frog"), weight("witch")), (Some(3), Some(1)));
    let nether = group("nether").unwrap();
    let weight = |look: &str| nether.looks.iter().find(|(l, _)| l.name() == look).map(|(_, w)| *w);
    assert_eq!((weight("piglin_blackstone"), weight("nether")), (Some(1), Some(1)));
}
