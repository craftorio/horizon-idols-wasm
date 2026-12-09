//! Giving an idol to take another one (design D6 of `idols-worldgen`). The menu has two slots, as a cooking pot has one
//! for the bowl and one for the meal: an idol that lands in the first is used up at once, and the one that stood there
//! lies in the second.

use crate::taker::FUEL_SLOT;

/// The slot that takes an idol, under the fuel slot.
pub const IN: i32 = FUEL_SLOT + 1;
/// The slot that gives the old one; the player's own slots come after it.
pub const OUT: i32 = IN + 1;

/// What a swap costs a player, in experience levels, and whether he has them. None: nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Price {
    pub levels: u32,
    pub enough: bool,
}

/// The price for a player with `level`; a creative player pays nothing.
pub fn price(levels: u32, level: i32, creative: bool) -> Option<Price> {
    (levels > 0 && !creative).then(|| Price {
        levels,
        enough: i64::from(level) >= i64::from(levels),
    })
}

/// What a click has to do with the swap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Touch<T> {
    /// It puts an idol in: this one, when the click says which.
    Puts(Option<T>),
    /// It takes out what lies in the two slots.
    Takes,
}

/// What a click does: its slot, its `ClickType` (0 pickup, 1 quick move, 2 swap with the hotbar, 4 throw, 6 pickup all),
/// and the player idols on the cursor and in the clicked slot.
pub fn touch<T>(slot: i32, mode: i32, carried: Option<T>, clicked: Option<T>) -> Option<Touch<T>> {
    match mode {
        0 if slot == IN && carried.is_some() => Some(Touch::Puts(carried)),
        1 if slot > OUT && clicked.is_some() => Some(Touch::Puts(clicked)),
        2 if slot == IN => Some(Touch::Puts(None)),
        0 | 1 | 2 | 4 if slot == IN || slot == OUT => Some(Touch::Takes),
        // a double-click gathers from every slot of the menu
        6 if carried.is_some() => Some(Touch::Takes),
        _ => None,
    }
}
