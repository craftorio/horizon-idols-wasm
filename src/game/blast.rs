//! An idol that a player destroys, and that is not his own, explodes (the owner, 2026-12-05). Only he is hurt: no block,
//! no item and no other creature. The wither finishes whom the explosion leaves alive.

use super::state::{log, settings, with};
use super::{data, wither};
use mod_api::{
    ConsoleLevel, ExplosionCalculator, ExplosionDetonateEvent, ExplosionInteraction, ExplosionSettings, Host, LevelRef,
    PlayerRef, ServerHost, SoundSource,
};

/// The damage type, with death messages of its own.
pub const DAMAGE: &str = "craftorio_idols:idol";
const HISS: &str = "minecraft:entity.creeper.primed";

/// The explosion comes after the level's tick, when the idol is gone.
pub fn queue(player: u128, level: LevelRef, pos: [i32; 3]) {
    with(|state| state.blasts.push((player, level, pos)));
}

fn middle(pos: [i32; 3]) -> [f64; 3] {
    let [x, y, z] = pos.map(f64::from);
    [x + 0.5, y + 1.0, z + 0.5]
}

pub fn hiss(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if settings().explosion_power > 0.0 {
        let _ = level.play_sound(host, HISS, middle(pos), SoundSource::Blocks, 1.5, 0.8);
    }
}

/// After the level's tick: the idols that were destroyed there.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let here = |(_, at, _): &mut (u128, LevelRef, [i32; 3])| *at == level;
    for (player, level, pos) in with(|state| state.blasts.extract_if(.., here).collect::<Vec<_>>()) {
        // another mod kept the block
        if data::lower(&*host, level, pos).is_some() {
            continue;
        }
        let Some(player) = host.player(player) else { continue };
        let settings = settings();
        // before the explosion, so that a totem of undying takes it away
        wither::start(host, player.uuid(), settings.wither_level, settings.wither_seconds);
        if settings.explosion_power > 0.0 {
            explode(host, level, middle(pos), player, settings.explosion_power);
        }
    }
}

/// The damage of an explosion at `way` blocks with nothing between (`ServerExplosion`'s formula).
pub fn damage(power: f32, way: f64) -> f32 {
    let wide = f64::from(power) * 2.0;
    let near = (1.0 - way / wide).max(0.0);
    ((near * near + near) / 2.0 * 7.0 * wide + 1.0) as f32
}

/// The explosion itself only sounds and pushes. The damage comes from the mod, as one blow: whatever stands between, the one
/// who broke the idol is hit.
fn explode(host: &mut dyn ServerHost, level: LevelRef, center: [f64; 3], player: PlayerRef, power: f32) {
    let how = ExplosionSettings {
        calculator: Some(ExplosionCalculator {
            damages_entities: false,
            ..Default::default()
        }),
        ..Default::default()
    };
    with(|state| state.victim = Some(player.entity().id()));
    let done = level.explode(host, None, center, power, false, ExplosionInteraction::None, how);
    with(|state| state.victim = None);
    if let Err(why) = done {
        log(host, ConsoleLevel::Warn, &format!("an idol did not explode: {why:?}"));
    }
    let feet = player.entity().position(&*host as &dyn Host).unwrap_or(center);
    let way = (0..3).map(|i| (feet[i] - center[i]).powi(2)).sum::<f64>().sqrt();
    let _ = player.entity().hurt(host, DAMAGE, damage(power, way), None, None);
}

/// `explosion_detonate`: an idol's explosion hurts nobody but the player who destroyed it.
pub fn detonate(event: &mut ExplosionDetonateEvent<'_>) {
    if let Some(victim) = with(|state| state.victim) {
        event.blocks.clear();
        event.entities.retain(|entity| entity.id() == victim);
    }
}
