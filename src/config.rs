//! The settings: `craftorio_idols.toml` (for each world in `serverconfig/`, else in `config/`).

use crate::registry::Kind;
use crate::world::Place;
use serde::{Deserialize, Deserializer};

pub const FILE: &str = "craftorio_idols.toml";

pub const DEFAULT: &str = r#"# Craftorio Idols: what a jump costs, in energy. The idol that the player leaves from pays.

# The energy of one emerald. It is the unit of energy also when experience is the fuel.
emerald = 1000
# The fuel of the idols: "emeralds" (the slot) or "experience" (a button in the menu). Jumps cost the same energy in both.
# After a change, the emeralds in idols stay fuel and can be taken out, and the energy from experience stays.
fuel = "emeralds"
# In experience mode: the experience points that give the energy of one emerald (from 1 to 10000).
experience_per_emerald = 50
# In the same dimension, a jump of at most this many blocks (the straight way, up and down too) is free, from an idol
# and by totem; 0 turns it off.
free_distance = 48
# In the same dimension: the base, and this much for each block of distance, up to the most.
base = 50
per_block = 1
max_same = 1000
# Into another dimension.
other_dimension = 3000
# A global or a departure idol needs no emeralds: jumps from it cost nothing. When false, it pays with its own emeralds.
admin_idols_free = true

# The idols of villages and of the wild, which nobody placed. When true, only operators break such an idol, take its
# emeralds or swap it. Everyone can still use it.
village_idols_need_operator = false
wild_idols_need_operator = false

# A player who destroys an idol that is not his own is hurt by an explosion (a creeper has 3, 0 is none) and withers:
# the level (0 is none) and the seconds.
explosion_power = 6.0
wither_level = 4
wither_seconds = 30

# Who may rename an idol. "own": only the player who placed it (an operator too, and only his own; an idol that nobody
# placed, of the spawn, a village or the wild, is not renamed in the game). "operators": the placer, and operators any
# idol. "anyone": any player any idol. A rename keeps the idol's number, the lists and the stars. Another word means "own".
rename_by = "own"

# What a swap in an idol's menu costs: experience levels, 0 is free. Players in creative mode pay nothing.
swap_levels = 3

# The totems. A jump by totem comes after a channel of so many seconds (1 to 60). Moving more than half a block or a hit
# cancels it, when these are true.
totem_channel_seconds = 4
totem_cancel_on_move = true
totem_cancel_on_damage = true
# The wait after a jump, for all totems of a kind of the player (0 to 3600 seconds; 0 is none).
straw_totem_cooldown_seconds = 30
wither_totem_cooldown_seconds = 30
# A jump by wither totem costs the idols' price times this (1 to 100).
wither_totem_price_factor = 3
"#;

/// Who may rename an idol.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RenameBy {
    /// Only the player who placed it.
    #[default]
    Own,
    /// The placer, and operators any idol.
    Operators,
    /// Any player any idol.
    Anyone,
}

impl RenameBy {
    /// The setting's word, if it is one.
    pub fn from_word(word: &str) -> Option<RenameBy> {
        match word {
            "own" => Some(RenameBy::Own),
            "operators" => Some(RenameBy::Operators),
            "anyone" => Some(RenameBy::Anyone),
            _ => None,
        }
    }
}

/// What all idols of the server burn (design D1 of `idols-experience`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Emeralds in the slot.
    Emeralds,
    /// Experience, by a button in the menu.
    #[default]
    Experience,
}

impl Mode {
    /// Whether new emeralds go into an idol: by the menu, a right-click or a hopper.
    pub fn takes_emeralds(self) -> bool {
        self == Mode::Emeralds
    }
}

/// An unknown word is `own`; `bad_rename_by` tells the log about it.
fn rename_by<'de, D: Deserializer<'de>>(de: D) -> Result<RenameBy, D::Error> {
    let word = String::deserialize(de)?;
    Ok(RenameBy::from_word(&word).unwrap_or_default())
}

