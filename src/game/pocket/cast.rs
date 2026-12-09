//! The channel on the server (design D7 to D9): from the menu or by a held button; each tick its cancels, its bar,
//! particles and the view; at its end the jump, the payment, the cooldown. The mod never ends a use itself (task 1.1).

use super::super::state::{settings, with};
use super::super::{known, text, travel};
use super::fov::{CAST, Cast};
use super::{menu, stack};
use crate::cost::cost_from;
use crate::pocket::Kind;
use crate::pocket::channel::{self, Seen, Step, Why};
use crate::pocket::data::Held;
use crate::pocket::view::Page;
use crate::registry::{Idol, Kind as Idols};
use craftorio_ui::{BarColor, Hud, Label, server};
use mod_api::{Hand, Holder, LevelRef, ParticleOptions, PlayerRef, ServerHost, SoundSource, Text};

const HUD: &str = "channel";
const START: &str = "minecraft:block.portal.trigger";
const CANCEL: &str = "minecraft:block.fire.extinguish";
pub const CANCELLED: &str = "craftorio_idols.totem_cancelled";
pub const SHORT: &str = "craftorio_idols.totem_short";
pub const BOUND_GONE: &str = "craftorio_idols.totem_gone";

/// A cooldown set again `AGAIN` ticks after a jump to another dimension, for the rest of its time.
#[derive(Clone, Debug)]
pub struct Later {
    pub player: u128,
    pub at: u64,
    pub group: String,
    pub ticks: i32,
}

const AGAIN: u64 = 10;

/// A held button that is not a cast yet.
#[derive(Clone, Copy, Debug)]
pub struct Press {
    pub hand: Hand,
    pub start: u64,
}

/// A running channel.
#[derive(Clone, Debug)]
pub struct Channel {
    pub kind: Kind,
    pub target: u32,
    pub hand: Hand,
    /// The selected slot when it started from the main hand.
    pub slot: Option<usize>,
    pub start: u64,
    pub at: [f64; 3],
    pub level: LevelRef,
    /// By a held button: letting go cancels it.
    pub held: bool,
    pub hurt: bool,
    pub entity: u32,
    /// How hard the held totem shivers now (the item model's first float), 1 to 3.
    pub shiver: u8,
}

/// The shiver at `done` (0 to 1) of a channel: it grows toward the end.
pub fn shiver(done: f32) -> u8 {
    1 + (done.clamp(0.0, 1.0) * 3.0).min(2.0) as u8
}

fn now() -> u64 {
    with(|state| state.totems.ticks)
}

/// Whether the player has a press or a channel: his menu does not open, his totem is not rewritten.
pub fn busy(player: u128) -> bool {
    with(|state| state.totems.presses.contains_key(&player) || state.totems.channels.contains_key(&player))
}

/// The server's `use_item` of a totem that can cast: the press starts, a cast from its sixth tick.
pub fn pressed(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let _ = host;
    let press = Press { hand, start: now() };
    with(|state| state.totems.presses.insert(player.uuid(), press));
}

/// The button went up after `elapsed` ticks: a click opens the menu, a held channel is cancelled.
pub fn released(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let press = with(|state| state.totems.presses.remove(&uuid));
    if let Some(press) = press
        && channel::is_click(now().saturating_sub(press.start) as u32)
    {
        return menu::open(uuid, press.hand, Page::Main);
    }
    let held = with(|state| state.totems.channels.get(&uuid).is_some_and(|channel| channel.held));
    if held {
        cancel(host, player, Why::Released);
    }
}

/// A player was hit: his channel knows it at the next tick.
pub fn hurt(entity: u32) {
    with(|state| {
        for channel in state
            .totems
            .channels
            .values_mut()
            .filter(|channel| channel.entity == entity)
        {
            channel.hurt = true;
        }
    });
}

/// The idol that a totem may go to now; it tells the player why not.
fn target(host: &mut dyn ServerHost, player: PlayerRef, kind: Kind, id: u32, home: Option<u32>) -> Option<Idol> {
    let idol = with(|state| state.registry.get(id).cloned()).filter(|idol| travel::stands(&*host, idol));
    let Some(idol) = idol else {
        text::tell(host, player, if kind == Kind::Straw { BOUND_GONE } else { text::GONE });
        return None;
    };
    // the wither totem: an idol of the holder's list, or the totem's home (answer 2)
    let listed = match idol.kind {
        Idols::Player => {
            kind == Kind::Straw || home == Some(id) || known::read(host, player.uuid()).idols.contains(&id)
        }
        Idols::Global => true,
        Idols::Departure => false,
    };
    listed.then_some(idol)
}

/// Whether the way of a totem with `held` to its idol or home costs nothing from where the player stands.
pub fn free_way(host: &dyn ServerHost, player: PlayerRef, kind: Kind, held: Held) -> bool {
    stack::target(kind, held).is_some_and(|idol| price(host, player, kind, &idol) == Some(0))
}

