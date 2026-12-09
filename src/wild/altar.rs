//! The altars of the wild idols: old, and partly fallen down. A few shapes, built in the materials of the biome
//! (`world.json`). The same place has the same altar, so each chunk builds its own part.

use serde::Deserialize;
use std::collections::BTreeMap;

/// What a cell of a shape is made of. Each has its materials in the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Floor,
    Pillar,
    Slab,
    Altar,
    Growth,
    /// A lantern on the floor, one that hangs, and a torch: only where the group has lights.
    Lantern,
    Hanging,
    Torch,
    Idol,
    Top,
}

/// The side of a shape. The idol is in the middle, and its front looks to the last row.
pub const SIZE: i32 = 7;
const MIDDLE: i32 = SIZE / 2;

/// The layers of a shape from the bottom; the first one lies in the ground. f floor, o floor that may be gone, p pillar,
/// q pillar that may be gone, s slab, t slab that may be gone, a the altar, g growth that may be there, l a lantern,
/// h one that hangs, w a torch, I the idol.
type Shape = &'static [[&'static str; 7]];

const DAIS: [&str; 7] = [
    "..ofo..", ".offfo.", "offfffo", "offfffo", "offfffo", ".offfo.", "..ofo..",
];
const NONE: [&str; 7] = ["......."; 7];

const SHAPES: [Shape; 3] = [
    // a broken arch behind the idol
    &[
        DAIS,
        [
            ".......", ".p...p.", ".g...g.", "...a...", ".g..lg.", "..g....", ".......",
        ],
        [
            ".......", ".p...p.", ".......", "...I...", ".......", ".......", ".......",
        ],
        [
            ".......", ".p...p.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            ".......", ".ph..p.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            ".......", ".ppq.s.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            ".......", ".st....", ".......", ".......", ".......", ".......", ".......",
        ],
    ],
    // four pillars, each broken at another height
    &[
        DAIS,
        [
            ".......", ".p.s.p.", ".g..wg.", "...a...", "..w..g.", ".p...p.", ".......",
        ],
        [
            ".......", ".p...p.", ".......", "...I...", ".......", ".s...p.", ".......",
        ],
        [
            ".......", ".p...p.", ".......", ".......", ".......", ".....t.", ".......",
        ],
        [
            ".......", ".p...q.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            ".......", ".p...t.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            ".......", ".s.....", ".......", ".......", ".......", ".......", ".......",
        ],
    ],
    // a wall bent round the idol's back
    &[
        DAIS,
        [
            "..ppp..", ".pg.gp.", "....w..", "g..a..g", ".sl..q.", ".......", ".......",
        ],
        [
            "..ppp..", ".p...p.", ".......", "...I...", ".....t.", ".......", ".......",
        ],
        [
            "..ppp..", ".p...s.", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            "..ppq..", ".s.....", ".......", ".......", ".......", ".......", ".......",
        ],
        [
            "..sp...", ".......", ".......", ".......", ".......", ".......", ".......",
        ],
        NONE,
    ],
];

pub fn shapes() -> i32 {
    SHAPES.len() as i32
}

/// A number from the seed and a place, the same on every run.
pub fn hash(seed: i64, pos: [i32; 3]) -> u32 {
    let mut h = seed as u64 ^ 0x9E37_79B9_7F4A_7C15;
    for v in pos {
        h = (h ^ u64::from(v as u32)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 31;
    }
    (h >> 16) as u32
}

/// A way on the ground after `turns` quarter turns to the right.
pub fn turned([x, z]: [i32; 2], turns: i32) -> [i32; 2] {
    match turns.rem_euclid(4) {
        0 => [x, z],
        1 => [-z, x],
        2 => [-x, -z],
        _ => [z, -x],
    }
}

/// Where the idol looks after `turns`.
pub fn front(turns: i32) -> &'static str {
    ["south", "west", "north", "east"][turns.rem_euclid(4) as usize]
}

/// The blocks of an altar: places from the cell over the ground in its middle, sorted from the bottom.
pub fn blocks(seed: i64, shape: i32, turns: i32) -> BTreeMap<[i32; 3], Part> {
    let mut out = BTreeMap::new();
    for (y, layer) in SHAPES[shape.rem_euclid(shapes()) as usize].iter().enumerate() {
        for (z, row) in layer.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let [x, z] = turned([x as i32 - MIDDLE, z as i32 - MIDDLE], turns);
                let pos = [y as i32 - 1, x, z];
                let there = |of_ten: u32| hash(seed, pos) % 10 < of_ten;
                let part = match c {
                    'f' => Part::Floor,
                    'o' if there(6) => Part::Floor,
                    'p' => Part::Pillar,
                    'q' if there(5) => Part::Pillar,
                    's' => Part::Slab,
                    't' if there(6) => Part::Slab,
                    'a' => Part::Altar,
                    'g' if there(6) => Part::Growth,
                    'l' => Part::Lantern,
                    'h' => Part::Hanging,
                    'w' => Part::Torch,
                    'I' => Part::Idol,
                    _ => continue,
                };
                out.insert(pos, part);
                if part == Part::Idol {
                    out.insert([pos[0] + 1, x, z], Part::Top);
                }
            }
        }
    }
    out.into_iter().map(|([y, x, z], part)| ([x, y, z], part)).collect()
}
