//! The particles at an idol that the player knows, as at a waystone: portal and enchantment particles round each half.

/// What the particles draw from: a number from 0 to 1.
pub type Rand<'a> = &'a mut dyn FnMut() -> f64;

/// How often the game shows something of a block (`animateTick`) with a player at `way` blocks from it: for each client
/// tick it looks at 667 places up to 16 and up to 32 blocks away, the near ones more often.
pub fn chance(way: [i32; 3]) -> f64 {
    let near = |radius: f64| -> f64 {
        way.iter()
            .map(|d| (radius - f64::from(*d).abs()).max(0.0) / (radius * radius))
            .product()
    };
    667.0 * (near(16.0) + near(32.0))
}

/// Three of four times that the game looks at a half, it shows one particle of each kind.
const SHOWN: f64 = 0.75;

/// Where the two particles of the half at `cell` go in this tick; none in most ticks.
pub fn idle(cell: [i32; 3], way: [i32; 3], rand: Rand) -> Option<[[f64; 3]; 2]> {
    (rand() < chance(way) * SHOWN).then(|| [(); 2].map(|()| around(cell, 1.5, 0.5, rand)))
}

/// A place in a square of `size` round the middle of `cell`, `up` over its bottom.
fn around(cell: [i32; 3], size: f64, up: f64, rand: Rand) -> [f64; 3] {
    let [x, y, z] = cell.map(f64::from);
    let mut side = |at: f64| at + 0.5 + (rand() - 0.5) * size;
    [side(x), y + up, side(z)]
}

/// How fast the letters of a learned idol fall.
pub const FALL: [f64; 3] = [0.0, -5.0, 0.0];

/// The enchantment letters that fall on an idol when the player learns it.
pub fn learned(cell: [i32; 3], rand: Rand) -> Vec<[f64; 3]> {
    (0..64)
        .map(|n| around(cell, 2.0, 3.0 + f64::from(n % 2), rand))
        .collect()
}