/// The price from where the player stands, and whether the charge pays it.
fn price(host: &dyn ServerHost, player: PlayerRef, kind: Kind, idol: &Idol) -> Option<u32> {
    let start = menu::spot(host, player)?;
    Some(kind.price(cost_from(&settings(), &start, idol), &settings()))
}

/// Starts a channel to idol `id` with the totem in `hand`; `start` is the tick of the press.
fn begin(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, id: u32, held_button: bool, start: u64) {
    let uuid = player.uuid();
    let Some(now_held) = stack::in_hand(&*host, player, hand) else {
        return;
    };
    let Some(idol) = target(host, player, now_held.kind, id, now_held.held.home) else {
        return;
    };
    if price(&*host, player, now_held.kind, &idol).is_none_or(|price| price > now_held.held.charge) {
        // a stale "near" let the hold start: the stack forgets it now, not at the next second
        if now_held.held.near {
            let held = Held {
                near: false,
                ..now_held.held
            };
            stack::write(host, player, hand, held);
        }
        return text::tell(host, player, SHORT);
    }
    let (Some(at), Some(level)) = (player.entity().position(&*host), player.level(&*host)) else {
        return;
    };
    let slot = (hand == Hand::Main).then(|| player.selected_slot(&*host)).flatten();
    let channel = Channel {
        kind: now_held.kind,
        target: id,
        hand,
        slot,
        start,
        at,
        level,
        held: held_button,
        hurt: false,
        entity: player.entity().id(),
        shiver: 1,
    };
    let ticks = channel::ticks(&settings());
    let left = ticks.saturating_sub(now().saturating_sub(start) as u32).max(1);
    let label = Label::key_with("craftorio_idols.menu.totem_going", vec![idol.name.label()]);
    let done = 1.0 - left as f32 / ticks as f32;
    let hud = Hud::progress(label, done, 1.0 / ticks as f32, BarColor::Purple, left + 10);
    let _ = server::hud(host, uuid, crate::NAMESPACE, HUD, hud);
    let _ = CAST.set(
        host,
        Holder::Player(uuid),
        Cast {
            id: start as u32 | 1,
            ticks: left,
        },
    );
    let _ = level.play_sound(host, START, at, SoundSource::Players, 0.15, 1.2);
    stack::write_as(host, player, hand, now_held.held, 1);
    with(|state| state.totems.channels.insert(uuid, channel));
}

/// "Go home" or an idol of the wither totem's list.
pub fn from_menu(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, id: u32) {
    host.close_menu(player.uuid());
    begin(host, player, hand, id, false, now());
}

/// Ends a channel's bar, view and shiver.
fn clear(host: &mut dyn ServerHost, uuid: u128) {
    let channel = with(|state| state.totems.channels.remove(&uuid));
    if let (Some(channel), Some(player)) = (channel, host.player(uuid)) {
        match stack::in_hand(&*host, player, channel.hand) {
            Some(now) if now.kind == channel.kind => {
                stack::write(host, player, channel.hand, now.held);
            }
            _ => {
                if let Some(slot) = channel.slot {
                    stack::still_slot(host, player, slot);
                }
            }
        }
    }
    let _ = server::hud_remove(host, uuid, crate::NAMESPACE, HUD);
    let _ = CAST.set(host, Holder::Player(uuid), Cast::default());
}

/// A cancel costs nothing: no charge, no cooldown.
fn cancel(host: &mut dyn ServerHost, player: PlayerRef, why: Why) {
    clear(host, player.uuid());
    if why != Why::Gone {
        let _ = player.action_bar(host, Text::translate(CANCELLED, Vec::new()));
        let _ = player.play_sound(host, CANCEL, SoundSource::Players, 0.3, 1.0);
    }
}

/// The end of a channel: the checks anew, the payment, the jump, the cooldown, and the idol learned.
fn finish(host: &mut dyn ServerHost, player: PlayerRef, channel: &Channel) {
    clear(host, player.uuid());
    let Some(now_held) = stack::in_hand(&*host, player, channel.hand).filter(|now| now.kind == channel.kind) else {
        return;
    };
    let Some(idol) = target(host, player, channel.kind, channel.target, now_held.held.home) else {
        // a straw totem whose idol is gone is unbound; it keeps its charge
        let held = super::item::refreshed(channel.kind, now_held.held);
        stack::write(host, player, channel.hand, held);
        return;
    };
    let Some(price) = price(&*host, player, channel.kind, &idol).filter(|price| *price <= now_held.held.charge) else {
        return text::tell(host, player, SHORT);
    };
    let mut paid = now_held.held;
    paid.charge -= price;
    if !stack::write(host, player, channel.hand, paid) {
        return;
    }
    if !travel::jump(host, player, &idol) {
        stack::write(host, player, channel.hand, now_held.held);
        return;
    }
    let ticks = channel.kind.cooldown(&settings()) as i32;
    if ticks > 0 {
        let group = host.item_cooldown_group(&now_held.stack);
        let _ = player.set_item_cooldown(host, &group, ticks);
        if idol.dimension != channel.level.dimension_id() && ticks > AGAIN as i32 {
            let later = Later {
                player: player.uuid(),
                at: now() + AGAIN,
                group,
                ticks: ticks - AGAIN as i32,
            };
            with(|state| state.totems.later.push(later));
        }
    }
    known::learn(host, player, &idol);
}

