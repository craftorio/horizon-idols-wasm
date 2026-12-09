//! Where a player arrives at an idol (design D9): in front of it, else at another side, else on its top.

/// A place to stand: the feet, in the middle of a cell.
pub type Spot = [f64; 3];

/// What the search asks the world.
pub trait Ground {
    /// The height of the floor in cell `pos`, from the cell's bottom: 0 on the top of a full block below, 0.5 on a
    /// slab in the cell. None for no floor.
    fn floor(&self, pos: [i32; 3]) -> Option<f64>;
    /// Whether a player fits with his feet at `spot`, with nothing there that hurts him.
    fn room(&self, spot: Spot) -> bool;
}

/// The floor may be this much over the idol's own floor (a slab, a carpet).
const STEP: f64 = 0.6;

/// The step to the side that `front` names.
pub fn normal(front: &str) -> [i32; 2] {
    match front {
        "north" => [0, -1],
        "east" => [1, 0],
        "west" => [-1, 0],
        _ => [0, 1],
    }
}

/// The side named `name`.
pub fn side(name: &str) -> Option<&'static str> {
    ["north", "east", "south", "west"]
        .into_iter()
        .find(|side| *side == name)
}

/// The yaw of a player who looks where the idol looks.
pub fn yaw(front: &str) -> f32 {
    match front {
        "north" => 180.0,
        "east" => -90.0,
        "west" => 90.0,
        _ => 0.0,
    }
}

/// The middle of cell `pos` at height `floor`.
fn middle(pos: [i32; 3], floor: f64) -> Spot {
    [
        f64::from(pos[0]) + 0.5,
        f64::from(pos[1]) + floor,
        f64::from(pos[2]) + 0.5,
    ]
}

/// The cell in front of the idol at `pos`, without a look at the world (its chunk is not loaded).
pub fn in_front(pos: [i32; 3], front: &str) -> Spot {
    let [x, z] = normal(front);
    middle([pos[0] + x, pos[1], pos[2] + z], 0.0)
}

/// An idol may stand on a pedestal this high: then the spot is at the foot of it.
const PEDESTAL: i32 = 2;

/// The best spot at the idol at `pos` (its lower half): the four sides, the front first, at the idol's own height,
/// then lower, then its top.
pub fn spot(ground: &dyn Ground, pos: [i32; 3], front: &str) -> Spot {
    let [x, z] = normal(front);
    for down in 0..=PEDESTAL {
        for [dx, dz] in [[x, z], [-z, x], [z, -x], [-x, -z]] {
            let cell = [pos[0] + dx, pos[1] - down, pos[2] + dz];
            let Some(floor) = ground.floor(cell).filter(|floor| (0.0..=STEP).contains(floor)) else {
                continue;
            };
            let spot = middle(cell, floor);
            if ground.room(spot) {
                return spot;
            }
        }
    }
    top(pos)
}

/// On the head of the idol: 2 blocks, and ears or horns of 2 pixels.
pub fn top(pos: [i32; 3]) -> Spot {
    middle(pos, 2.125)
}
