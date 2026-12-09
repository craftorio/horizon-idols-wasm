//! Experience points, as vanilla counts them (design D5 of `idols-experience`). A player has a level and a bar; the mod
//! counts his points from both, takes a price, and gives back the new level and the points in its bar.

/// The points that `level` needs to fill its bar (vanilla's `Player.getXpNeededForNextLevel`).
pub fn needed(level: u32) -> u32 {
    match level {
        30.. => 112 + (level - 30) * 9,
        15.. => 37 + (level - 15) * 5,
        _ => 7 + level * 2,
    }
}

/// The points of all levels below `level`.
pub fn of_level(level: u32) -> u64 {
    let level = u64::from(level);
    match level {
        32.. => (9 * level * level + 4440 - 325 * level) / 2,
        17.. => (5 * level * level + 720 - 81 * level) / 2,
        _ => level * level + 6 * level,
    }
}

/// The points in a bar of `level` that is filled to `progress` (0 to 1). The game keeps the bar as a share, so a whole
/// number comes back with a small error: a value this near to a whole number is that number, else it is rounded down.
pub fn in_bar(level: u32, progress: f32) -> u32 {
    let raw = f64::from(progress.clamp(0.0, 1.0)) * f64::from(needed(level));
    let near = raw.round();
    let points = if (raw - near).abs() < 1e-3 { near } else { raw.floor() };
    // a bar is never full: at most one point under it
    (points as u32).min(needed(level).saturating_sub(1))
}

/// All the points of a player with `level` and a bar at `progress`.
pub fn total(level: u32, progress: f32) -> u64 {
    of_level(level) + u64::from(in_bar(level, progress))
}

/// The level and the points in its bar of `points` in all.
pub fn split(points: u64) -> (u32, u32) {
    let mut level = 0;
    while of_level(level + 1) <= points {
        level += 1;
    }
    // the points over the level are fewer than it needs
    (level, (points - of_level(level)) as u32)
}

/// The level and the bar's points after a price of `price` points; none when the player has fewer.
pub fn take(level: u32, progress: f32, price: u32) -> Option<(u32, u32)> {
    let left = total(level, progress).checked_sub(u64::from(price))?;
    Some(split(left))
}

/// The points of the top `levels` levels of a player with `level` and a bar at `progress` (design D4 of
/// `idols-experience-amount`): after them he is at `level − levels` with his bar at the same share. None for no level,
/// for more levels than he has, and for a sum past `u32`.
pub fn top(level: u32, progress: f32, levels: u32) -> Option<u32> {
    let below = level.checked_sub(levels).filter(|_| levels > 0)?;
    u32::try_from(total(level, progress) - total(below, progress)).ok()
}
