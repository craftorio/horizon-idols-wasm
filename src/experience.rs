//! Experience as the fuel (`idols-experience-amount`): the energy of points, a pour of whole levels, the most levels that
//! fit into an idol, and the state of the charge button.

use crate::config::Settings;
use crate::fuel::SLOT;
use crate::points;

/// What a point is worth: the energy of one emerald, and the points that give it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    pub emerald: u32,
    pub points: u32,
}

impl Rate {
    /// The rate of the settings.
    pub fn of(settings: &Settings) -> Rate {
        Rate {
            emerald: settings.emerald,
            points: settings.experience_per_emerald,
        }
    }

    /// The energy of `points`, rounded down: the rounding is against the player (design D4).
    pub fn energy(self, points: u32) -> u32 {
        let energy = u64::from(points) * u64::from(self.emerald) / u64::from(self.points.max(1));
        u32::try_from(energy).unwrap_or(u32::MAX)
    }

    /// The energy that fits into an idol with `total`: up to a full slot of emeralds.
    pub fn room(self, total: u32) -> u32 {
        SLOT.saturating_mul(self.emerald).saturating_sub(total)
    }
}

/// A player's experience: his level and the share of his bar (0 to 1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Player {
    pub level: u32,
    pub progress: f32,
}

/// A pour of whole levels: what the player pays, and what the idol gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pour {
    pub levels: u32,
    pub points: u32,
    pub energy: u32,
}

/// The top `levels` levels of `player` (design D4); none for 0 levels and for more than he has.
pub fn pour(player: Player, levels: u32, rate: Rate) -> Option<Pour> {
    let points = points::top(player.level, player.progress, levels)?;
    Some(Pour {
        levels,
        points,
        energy: rate.energy(points),
    })
}

/// The most whole levels of `player` whose energy fits into an idol with `total` (design D5); 0 when not one does.
pub fn most(player: Player, total: u32, rate: Rate) -> u32 {
    let room = rate.room(total);
    // each level more costs more, so the first one that does not fit ends the count
    let fits = |levels: &u32| pour(player, *levels, rate).is_some_and(|pour| pour.energy <= room);
    (1..=player.level).take_while(fits).last().unwrap_or(0)
}

/// What a press of the charge button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    /// It opens the chooser, with at most this many levels.
    Levels(u32),
    /// Creative mode: it adds this energy, which fills the idol, and takes nothing (design D6).
    Fill(u32),
}

/// Why the button is grey.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grey {
    /// The idol has a full slot's energy.
    Full,
    /// The player has levels, but not one whole level fits.
    NoWhole,
    /// The player is at level 0.
    TooLittle,
}

/// The button of `player` at an idol with `total` energy: what a press does, or why it is grey.
pub fn button(player: Player, total: u32, rate: Rate, creative: bool) -> Result<Offer, Grey> {
    let room = rate.room(total);
    if room == 0 {
        return Err(Grey::Full);
    }
    if creative {
        return Ok(Offer::Fill(room));
    }
    if player.level == 0 {
        return Err(Grey::TooLittle);
    }
    match most(player, total, rate) {
        0 => Err(Grey::NoWhole),
        most => Ok(Offer::Levels(most)),
    }
}
