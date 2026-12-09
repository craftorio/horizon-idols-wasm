//! The totems (`idols-totems`): the straw totem, bound to one idol, and the wither totem, with the idols' list and one
//! home. Rules without the game, tested in `tests/pocket*.rs`; `game::pocket` is the hooks' way to them. "pocket" in the
//! names: the art files call the idols "totems".

pub mod channel;
pub mod confirm;
pub mod data;
pub mod lore;
pub mod view;

use crate::config::Settings;

/// The two totems.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Straw,
    Wither,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Straw, Kind::Wither];

    pub fn item(self) -> &'static str {
        match self {
            Kind::Straw => "craftorio_idols:straw_totem",
            Kind::Wither => "craftorio_idols:wither_totem",
        }
    }

    pub fn of_item(id: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|kind| kind.item() == id)
    }

    /// The wait after a jump, in ticks.
    pub fn cooldown(self, settings: &Settings) -> u32 {
        let seconds = match self {
            Kind::Straw => settings.straw_totem_cooldown_seconds,
            Kind::Wither => settings.wither_totem_cooldown_seconds,
        };
        seconds * 20
    }

    /// The price of a jump that costs `cost` by idol.
    pub fn price(self, cost: u32, settings: &Settings) -> u32 {
        match self {
            Kind::Straw => cost,
            Kind::Wither => cost.saturating_mul(settings.wither_totem_price_factor),
        }
    }
}

/// The most energy a totem holds: a full idol slot of emeralds.
pub fn most(settings: &Settings) -> u32 {
    crate::fuel::SLOT.saturating_mul(settings.emerald)
}
