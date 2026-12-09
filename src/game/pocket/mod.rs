//! The totems in the game (`idols-totems`): the item part, the menu without a block, the binding, the charge, the
//! channel and the view. The rules are in `crate::pocket`.

pub mod bind;
pub mod cast;
pub mod charge;
pub mod fov;
pub mod item;
pub mod menu;
pub mod stack;

use crate::pocket::Kind;
use crate::pocket::view::Page;
use mod_api::{Hand, LevelRef, Registrar, ServerHost};
use std::collections::HashMap;

/// What the server keeps of the totems while it runs.
#[derive(Default)]
pub struct Totems {
    /// The totem menus that are open, by player.
    pub sessions: HashMap<u128, menu::Session>,
    /// The menus that open after the level's tick: the player, the totem's hand, the page.
    pub opening: Vec<(u128, Hand, Page)>,
    /// A held button that is not a cast yet, by player.
    pub presses: HashMap<u128, cast::Press>,
    /// The channels, by player.
    pub channels: HashMap<u128, cast::Channel>,
    /// Cooldowns to send again after a jump to another dimension (the client drops what came before its new level).
    pub later: Vec<cast::Later>,
    /// The server's ticks since it started.
    pub ticks: u64,
}

pub fn register(r: &mut dyn Registrar) {
    for kind in Kind::ALL {
        let item = r.item_key(kind.item());
        r.item_part(item, item::PocketItem);
    }
}

/// After a level's tick: the menus and the channels of its players.
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    menu::tick(host, level);
    cast::tick(host, level);
}

/// The end of a server tick.
pub fn server_tick() {
    super::state::with(|state| state.totems.ticks += 1);
}

/// A player left: his menu, his press and his channel go.
pub fn left(player: u128) {
    super::state::with(|state| {
        state.totems.sessions.remove(&player);
        state.totems.presses.remove(&player);
        state.totems.channels.remove(&player);
        state.totems.later.retain(|later| later.player != player);
    });
}
