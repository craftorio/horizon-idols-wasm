//! The yard of an altar that comes after the features: what it clears of what they grew there.

use crate::wild::place::YARD;

/// How high over the floor the yard is cleared: the tallest basalt column, a mangrove's crown over the idol.
pub const HIGH: i32 = 12;

/// What takes the place of a cleared block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Air,
    /// A waterlogged root at the height of the floor leaves its water, as the swamp round it has.
    Water,
}

/// The cells of the yard round the middle, as `[dx, up, dz]`: a circle of radius `YARD`, from the height of the floor
/// (`up` 0, the cell over the ground) to `HIGH`. The ground under it stays.
pub fn cells() -> impl Iterator<Item = [i32; 3]> {
    let round = (-YARD..=YARD).flat_map(|x| (-YARD..=YARD).map(move |z| (x, z)));
    let round = round.filter(|(x, z)| x * x + z * z <= YARD * YARD);
    round.flat_map(|(x, z)| (0..HIGH).map(move |up| [x, up, z]))
}

/// What a block of the yard becomes, `up` blocks over the floor: nothing when it is not in the list `clear`.
pub fn fill(clear: &[String], name: &str, waterlogged: bool, up: i32) -> Option<Fill> {
    if !clear.iter().any(|one| one == name) {
        return None;
    }
    Some(if waterlogged && up == 0 { Fill::Water } else { Fill::Air })
}
