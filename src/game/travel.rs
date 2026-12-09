//! The jump (design D9): the checks, the payment, the teleport, and the spot to stand on when the player arrives.

use super::data;
use super::state::{settings, with};
use super::text;
use super::ui::Session;
use crate::arrive::{self, Ground, Spot};
use crate::config::Mode;
use crate::cost::cost;
use crate::registry::Idol;
use mod_api::{Host, LevelRef, ParticleKey, ParticleOptions, PlayerRef, ServerHost, SoundSource};
use std::sync::OnceLock;

/// `minecraft:portal`, found when the mod registers.
pub static PORTAL: OnceLock<ParticleKey> = OnceLock::new();

const SOUND: &str = "minecraft:block.portal.travel";
/// That sound is loud and long: this is as quiet as it should be at a jump.
const VOLUME: f32 = 0.05;
/// A player who is this far from the idol cannot leave from it (his reach, with a margin).
pub const REACH: f64 = 10.0;
/// How long the mod waits for the target's chunks.
const WAIT_TICKS: u32 = 600;

/// A player on the way to an idol.
pub struct Arrival {
    player: u128,
    idol: Idol,
    ticks: u32,
}

/// The world at an idol.
struct World<'a> {
    host: &'a dyn Host,
    level: LevelRef,
}

impl Ground for World<'_> {
    fn floor(&self, pos: [i32; 3]) -> Option<f64> {
        self.level
            .block_floor_height(self.host, pos)
            .filter(|floor| floor.is_finite())
    }

    fn room(&self, [x, y, z]: Spot) -> bool {
        // a hair over the floor, so the floor itself does not count
        let body = [x - 0.3, y + 0.01, z - 0.3, x + 0.3, y + 1.8, z + 0.3];
        let feet = [x, y, z].map(|c| c.floor() as i32);
        let hurts = |pos| {
            let block = self.level.block(self.host, pos).map(|block| block.id(self.host));
            let block = block.as_deref().unwrap_or_default();
            ["minecraft:lava", "minecraft:fire", "minecraft:soul_fire"].contains(&block)
        };
        self.level.has_collisions(self.host, body) == Some(false)
            && !hurts(feet)
            && !hurts([feet[0], feet[1] + 1, feet[2]])
    }
}

/// The spot at `idol` when its chunk is loaded. Collisions are known only in the level that ticks now.
fn spot(host: &dyn Host, idol: &Idol) -> Option<Spot> {
    let level = host.level(&idol.dimension).filter(|level| level.in_place(host))?;
    let [x, z] = arrive::normal(&idol.front);
    let [px, py, pz] = idol.pos;
    let sides = [
        idol.pos,
        [px + x, py, pz + z],
        [px - z, py, pz + x],
        [px + z, py, pz - x],
        [px - x, py, pz - z],
    ];
    let loaded = sides.iter().all(|pos| level.is_loaded(host, *pos));
    loaded.then(|| arrive::spot(&World { host, level }, idol.pos, &idol.front))
}

/// `player` clicked idol `target` in the list of `session`.
pub fn go(host: &mut dyn ServerHost, player: u128, session: &Session, target: u32) {
    let Some(handle) = host.player(player) else { return };
    if !can_leave(&*host, handle, session) {
        return;
    }
    let (from, to) = with(|state| {
        (
            state.registry.get(session.id).cloned(),
            state.registry.get(target).cloned(),
        )
    });
    let (Some(from), Some(to)) = (from, to.filter(|to| stands(&*host, to))) else {
        return text::tell(host, handle, text::GONE);
    };
    let Some(placed) = data::read(&*host, session.level, session.pos) else {
        return;
    };
    let settings = settings();
    let Some(fuel) = placed.fuel.pay(cost(&settings, &from, &to), settings.emerald) else {
        let why = match settings.fuel {
            Mode::Emeralds => text::NO_FUEL,
            Mode::Experience => text::NO_ENERGY,
        };
        return text::tell(host, handle, why);
    };
    if !jump(host, handle, &to) {
        return;
    }
    // the list is a menu without a block: the game does not close it
    host.close_menu(player);
    if fuel != placed.fuel {
        placed.write_fuel(host, fuel);
    }
}

