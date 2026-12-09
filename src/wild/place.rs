//! Where a wild idol stands: on firm ground that is nearly even, with room above it.

use mod_api::{NoiseBlock, NoiseColumn};
use serde::Deserialize;

/// The kind of ground of a dimension.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ground {
    /// Dry land under the sky.
    Surface,
    /// The floor of a big cave, between the heights of its set: not the roof, not the lava sea, not water.
    Cave,
    /// The top of an island of the End.
    Island,
}

/// The half of the altar's side, and how much the ground may differ there.
const HALF: i32 = 3;
const UNEVEN: i32 = 2;
/// The free room that an altar needs in a cave.
const ROOM: i32 = 8;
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

/// The heights of a cave's floor, both ends in: `None` is the whole column.
pub type Depth = Option<[i32; 2]>;

/// The heights in a column where one can stand: the first free cells. A cave's floor is in `depth`.
pub fn floors(ground: Ground, depth: Depth, column: &NoiseColumn) -> Vec<i32> {
    if ground == Ground::Cave {
        let top = column.min + column.blocks.len() as i32;
        let [low, high] = depth.unwrap_or([column.min, top]);
        let free = |y: i32| (0..ROOM).all(|up| column.get(y + up) == NoiseBlock::Air);
        // rock over it: not dry land under the sky, which a pit has
        let roof = |y: i32| (y + ROOM..top).any(|over| column.get(over).is_solid());
        let heights = low.max(column.min + 2)..=high.min(top);
        return heights
            .filter(|y| solid(column, *y, 2) && free(*y) && roof(*y))
            .collect();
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

/// Whether a column has a floor near `y`.
fn near(floors: &[i32], y: i32) -> bool {
    floors.iter().any(|other| (other - y).abs() <= UNEVEN)
}

/// The first free cell for an altar in the middle of `at`; `pick` chooses between floors that are equally good.
///
/// On the surface the floor is not under the sea level `sea`: dry land there is the floor of a pit or of a cave that
/// opens to the sky (seed 148148 had a desert altar 40 blocks under the sand). Each point round the altar has a floor
/// near its own. In a cave, so do most points of the yard further out, and
/// of several floors the one with the most room round it wins: the floor of a big cave, not a pocket over it.
///
/// A column costs the host a noise column (in a start, on a worker with a time budget): the search stops as soon as no
/// floor can be good any more.
pub fn spot(
    ground: Ground,
    depth: Depth,
    at: [i32; 2],
    sea: i32,
    column: &mut dyn FnMut(i32, i32) -> NoiseColumn,
    pick: &mut dyn FnMut(usize) -> usize,
) -> Option<i32> {
    let mut found = floors(ground, depth, &column(at[0], at[1]));
    if ground == Ground::Surface {
        found.retain(|y| *y >= sea);
    }
    let mut floors_at = |[x, z]: [i32; 2]| floors(ground, depth, &column(at[0] + x, at[1] + z));
    // each point next to the altar has a floor near it
    for way in ring(HALF) {
        if found.is_empty() {
            return None;
        }
        let there = floors_at(way);
        found.retain(|y| near(&there, *y));
    }
    if found.is_empty() {
        return None;
    }
    // in a cave, most points of the yard too: the count of those that have, for each floor
    let mut room = vec![0usize; found.len()];
    if ground == Ground::Cave {
        let mut walls = vec![0usize; found.len()];
        for way in ring(YARD) {
            let there = floors_at(way);
            for (n, y) in found.iter().enumerate() {
                if near(&there, *y) {
                    room[n] += 1;
                } else {
                    walls[n] += 1;
                }
            }
            if walls.iter().all(|walls| *walls > YARD_WALLS) {
                return None;
            }
        }
        let good = walls.iter().map(|walls| *walls <= YARD_WALLS);
        let kept: Vec<(usize, i32)> = good
            .zip(room.iter().zip(&found))
            .filter(|(g, _)| *g)
            .map(|(_, (r, y))| (*r, *y))
            .collect();
        room = kept.iter().map(|(r, _)| *r).collect();
        found = kept.into_iter().map(|(_, y)| y).collect();
    }
    let most = *room.iter().max()?;
    let best: Vec<i32> = found
        .into_iter()
        .zip(room)
        .filter(|(_, r)| *r == most)
        .map(|(y, _)| y)
        .collect();
    Some(best[pick(best.len()).min(best.len() - 1)])
}
