//! The five steps that the core shows (the block state `charge`), from the total energy of an idol.

/// The values of the block state, from empty to full.
pub const STEPS: [&str; 5] = ["c0", "c1", "c2", "c3", "c4"];
/// What an idol shows that needs no fuel.
pub const FULL: &str = STEPS[4];
/// Below this share of a full stack of emeralds, in percent, the idol is nearly empty and blinks (the owner, 2026-12-05).
const LOW: u32 = 2;
/// The most emeralds of the steps 2 and 3; more is step 4.
const UP_TO: [u32; 2] = [24, 48];

/// The value of the block state `charge` for `total` energy, when an emerald gives `emerald`.
pub fn step(total: u32, emerald: u32) -> &'static str {
    if total == 0 {
        return STEPS[0];
    }
    if total * 100 < LOW * 64 * emerald {
        return STEPS[1];
    }
    let at = UP_TO.iter().position(|most| total <= most * emerald);
    STEPS[2 + at.unwrap_or(UP_TO.len())]
}