/// The jump itself, from an idol or by totem: to a free spot in front of `to`, with the effects at both ends, and the
/// fix-up when the player arrives. False when the teleport failed.
pub fn jump(host: &mut dyn ServerHost, handle: PlayerRef, to: &Idol) -> bool {
    let entity = handle.entity();
    let left = entity.position(&*host).zip(handle.level(&*host));
    let spot = spot(&*host, to).unwrap_or_else(|| arrive::in_front(to.pos, &to.front));
    let rotation = Some([arrive::yaw(&to.front), 0.0]);
    if !entity.teleport_to_level(host, &to.dimension, spot, rotation) {
        return false;
    }
    if let Some((at, level)) = left {
        effects(host, level, at);
    }
    let player = handle.uuid();
    with(|state| {
        state.arrivals.retain(|arrival| arrival.player != player);
        state.arrivals.push(Arrival {
            player,
            idol: to.clone(),
            ticks: 0,
        });
    });
    true
}

/// Whether the block of `idol` is there, as far as its chunk is loaded. An entry without a block leaves the registry.
pub fn stands(host: &dyn Host, idol: &Idol) -> bool {
    let level = host
        .level(&idol.dimension)
        .filter(|level| level.is_loaded(host, idol.pos));
    let gone = level.is_some_and(|level| data::lower(host, level, idol.pos).is_none());
    if gone {
        with(|state| state.unsaved |= state.registry.remove_at(&idol.dimension, idol.pos));
    }
    !gone
}

/// The player is alive and at the idol.
pub fn can_leave(host: &dyn ServerHost, player: PlayerRef, session: &Session) -> bool {
    let entity = player.entity();
    let alive = host
        .living(entity)
        .and_then(|living| living.health(host))
        .is_some_and(|health| health > 0.0);
    let near = entity.position(host).is_some_and(|at| {
        let squares: f64 = (0..3).map(|i| (at[i] - f64::from(session.pos[i]) - 0.5).powi(2)).sum();
        squares <= REACH * REACH
    });
    alive && near && player.level(host) == Some(session.level)
}

/// What a jump shows at both of its ends: a cloud of portal particles, 3 blocks high, and a quiet portal sound.
fn effects(host: &mut dyn ServerHost, level: LevelRef, at: Spot) {
    level.play_sound(host, SOUND, at, SoundSource::Players, VOLUME, 1.0);
    if let Some(portal) = PORTAL.get() {
        let options = ParticleOptions::simple(*portal);
        let middle = [at[0], at[1] + 1.5, at[2]];
        level.send_particles(host, &options, None, middle, [0.8, 0.8, 0.8], 0.6, 128);
    }
}

/// After the tick of the level: a player on his way to an idol here, whose chunks are loaded now, is moved to a free
/// spot, when he is not on one.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let dimension = level.dimension_id();
    let here = |arrival: &mut Arrival| arrival.idol.dimension == dimension;
    for mut arrival in with(|state| state.arrivals.extract_if(.., here).collect::<Vec<_>>()) {
        arrival.ticks += 1;
        let Some(player) = host.player(arrival.player) else {
            continue;
        };
        let there = player.level(&*host).filter(|at| *at == level);
        let at = player.entity().position(&*host);
        // the jump itself lands after the tick of the click
        let ready = there.zip(at).filter(|_| arrival.ticks > 1);
        match ready.zip(spot(&*host, &arrival.idol)) {
            Some(((level, at), spot)) => land(host, player, level, at, spot, &arrival.idol),
            None if arrival.ticks < WAIT_TICKS => with(|state| state.arrivals.push(arrival)),
            None => {}
        }
    }
}

fn land(host: &mut dyn ServerHost, player: PlayerRef, level: LevelRef, at: Spot, spot: Spot, idol: &Idol) {
    let off = (0..3).any(|i| (at[i] - spot[i]).abs() > 0.4);
    if off {
        player
            .entity()
            .teleport_to(host, spot, Some([arrive::yaw(&idol.front), 0.0]));
    }
    effects(host, level, spot);
}
