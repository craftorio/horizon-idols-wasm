//! The fuel of an idol (design D4): the emeralds in its slot, and the rest: the energy left of burnt emeralds, and the
//! energy from experience (`idols-experience`), which can be more than an emerald's.

use crate::config::Mode;

/// The most emeralds the slot holds.
pub const SLOT: u32 = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fuel {
    /// The emeralds in the slot.
    pub emeralds: u32,
    /// The energy left of burnt emeralds, and the energy from experience.
    pub rest: u32,
}

impl Fuel {
    /// All the energy, when an emerald gives `emerald`.
    pub fn total(self, emerald: u32) -> u32 {
        self.emeralds * emerald + self.rest
    }

    /// The fuel after a jump of `cost`; none when there is not enough. It burns an emerald only when the rest is
    /// less than the cost.
    pub fn pay(self, cost: u32, emerald: u32) -> Option<Fuel> {
        if cost <= self.rest {
            return Some(Fuel {
                rest: self.rest - cost,
                ..self
            });
        }
        let burn = (cost - self.rest).div_ceil(emerald.max(1));
        (burn <= self.emeralds).then(|| Fuel {
            emeralds: self.emeralds - burn,
            rest: self.rest + burn * emerald - cost,
        })
    }

    /// How many of `count` emeralds fit into the slot.
    pub fn fits(self, count: u32) -> u32 {
        count.min(SLOT.saturating_sub(self.emeralds))
    }

    /// The fuel after the first use of an idol of the world, which gets `count` emeralds then: in emerald mode into its
    /// slot, in experience mode their energy into its rest (design D4 of `idols-experience`).
    pub fn stocked(self, mode: Mode, count: u32, emerald: u32) -> Fuel {
        match mode {
            Mode::Emeralds => Fuel {
                emeralds: self.emeralds + self.fits(count),
                ..self
            },
            Mode::Experience => Fuel {
                rest: self.rest.saturating_add(count.saturating_mul(emerald)),
                ..self
            },
        }
    }
}
