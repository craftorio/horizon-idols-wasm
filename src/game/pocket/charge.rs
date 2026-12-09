//! Charging a totem (design D4): emeralds from the inventory in emerald mode, levels by the idols' chooser in experience
//! mode, free in creative mode. What the player pays goes first; when the totem cannot be written, it comes back. The
//! charge never comes out (answer 6).

use super::super::data::is_emerald;
use super::super::experience::{player_of, set_experience};
use super::super::state::{settings, with};
use super::menu::{Session, redraw};
use super::stack;
use crate::experience::{self, Offer, Rate};
use crate::menu::Chosen;
use crate::pocket::view::{self, GEMS_GO, GEMS_SUM, Page};
use crate::points;
use crate::pour::{self, Ask, SLIDER, SUM, SUM_ENERGY};
use craftorio_ui::{Change, Event, Value, server};
use mod_api::{ItemStack, PlayerRef, ServerHost, SoundSource};

const SOUND: &str = "minecraft:entity.experience_orb.pickup";
const CHANGED: &str = "craftorio_idols.menu.pour_changed";
/// The inventory's slots that may hold emeralds: the main inventory and the off hand.
const SLOTS: [u32; 2] = [35, 40];

/// The emeralds in a player's inventory.
pub fn emeralds(host: &dyn ServerHost, player: PlayerRef) -> u32 {
    let slots = player.inventory_slots(host).unwrap_or_default();
    let mine = slots
        .iter()
        .filter(|(slot, stack)| (*slot <= SLOTS[0] || *slot == SLOTS[1]) && is_emerald(stack));
    mine.map(|(_, stack)| stack.count()).sum()
}

/// Takes `count` emeralds out of the inventory. False, with nothing taken, when he has fewer.
fn take(host: &mut dyn ServerHost, player: PlayerRef, count: u32) -> bool {
    if emeralds(&*host, player) < count {
        return false;
    }
    let mut left = count;
    for (slot, stack) in player.inventory_slots(&*host).unwrap_or_default() {
        if left == 0 {
            break;
        }
        if !(slot <= SLOTS[0] || slot == SLOTS[1]) || !is_emerald(&stack) {
            continue;
        }
        let out = stack.count().min(left);
        left -= out;
        let _ = player.set_inventory_slot(host, slot, stack.shrink(out));
    }
    true
}

fn give_back(host: &mut dyn ServerHost, player: PlayerRef, count: u32) {
    let emerald = super::super::data::EMERALD.get().copied();
    if let Some(stack) = emerald.and_then(|item| ItemStack::new(item, count)) {
        let _ = player.give_stack(host, stack);
    }
}

/// Adds `energy` to the totem in the session's hand, with the sound.
fn add(host: &mut dyn ServerHost, player: PlayerRef, session: &Session, energy: u32) -> bool {
    let Some(now) = stack::in_hand(&*host, player, session.hand).filter(|now| now.kind == session.kind) else {
        return false;
    };
    let mut held = now.held;
    held.charge = held.charge.saturating_add(energy).min(crate::pocket::most(&settings()));
    if !stack::write(host, player, session.hand, held) {
        return false;
    }
    let _ = player.play_sound(host, SOUND, SoundSource::Players, 0.3, 1.0);
    true
}

fn choose(uuid: u128, chosen: Chosen) {
    with(|state| {
        if let Some(open) = state.totems.sessions.get_mut(&uuid) {
            open.chosen = chosen;
        }
    });
}

/// The charge button of experience mode: in creative mode it fills the totem, else it opens the chooser.
pub fn button(host: &mut dyn ServerHost, player: PlayerRef, session: &Session) {
    let Some(now) = stack::in_hand(&*host, player, session.hand) else {
        return;
    };
    let creative = player.has_infinite_materials(&*host) == Some(true);
    let rate = Rate::of(&settings());
    match experience::button(player_of(&*host, player), now.held.charge, rate, creative) {
        Ok(Offer::Fill(energy)) => {
            add(host, player, session, energy);
            redraw(host, player.uuid(), Page::Main);
        }
        Ok(Offer::Levels(_)) => {
            choose(player.uuid(), Chosen { levels: 1, why: None });
            redraw(host, player.uuid(), Page::Charge);
        }
        Err(_) => {}
    }
}

