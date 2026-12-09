//! The wither of a player who destroyed an idol that was not his own. It must kill also through the best armour. But the game
//! lets a player be hurt only twice a second, whatever the level, and with some mods its wither stops at armour. So the mod
//! deals the blows itself, as often as the level says, and does not wait for the pause. The effect is the sign of it.
//!
//! With Knockout the last blow puts him down in place of killing him: he stays at 1 health, and his effects are gone. Then the
//! wither goes on at level I, which leaves time for a rescue, and it ends when somebody gets him up. Idols does not know
//! Knockout: it sees a player at exactly 1 health whose wither is gone. A totem does the same, but it heals him.

use super::state::with;
use mod_api::{ActiveEffect, EffectKey, Host, LivingRef, ServerHost};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curse {
    /// The ticks that are left.
    left: u32,
    /// The ticks between two blows of the wither.
    every: u32,
    down: bool,
}

/// The player in a tick.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub health: f32,
    /// He has the wither effect.
    pub withers: bool,
    /// He has regeneration.
    pub heals: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// A blow of the wither.
    Hurt,
    /// He went down: a weak wither for so many ticks.
    Weaken(u32),
    /// It is over: the time, milk, a totem, or somebody got him up.
    End,
    Wait,
}

impl Curse {
    /// The wither of `level`, from 1.
    pub fn new(level: u32, seconds: u32) -> Curse {
        Curse {
            left: seconds * 20,
            every: (40 >> (level - 1).min(5)).max(1),
            down: false,
        }
    }

    pub fn next(&mut self, now: Now) -> Next {
        self.left = self.left.saturating_sub(1);
        let low = (now.health - 1.0).abs() < 1e-3;
        if self.left == 0 || (self.down && !low) {
            return Next::End;
        }
        if self.down {
            return Next::Wait;
        }
        if !now.withers {
            self.down = low && !now.heals;
            return if self.down { Next::Weaken(self.left) } else { Next::End };
        }
        if self.left.is_multiple_of(self.every) {
            Next::Hurt
        } else {
            Next::Wait
        }
    }
}

fn wither(host: &dyn ServerHost) -> Option<EffectKey> {
    host.effect_key("minecraft:wither")
}

pub fn start(host: &mut dyn ServerHost, player: u128, level: u32, seconds: u32) {
    let Some((key, handle)) = wither(&*host).zip(host.player(player)) else {
        return;
    };
    if level == 0 || seconds == 0 {
        return;
    }
    let effect = ActiveEffect::new(key, (seconds * 20) as i32, level as i32 - 1, false, true, true);
    if LivingRef::new(handle.entity()).add_effect(host, &effect) {
        with(|state| state.curses.insert(player, Curse::new(level, seconds)));
    }
}

/// The end of a server tick.
pub fn tick(host: &mut dyn ServerHost) {
    let players: Vec<u128> = with(|state| state.curses.keys().copied().collect());
    for player in players {
        if one(host, player).is_none() {
            with(|state| state.curses.remove(&player));
        }
    }
}

/// None: the curse is over, or he died or left.
fn one(host: &mut dyn ServerHost, player: u128) -> Option<()> {
    let key = wither(&*host)?;
    let entity = host.player(player)?.entity();
    let living = LivingRef::new(entity);
    let has = |key| living.effect(&*host as &dyn Host, key).is_some();
    let now = Now {
        health: living.health(&*host as &dyn Host).filter(|health| *health > 0.0)?,
        withers: has(key),
        heals: host.effect_key("minecraft:regeneration").is_some_and(has),
    };
    match with(|state| state.curses.get_mut(&player).map(|curse| curse.next(now)))? {
        Next::Hurt => {
            let _ = entity.set_damage_cooldown_time(host, 0);
            let _ = entity.hurt(host, "minecraft:wither", 1.0, None, None);
        }
        Next::Weaken(ticks) => {
            living.add_effect(host, &ActiveEffect::new(key, ticks as i32, 0, false, true, true));
        }
        Next::End => {
            living.remove_effect(host, key);
            return None;
        }
        Next::Wait => {}
    }
    Some(())
}
