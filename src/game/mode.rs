//! The fuel mode on both sides (design D4 of `idols-experience`). The server has it in its settings. A client does not
//! read the server's settings: it gets the mode in the update tag of each idol, so that its fuel slot takes no emerald in
//! experience mode, also not for a moment.

use super::state::settings;
use crate::config::Mode;
use mod_api::{Compound, Tag};
use std::sync::atomic::{AtomicU8, Ordering};

/// The field of the update tag.
const FIELD: &str = "Fuel";
const EMERALDS: &str = "emeralds";
const EXPERIENCE: &str = "experience";

/// What this client saw: 0 nothing yet, 1 emeralds, 2 experience.
static SEEN: AtomicU8 = AtomicU8::new(0);

/// The server's mode, into an idol's update tag.
pub fn tag(tag: &mut Compound) {
    let word = match settings().fuel {
        Mode::Emeralds => EMERALDS,
        Mode::Experience => EXPERIENCE,
    };
    tag.insert(FIELD.into(), Tag::String(word.into()));
}

/// On the client: an idol's data, with the update tag in it.
pub fn see(data: &Compound) {
    let seen = match data.get(&FIELD.into()) {
        Some(Tag::String(word)) if word.to_string().ok().as_deref() == Some(EXPERIENCE) => 2,
        Some(Tag::String(_)) => 1,
        _ => return,
    };
    SEEN.store(seen, Ordering::Relaxed);
}

/// The player left the world: the next server can have another mode.
pub fn forget() {
    SEEN.store(0, Ordering::Relaxed);
}

/// The mode on this side: what the client saw, else the settings (a server; or a client before any idol).
pub fn current() -> Mode {
    match SEEN.load(Ordering::Relaxed) {
        1 => Mode::Emeralds,
        2 => Mode::Experience,
        _ => settings().fuel,
    }
}