/// The cooldowns whose time to be sent again has come.
fn again(host: &mut dyn ServerHost) {
    let ticks = now();
    let due: Vec<Later> = with(|state| {
        let (due, rest) = state.totems.later.drain(..).partition(|later| later.at <= ticks);
        state.totems.later = rest;
        due
    });
    for later in due {
        if let Some(player) = host.player(later.player) {
            let _ = player.set_item_cooldown(host, &later.group, later.ticks);
        }
    }
}

/// After a level's tick: the presses that became casts, and each channel's step.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    again(host);
    let presses: Vec<(u128, Press)> = with(|state| state.totems.presses.iter().map(|(k, v)| (*k, *v)).collect());
    let ticks = now();
    for (uuid, press) in presses {
        let Some(player) = host.player(uuid).filter(|player| player.level(&*host) == Some(level)) else {
            continue;
        };
        if !channel::is_click(ticks.saturating_sub(press.start) as u32) {
            with(|state| state.totems.presses.remove(&uuid));
            let Some(now_held) = stack::in_hand(&*host, player, press.hand) else {
                continue;
            };
            let target = match now_held.kind {
                Kind::Straw => now_held.held.bound,
                Kind::Wither => now_held.held.home,
            };
            if let Some(id) = target {
                begin(host, player, press.hand, id, true, press.start);
            }
        }
    }
    let channels: Vec<(u128, Channel)> = with(|state| {
        let here = state
            .totems
            .channels
            .iter()
            .filter(|(_, channel)| channel.level == level);
        here.map(|(uuid, channel)| (*uuid, channel.clone())).collect()
    });
    for (uuid, channel) in channels {
        let Some(player) = host.player(uuid) else {
            with(|state| state.totems.channels.remove(&uuid));
            continue;
        };
        match channel::step(seen(&*host, player, &channel, ticks), &settings()) {
            Step::Wait(done) => {
                particles(host, player, &channel, ticks);
                tremble(host, player, &channel, done);
            }
            Step::Jump => finish(host, player, &channel),
            Step::Cancel(why) => cancel(host, player, why),
        }
    }
}

/// What the server sees of a player in his channel.
fn seen(host: &dyn ServerHost, player: PlayerRef, channel: &Channel, ticks: u64) -> Seen {
    let at = player.entity().position(host);
    let alive = host
        .living(player.entity())
        .and_then(|living| living.health(host))
        .is_some_and(|health| health > 0.0);
    let slot = (channel.hand == Hand::Main)
        .then(|| player.selected_slot(host))
        .flatten();
    let in_hand =
        slot == channel.slot && stack::in_hand(host, player, channel.hand).is_some_and(|now| now.kind == channel.kind);
    Seen {
        elapsed: ticks.saturating_sub(channel.start) as u32,
        moved: at.map_or(f64::MAX, |at| {
            (0..3).map(|i| (at[i] - channel.at[i]).powi(2)).sum::<f64>().sqrt()
        }),
        hurt: channel.hurt,
        in_hand,
        here: alive && player.level(host) == Some(channel.level),
    }
}

/// The held totem shivers harder as the channel goes on: its stack is written when the step changes.
fn tremble(host: &mut dyn ServerHost, player: PlayerRef, channel: &Channel, done: f32) {
    let level = shiver(done);
    if level == channel.shiver {
        return;
    }
    let Some(now) = stack::in_hand(&*host, player, channel.hand) else {
        return;
    };
    if stack::write_as(host, player, channel.hand, now.held, level) {
        with(|state| {
            if let Some(open) = state.totems.channels.get_mut(&player.uuid()) {
                open.shiver = level;
            }
        });
    }
}

/// Each 10 ticks a few portal particles round the player.
fn particles(host: &mut dyn ServerHost, player: PlayerRef, channel: &Channel, ticks: u64) {
    if !ticks.saturating_sub(channel.start).is_multiple_of(10) {
        return;
    }
    let (Some(at), Some(portal)) = (player.entity().position(&*host), travel::PORTAL.get()) else {
        return;
    };
    let options = ParticleOptions::simple(*portal);
    let middle = [at[0], at[1] + 1.0, at[2]];
    channel
        .level
        .send_particles(host, &options, None, middle, [0.5, 0.8, 0.5], 0.3, 12);
}
