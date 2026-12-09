//! What a jump costs (design D5), from an idol or from a player's spot (a totem, design D6 of `idols-totems`).

use crate::config::Settings;
use crate::registry::{Idol, Kind};

/// Where a jump starts: an idol, or the block under a player with a totem (never free).
#[derive(Clone, Debug, PartialEq)]
pub struct Start {
    pub dimension: String,
    pub pos: [i32; 3],
    pub kind: Kind,
}

impl Start {
    pub fn of(idol: &Idol) -> Start {
        Start {
            dimension: idol.dimension.clone(),
            pos: idol.pos,
            kind: idol.kind,
        }
    }

    /// A player's spot: a totem pays as a player idol does.
    pub fn spot(dimension: &str, pos: [i32; 3]) -> Start {
        Start {
            dimension: dimension.to_owned(),
            pos,
            kind: Kind::Player,
        }
    }
}

/// The energy of a jump from idol `from` to idol `to`.
pub fn cost(settings: &Settings, from: &Idol, to: &Idol) -> u32 {
    cost_from(settings, &Start::of(from), to)
}

/// The energy of a jump from `start` to idol `to`.
pub fn cost_from(settings: &Settings, start: &Start, to: &Idol) -> u32 {
    // a jump to the spawn's global idol pays as any other (the owner, 2026-12-06)
    if settings.free(start.kind) {
        return 0;
    }
    if start.dimension != to.dimension {
        return settings.other_dimension;
    }
    let blocks = blocks_from(start, to);
    // a short jump is free (the owner, 0.3.2); 0 turns it off
    if blocks <= settings.free_distance {
        return 0;
    }
    let way = blocks.saturating_mul(settings.per_block);
    settings.base.saturating_add(way).min(settings.max_same)
}

/// The straight way between two idols of one dimension, in whole blocks, rounded up.
pub fn blocks(from: &Idol, to: &Idol) -> u32 {
    blocks_from(&Start::of(from), to)
}

/// The straight way from `start` to `to`, in whole blocks, rounded up.
pub fn blocks_from(start: &Start, to: &Idol) -> u32 {
    let squares: f64 = (0..3)
        .map(|i| (f64::from(start.pos[i]) - f64::from(to.pos[i])).powi(2))
        .sum();
    // a distance is far under u32::MAX
    squares.sqrt().ceil() as u32
}