/// A widget of a chooser. False when the event is not a chooser's.
pub fn used(host: &mut dyn ServerHost, player: PlayerRef, session: &Session, event: &Event) -> bool {
    let uuid = player.uuid();
    let token = session.token;
    if let Some(count) = view::gems_chosen(&event.node, session.most) {
        choose(
            uuid,
            Chosen {
                levels: count,
                why: None,
            },
        );
        let _ = server::set(
            host,
            uuid,
            token,
            GEMS_SUM,
            Change::Text(view::gems_sum(count, &settings())),
        );
        return true;
    }
    if event.node == GEMS_GO {
        gems(host, player, session);
        return true;
    }
    let value = match &event.value {
        Some(Value::Number(value)) => Some(*value),
        _ => None,
    };
    let Some(ask) = pour::ask(&event.node, value, session.chosen.levels, session.most) else {
        return false;
    };
    let levels = match ask {
        Ask::Confirm => {
            pour_levels(host, player, session);
            return true;
        }
        Ask::Levels(levels) => levels,
    };
    choose(uuid, Chosen { levels, why: None });
    let pour = experience::pour(player_of(&*host, player), levels, Rate::of(&settings()));
    let [first, second] = pour::sum(pour);
    if event.node != SLIDER {
        let _ = server::set(host, uuid, token, SLIDER, Change::Value(Value::Number(levels.into())));
    }
    let _ = server::set(host, uuid, token, SUM, Change::Text(first));
    let _ = server::set(host, uuid, token, SUM_ENERGY, Change::Text(second));
    true
}

/// The emerald chooser's confirm: the most is counted anew, the emeralds go first.
fn gems(host: &mut dyn ServerHost, player: PlayerRef, session: &Session) {
    let uuid = player.uuid();
    let Some(now) = stack::in_hand(&*host, player, session.hand) else {
        return;
    };
    let settings = settings();
    let creative = player.has_infinite_materials(&*host) == Some(true);
    let most = view::gems_most(now.held.charge, emeralds(&*host, player), &settings, creative);
    let count = session.chosen.levels.clamp(1, most.max(1));
    if most == 0 || (!creative && !take(host, player, count)) {
        choose(
            uuid,
            Chosen {
                levels: most,
                why: Some(CHANGED),
            },
        );
        return redraw(host, uuid, Page::Charge);
    }
    if !add(host, player, session, count * settings.emerald) && !creative {
        give_back(host, player, count);
    }
    redraw(host, uuid, Page::Main);
}

/// The levels chooser's confirm, as at an idol (`game::experience`).
fn pour_levels(host: &mut dyn ServerHost, player: PlayerRef, session: &Session) {
    let uuid = player.uuid();
    let Some(now) = stack::in_hand(&*host, player, session.hand) else {
        return;
    };
    let rate = Rate::of(&settings());
    let before = player_of(&*host, player);
    let most = experience::most(before, now.held.charge, rate);
    let levels = session.chosen.levels;
    if levels > most || most == 0 {
        choose(
            uuid,
            Chosen {
                levels: most,
                why: Some(CHANGED),
            },
        );
        return redraw(host, uuid, Page::Charge);
    }
    let Some(pour) = experience::pour(before, levels, rate) else {
        return;
    };
    let Some((after, bar)) = points::take(before.level, before.progress, pour.points) else {
        return;
    };
    if !set_experience(host, player, after, bar) {
        return;
    }
    if !add(host, player, session, pour.energy) {
        set_experience(
            host,
            player,
            before.level,
            points::in_bar(before.level, before.progress),
        );
        return;
    }
    redraw(host, uuid, Page::Main);
}
