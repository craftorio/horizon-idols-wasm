//! On the client: the particles at the idols that the player knows (`crate::particles`). The game's particle setting
//! thins them out, as all others.

use super::data::{ID, int};
use super::known::KNOWN;
use super::travel::PORTAL;
use crate::particles::{FALL, idle, learned};
use crate::registry::Kind;
use crate::style::Style;
use mod_api::{
    BlockEntityClientTickEvent, ClientHost, Holder, Host, HostBlockStates, ParticleKey, ParticleOptions, Registrar,
};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

/// `minecraft:enchant`, found when the mod registers.
pub static ENCHANT: OnceLock<ParticleKey> = OnceLock::new();

/// The particles of the looks that have their own.
static OWN: OnceLock<HashMap<Style, ParticleKey>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = ENCHANT.set(r.particle_key("minecraft:enchant"));
    let own = Style::all().filter_map(|style| Some((style, r.particle_key(style.particle()?))));
    let _ = OWN.set(own.collect());
    let _ = GOLD.set(r.particle_key("craftorio_idols:gold"));
}

/// The idols that this client has seen, and whether the player knew them.
static SEEN: LazyLock<Mutex<HashMap<u32, bool>>> = LazyLock::new(Default::default);

/// A number from 0 to 1 (SplitMix64; particles need no better one).
fn random() -> f64 {
    static STATE: AtomicU64 = AtomicU64::new(0);
    const STEP: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut z = STATE.fetch_add(STEP, Ordering::Relaxed).wrapping_add(STEP);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
}

/// The golden sparks of the idols of the server.
static GOLD: OnceLock<ParticleKey> = OnceLock::new();

/// The player left the world.
pub fn forget() {
    SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clear();
}

/// Whether the player learned idol `id` since the last tick.
fn new(id: u32, knows: bool) -> bool {
    let mut seen = SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    seen.insert(id, knows) == Some(false) && knows
}

/// A client tick of an idol. The lower half has the id, and shows the particles of both.
pub fn tick(host: &mut dyn ClientHost, event: &mut BlockEntityClientTickEvent<'_>) {
    super::mode::see(&event.entity.nbt);
    let Some(id) = int(&event.entity.nbt, ID) else { return };
    let Some(player) = host.local_player() else { return };
    let kind = Kind::of_block(&event.state.block().id(&*host));
    let known = KNOWN.get_existing(host.attachments(), Holder::Player(player.uuid()));
    let knows = match kind {
        Some(Kind::Player) => known.ok().flatten().is_some_and(|known| known.idols.contains(&id)),
        Some(Kind::Global | Kind::Departure) => true,
        _ => false,
    };
    let learns = new(id, knows);
    if !knows {
        return;
    }
    let Some(at) = player.entity().position(&*host as &dyn Host) else {
        return;
    };
    let (Some(portal), Some(enchant)) = (PORTAL.get(), ENCHANT.get()) else {
        return;
    };
    let states = host.block_states();
    let look = event
        .state
        .property(&states, "style")
        .ok()
        .flatten()
        .and_then(Style::parse);
    let own = match kind {
        Some(Kind::Player) => look.and_then(|look| OWN.get()?.get(&look)),
        _ => GOLD.get(),
    };
    let [portal, enchant] = [portal, enchant].map(|usual| ParticleOptions::simple(*own.unwrap_or(usual)));
    let mut rand = random;
    if learns {
        for at in learned(event.pos, &mut rand) {
            host.add_particle(&enchant, at, FALL);
        }
    }
    let [x, y, z] = event.pos;
    for cell in [event.pos, [x, y + 1, z]] {
        let way = std::array::from_fn(|i| cell[i] - at[i].floor() as i32);
        if let Some([a, b]) = idle(cell, way, &mut rand) {
            host.add_particle(&portal, a, [0.0; 3]);
            host.add_particle(&enchant, b, [0.0; 3]);
        }
    }
}
