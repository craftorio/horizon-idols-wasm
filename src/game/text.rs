//! The messages that a player sees, through the language files (`tools/lang.py`).

use crate::name::{Name, is_key, shown};
use mod_api::{PlayerRef, ServerHost, Text};

pub const LEARNED: &str = "craftorio_idols.learned";
pub const GONE: &str = "craftorio_idols.gone";
pub const NO_FUEL: &str = "craftorio_idols.no_fuel";
/// Too little fuel, in experience mode.
pub const NO_ENERGY: &str = "craftorio_idols.no_energy";
pub const NOT_TAKER: &str = "craftorio_idols.not_taker";
pub const NOT_PLACER: &str = "craftorio_idols.not_placer";
pub const EVERYONE: &str = "craftorio_idols.everyone";
pub const NO_LEVELS: &str = "craftorio_idols.no_levels";
pub const NOT_SWAPPER: &str = "craftorio_idols.not_swapper";
pub const SAME_LOOK: &str = "craftorio_idols.same_look";

/// Every key of this file (a test finds each in the language files).
pub const KEYS: [&str; 10] = [
    LEARNED,
    GONE,
    NO_FUEL,
    NO_ENERGY,
    NOT_TAKER,
    NOT_PLACER,
    EVERYONE,
    NO_LEVELS,
    NOT_SWAPPER,
    SAME_LOOK,
];

/// The name of an idol.
pub fn name(name: &Name) -> Text {
    match name {
        Name::Text { text } => Text::literal(text.clone()),
        Name::Key { key, args } => {
            let (key, args) = shown(key, args);
            let args = args.iter().map(|arg| match is_key(arg) {
                true => Text::translate(arg.clone(), Vec::new()),
                false => Text::literal(arg),
            });
            Text::translate(key, args.collect())
        }
    }
}

/// Shows a message on the player's action bar.
pub fn tell(host: &mut dyn ServerHost, player: PlayerRef, key: &str) {
    let _ = player.action_bar(host, Text::translate(key, Vec::new()));
}
