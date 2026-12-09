//! Where a wild idol stands: on firm ground that is nearly even, with room above it.

use mod_api::{NoiseBlock, NoiseColumn};
use serde::Deserialize;

/// The kind of ground of a dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// Dry land under the sky.
    Surface,
    /// The floor of a cave of the Nether: not the roof, not the lava sea.
    Cave,
    /// The top of an island of the End.
    Island,
}

/// The half of the altar's side, and how much the ground may differ there.
const HALF: i32 = 3;
const UNEVEN: i32 = 2;
/// The free room that an altar needs in a cave, and where the caves are.
const ROOM: i32 = 8;
const CAVES: std::ops::Range<i32> = 34..100;
/// In a cave, the yard round the altar is this far from the middle, and this many of its eight points may be
/// a wall or a step: the altar stands in a big cave, not in a pocket.
pub const YARD: i32 = 6;
const YARD_WALLS: usize = 2;
/// A cave altar keeps this far from a biome that is not its group's, at these heights over its floor.
pub const AWAY: i32 = 24;
const AWAY_HIGH: [i32; 3] = [0, 4, 8];

/// The points round a cave altar, at its floor `y` and over it, whose biome must be its group's: the middle and
/// rings at 8, 16 and `AWAY` blocks.
pub fn around(at: [i32; 2], y: i32) -> impl Iterator<Item = [i32; 3]> {
    let ways = std::iter::once([0, 0]).chain((1..=AWAY / 8).flat_map(|n| ring(n * 8)));
    ways.flat_map(move |[x, z]| AWAY_HIGH.map(|up| [at[0] + x, y + up, at[1] + z]))
}

/// An island that carries an altar is this thick.
const THICK: i32 = 4;

fn solid(column: &NoiseColumn, y: i32, deep: i32) -> bool {
    (1..=deep).all(|d| column.get(y - d).is_solid())
}

/// The heights in a column where one can stand: the first free cells.
pub fn floors(ground: Ground, column: &NoiseColumn) -> Vec<i32> {
    if ground == Ground::Cave {
        let free = |y: i32| (0..ROOM).all(|up| column.get(y + up) == NoiseBlock::Air);
        return CAVES.filter(|y| solid(column, *y, 2) && free(*y)).collect();
    }
    let top = column.blocks.iter().rposition(|block| *block != NoiseBlock::Air);
    let deep = if ground == Ground::Island { THICK } else { 1 };
    let top = top.map(|at| column.min + at as i32 + 1);
    top.filter(|y| solid(column, *y, deep)).into_iter().collect()
}

/// The eight points round the middle at a distance.
fn ring(far: i32) -> impl Iterator<Item = [i32; 2]> {
    (-1..=1)
        .flat_map(move |x| (-1..=1).map(move |z| [x * far, z * far]))
        .filter(|way| *way != [0, 0])
}

/// How many of the columns have a floor near `y`.
fn near(columns: &[Vec<i32>], y: i32) -> usize {
    columns
        .iter()
        .filter(|there| there.iter().any(|other| (other - y).abs() <= UNEVEN))
        .count()
}

/// The first free cell for an altar in the middle of `at`; `pick` chooses between floors that are equally good.
///
/// On the surface the floor is not under the sea level `sea`: dry land there is the floor of a pit or of a cave that
/// opens to the sky (seed 148148 had a desert altar 40 blocks under the sand). Each point round the altar has a floor
/// near its own. In a cave, so do most points of the yard further out, and
/// of several floors the one with the most room round it wins: the floor of a big cave, not a pocket over it.
pub fn spot(
    ground: Ground,
    at: [i32; 2],
    sea: i32,
    column: &mut dyn FnMut(i32, i32) -> NoiseColumn,
    pick: &mut dyn FnMut(usize) -> usize,
) -> Option<i32> {
    let mut found = floors(ground, &column(at[0], at[1]));
    if ground == Ground::Surface {
        found.retain(|y| *y >= sea);
    }
    if found.is_empty() {
        return None;
    }
    let mut around = |far: i32| -> Vec<Vec<i32>> {
        ring(far)
            .map(|[x, z]| floors(ground, &column(at[0] + x, at[1] + z)))
            .collect()
    };
    let close = around(HALF);
    let yard = if ground == Ground::Cave {
        around(YARD)
    } else {
        Vec::new()
    };
    let need = yard.len().saturating_sub(YARD_WALLS);
    let good: Vec<(usize, i32)> = found
        .iter()
        .filter(|y| near(&close, **y) == close.len())
        .map(|y| (near(&yard, *y), *y))
        .filter(|(room, _)| *room >= need)
        .collect();
    let best = good.iter().map(|(room, _)| *room).max()?;
    let best: Vec<i32> = good
        .into_iter()
        .filter(|(room, _)| *room == best)
        .map(|(_, y)| y)
        .collect();
    Some(best[pick(best.len()).min(best.len() - 1)])
}
