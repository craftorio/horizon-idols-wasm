//! What a jump costs (design D5).

use crate::config::Settings;
use crate::registry::Idol;

/// The energy of a jump from idol `from` to idol `to`.
pub fn cost(settings: &Settings, from: &Idol, to: &Idol) -> u32 {
    // a jump to the spawn's global idol pays as any other (the owner, 2026-12-06)
    if settings.free(from.kind) {
        return 0;
    }
    if from.dimension != to.dimension {
        return settings.other_dimension;
    }
    let squares: f64 = (0..3)
        .map(|i| (f64::from(from.pos[i]) - f64::from(to.pos[i])).powi(2))
        .sum();
    // whole blocks, rounded up; a distance is far under u32::MAX
    let blocks = squares.sqrt().ceil() as u32;
    let way = blocks.saturating_mul(settings.per_block);
    settings.base.saturating_add(way).min(settings.max_same)
}

/// The straight way between two idols of one dimension, in whole blocks, rounded up.
pub fn blocks(from: &Idol, to: &Idol) -> u32 {
    let squares: f64 = (0..3)
        .map(|i| (f64::from(from.pos[i]) - f64::from(to.pos[i])).powi(2))
        .sum();
    // a distance is far under u32::MAX
    squares.sqrt().ceil() as u32
}