/// The word of `rename_by` in a file, when it is not one of the three.
pub fn bad_rename_by(text: &str) -> Option<String> {
    let value: toml::Value = toml::from_str(text).ok()?;
    let word = value.get("rename_by")?.as_str()?;
    RenameBy::from_word(word).is_none().then(|| word.to_owned())
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    pub emerald: u32,
    pub fuel: Mode,
    pub experience_per_emerald: u32,
    pub free_distance: u32,
    pub base: u32,
    pub per_block: u32,
    pub max_same: u32,
    pub other_dimension: u32,
    pub admin_idols_free: bool,
    pub village_idols_need_operator: bool,
    pub wild_idols_need_operator: bool,
    pub explosion_power: f32,
    pub wither_level: u32,
    pub wither_seconds: u32,
    pub swap_levels: u32,
    #[serde(deserialize_with = "rename_by")]
    pub rename_by: RenameBy,
    pub totem_channel_seconds: u32,
    pub totem_cancel_on_move: bool,
    pub totem_cancel_on_damage: bool,
    pub straw_totem_cooldown_seconds: u32,
    pub wither_totem_cooldown_seconds: u32,
    pub wither_totem_price_factor: u32,
}

impl Settings {
    /// The owner's numbers, as a constant (the mod's state starts with them, before the file is read).
    pub const FALLBACK: Settings = Settings {
        emerald: 1000,
        fuel: Mode::Emeralds,
        experience_per_emerald: 50,
        free_distance: 48,
        base: 50,
        per_block: 1,
        max_same: 1000,
        other_dimension: 3000,
        admin_idols_free: true,
        village_idols_need_operator: false,
        wild_idols_need_operator: false,
        explosion_power: 6.0,
        wither_level: 4,
        wither_seconds: 30,
        swap_levels: 3,
        rename_by: RenameBy::Own,
        totem_channel_seconds: 4,
        totem_cancel_on_move: true,
        totem_cancel_on_damage: true,
        straw_totem_cooldown_seconds: 30,
        wither_totem_cooldown_seconds: 30,
        wither_totem_price_factor: 3,
    };

    /// Whether an idol of the world there is for operators only.
    pub fn locked(&self, place: Place) -> bool {
        match place {
            Place::Village => self.village_idols_need_operator,
            Place::Wild => self.wild_idols_need_operator,
        }
    }

    /// Whether an idol of this kind needs no fuel.
    pub fn free(&self, kind: Kind) -> bool {
        self.admin_idols_free && kind != Kind::Player
    }

    /// The settings of a file. An emerald must give from 1 to 100 000 energy, so that a full slot can be counted.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let settings: Settings = toml::from_str(text).map_err(|e: toml::de::Error| e.to_string())?;
        if !(1..=100_000).contains(&settings.emerald) {
            return Err(format!("emerald = {}: from 1 to 100000", settings.emerald));
        }
        if !(1..=10_000).contains(&settings.experience_per_emerald) {
            let rate = settings.experience_per_emerald;
            return Err(format!("experience_per_emerald = {rate}: from 1 to 10000"));
        }
        if !(0.0..=64.0).contains(&settings.explosion_power) {
            return Err(format!("explosion_power = {}: from 0 to 64", settings.explosion_power));
        }
        if settings.wither_level > 255 || settings.wither_seconds > 3600 {
            return Err("wither_level goes to 255, wither_seconds to 3600".into());
        }
        totems(&settings)?;
        Ok(settings)
    }
}

/// The ranges of the totems' settings.
fn totems(settings: &Settings) -> Result<(), String> {
    let checks = [
        ("totem_channel_seconds", settings.totem_channel_seconds, 1, 60),
        (
            "straw_totem_cooldown_seconds",
            settings.straw_totem_cooldown_seconds,
            0,
            3600,
        ),
        (
            "wither_totem_cooldown_seconds",
            settings.wither_totem_cooldown_seconds,
            0,
            3600,
        ),
        ("wither_totem_price_factor", settings.wither_totem_price_factor, 1, 100),
    ];
    for (key, value, low, high) in checks {
        if !(low..=high).contains(&value) {
            return Err(format!("{key} = {value}: from {low} to {high}"));
        }
    }
    Ok(())
}

impl Default for Settings {
    fn default() -> Self {
        Settings::FALLBACK
    }
}
