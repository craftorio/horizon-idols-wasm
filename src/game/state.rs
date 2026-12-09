//! What the mod keeps while a server runs. The lock is never held during a call to the host: a call can come back into
//! the mod (a block that goes, a menu that closes).

use super::guard::Dig;
use super::pocket::Totems;
use super::travel::Arrival;
use super::ui::Session;
use super::wither::Curse;
use crate::config::Settings;
use crate::fit::Language;
use crate::menu::Page;
use crate::registry::{BAD_FILE, FILE, Registry};
use mod_api::{ConfigFile, ConfigPath, ConsoleLevel, HostSide, LevelRef, ServerHost};
use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

#[derive(Default)]
pub struct State {
    pub settings: Settings,
    pub registry: Registry,
    /// The registry was read from the world's file.
    loaded: bool,
    /// The registry changed and is written at the end of the tick.
    pub unsaved: bool,
    /// The idol menus that are open, by player.
    pub sessions: HashMap<u128, Session>,
    /// The views that players asked for: the player, and the lower half.
    pub opening: Vec<(u128, LevelRef, [i32; 3], Page)>,
    /// The players whose menu closes, and its level.
    pub closing: Vec<(u128, LevelRef)>,
    pub langs: HashMap<u128, Language>,
    /// The idols (lower or upper half) whose slot changed in this tick.
    pub changed: HashSet<(LevelRef, [i32; 3])>,
    /// Whose idols lie in the two slots of an idol's swap, by its lower half.
    pub swappers: HashMap<(LevelRef, [i32; 3]), u128>,
    /// The idols that players dig, by player.
    pub digs: HashMap<u128, Dig>,
    /// The lower halves that players broke in this tick, and whether each was his own.
    pub broken: HashMap<[i32; 3], bool>,
    /// The idols that explode after this tick, with the players who destroyed them.
    pub blasts: Vec<(u128, LevelRef, [i32; 3])>,
    /// The players who wither because of an idol.
    pub curses: HashMap<u128, Curse>,
    /// The player whom an idol's explosion hurts, while it goes off.
    pub victim: Option<u32>,
    /// The players on their way to an idol.
    pub arrivals: Vec<Arrival>,
    /// A warning about the settings file, for the log when it is open.
    pub config_warning: Option<String>,
    /// The log says once that Grief Protection gives no answer.
    pub said_unknown_land: bool,
    /// The totems' menus, presses and channels.
    pub totems: Totems,
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Default::default);

/// Runs `f` with the state of the mod. `f` must not call the host.
pub fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    f(&mut STATE.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
}

pub fn settings() -> Settings {
    with(|state| state.settings.clone())
}

pub fn log(host: &mut dyn ServerHost, level: ConsoleLevel, line: &str) {
    let _ = host.messages().console_log(crate::NAMESPACE, level, line);
}

/// `config_loading` and `config_reloading`: the settings of `craftorio_idols.toml`. A file that cannot be read leaves
/// the settings as they are. The server's log is not open while the settings load: a warning waits for `tell_config`.
pub fn take_config(host: HostSide, file: &ConfigFile) {
    if file.mod_id != crate::NAMESPACE {
        return;
    }
    let warning = match Settings::parse(&file.text) {
        Ok(settings) => {
            with(|state| state.settings = settings);
            crate::config::bad_rename_by(&file.text).map(|word| {
                format!(
                    "{}: rename_by = \"{word}\" is not own, operators or anyone; own is used",
                    file.file
                )
            })
        }
        Err(why) => Some(format!("{}: {why}; the settings from before stay", file.file)),
    };
    if let (Some(line), HostSide::Server(_)) = (warning, host) {
        with(|state| state.config_warning = Some(line));
    }
}

/// After a level's tick: the warning about the settings file, once.
pub fn tell_config(host: &mut dyn ServerHost) {
    if let Some(line) = with(|state| state.config_warning.take()) {
        log(host, ConsoleLevel::Warn, &line);
    }
}

/// Reads the registry of the world, once.
pub fn load(host: &mut dyn ServerHost) {
    if with(|state| std::mem::replace(&mut state.loaded, true)) {
        return;
    }
    let read = ConfigPath::new(FILE)
        .ok()
        .and_then(|path| host.world_data_files().read(&path).ok());
    let Some(bytes) = read else { return };
    match Registry::from_text(&String::from_utf8_lossy(&bytes)) {
        Ok(registry) => with(|state| {
            // idols of an older version have new names now
            state.unsaved = registry.to_text().as_bytes() != bytes;
            state.registry = registry;
        }),
        Err(why) => {
            if let Ok(path) = ConfigPath::new(BAD_FILE) {
                let _ = host.world_data_files().write(&path, &bytes);
            }
            let line = format!("{FILE}: {why}; it is kept as {BAD_FILE}, and the list starts empty");
            log(host, ConsoleLevel::Warn, &line);
        }
    }
}

/// The end of a tick: writes the registry when it changed.
pub fn save(host: &mut dyn ServerHost) {
    with(|state| state.broken.clear());
    let text = with(|state| std::mem::take(&mut state.unsaved).then(|| state.registry.to_text()));
    let Some(text) = text else { return };
    let written = ConfigPath::new(FILE)
        .ok()
        .is_some_and(|path| host.world_data_files().write(&path, text.as_bytes()).is_ok());
    if !written {
        log(host, ConsoleLevel::Error, &format!("{FILE} could not be written"));
    }
}

/// The server stopped: the next world has its own list. The settings of the next world are read before it opens.
pub fn forget_world() {
    with(|state| {
        let settings = state.settings.clone();
        *state = State {
            settings,
            ..State::default()
        };
    });
}
