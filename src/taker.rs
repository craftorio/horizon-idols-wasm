//! Who takes emeralds out of an idol, and whose own it is (design D8).

use crate::config::RenameBy;
use crate::registry::{Idol, Kind};

/// Whose land an idol stands on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Land {
    /// No claim, or no Grief Protection.
    Free,
    /// An admin claim.
    Server,
    /// A player's claim.
    Player(u128),
    /// Grief Protection did not say.
    Unknown,
}

/// The player who asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asker {
    pub player: u128,
    pub operator: bool,
}

/// Who an idol comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Maker {
    /// The player who placed it.
    Player(u128),
    /// Nobody: an idol of a village or of the wild. `locked`: the server's setting keeps it for operators.
    World { locked: bool },
}

/// Whether `asker` may take emeralds out and swap the idol.
pub fn may_take(kind: Kind, maker: Maker, land: Land, asker: Asker) -> bool {
    if asker.operator {
        return true;
    }
    if kind != Kind::Player || maker == (Maker::World { locked: true }) {
        return false;
    }
    match land {
        Land::Free => maker == Maker::Player(asker.player) || maker == (Maker::World { locked: false }),
        Land::Player(owner) => owner == asker.player,
        Land::Server | Land::Unknown => false,
    }
}

/// Whether an idol is the asker's own (the owner, 2026-12-05): one that somebody placed, and whose emeralds he may take.
/// His own idol breaks as any stone, and drops itself and its emeralds. Any other one takes twice as long as obsidian,
/// drops nothing and explodes.
pub fn is_own(kind: Kind, maker: Maker, land: Land, asker: Asker) -> bool {
    let world = kind == Kind::Player && !matches!(maker, Maker::Player(_));
    !world && may_take(kind, maker, land, asker)
}

/// Whether the mod lets `asker` break an idol at all. Claims stop who may not build there before this.
pub fn may_break(maker: Maker, asker: Asker) -> bool {
    asker.operator || maker != (Maker::World { locked: true })
}

/// Whether `asker` may rename `idol`, by the server's setting. `Own`: only the player who placed it, an operator too.
/// `Operators`: the placer, and an operator any idol. `Anyone`: any player any idol. An idol of the server, of a village
/// or of the wild has no placer: with `Own` nobody renames it in the game.
pub fn may_rename(idol: &Idol, asker: Asker, by: RenameBy) -> bool {
    let placer = idol.kind == Kind::Player && idol.placer == Some(asker.player);
    match by {
        RenameBy::Own => placer,
        RenameBy::Operators => placer || asker.operator,
        RenameBy::Anyone => true,
    }
}

/// Where the fuel slot is in the menu.
pub const FUEL_SLOT: i32 = 0;

/// A click in the menu: the slot, the `ClickType` (0 pickup, 1 quick move, 2 swap, 3 clone, 4 throw, 6 pickup all),
/// and whether the stack on the cursor is the same item as the emeralds in the slot.
#[derive(Clone, Copy, Debug)]
pub struct Click {
    pub slot: i32,
    pub mode: i32,
    pub same_on_cursor: bool,
}

/// Whether a click takes something out of a fuel slot that is not empty.
pub fn takes(click: Click) -> bool {
    let on_slot = click.slot == FUEL_SLOT;
    match click.mode {
        // emeralds on the cursor go in; another stack would change places with the emeralds
        0 => on_slot && !click.same_on_cursor,
        1 | 2 | 4 => on_slot,
        // a double-click gathers from every slot of the menu
        6 => click.same_on_cursor,
        _ => false,
    }
}
