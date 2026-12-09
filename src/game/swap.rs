//! The swap of an idol (`crate::swap`). The game's own clicks move the idols in and out of the two slots. The swap runs
//! after the level's tick, because only then can the mod write the block. It never writes the cursor: the game does not
//! send a changed cursor to the player, so he would still see the idol that he gave.

use super::data::{self, Placed};
use super::state::{settings, with};
use super::ui::{self, Session};
use super::{creative, place, text};
use crate::registry::Kind;
use crate::style::Style;
use crate::swap::{IN, OUT, Price, Touch, price, touch};
use mod_api::{
    ContainerClickEvent, Host, HostTransaction, ItemKey, ItemStack, LevelRef, MenuContainer, MenuSlotRulesEvent,
    PlayerRef, Registrar, ServerHost, SoundSource,
};
use std::sync::OnceLock;

/// The item of a player idol, the only one that goes in.
static IDOL: OnceLock<ItemKey> = OnceLock::new();
const SOUND: &str = "minecraft:block.stone.place";

pub fn register(r: &mut dyn Registrar) {
    let _ = IDOL.set(r.item_key(Kind::Player.block()));
}

pub fn idol() -> Option<ItemKey> {
    IDOL.get().copied()
}

pub fn is_idol(stack: &ItemStack) -> bool {
    idol() == Some(stack.item()) && stack.count() > 0
}

/// What a swap costs the player now.
pub fn price_of(host: &dyn ServerHost, player: PlayerRef) -> Option<Price> {
    let level = player.experience(host).map_or(0, |experience| experience.level);
    let creative = player.has_infinite_materials(host) == Some(true);
    price(settings().swap_levels, level, creative)
}

/// Why a player cannot swap: the idol is not his, or the price is too high.
pub fn refusal(take: bool, price: Option<Price>) -> Option<&'static str> {
    match price {
        _ if !take => Some(text::NOT_SWAPPER),
        Some(price) if !price.enough => Some(text::NO_LEVELS),
        _ => None,
    }
}

/// Why this player cannot give an idol with `look` for `placed`. An admin idol is nobody's to change.
fn refused(
    host: &dyn ServerHost,
    player: PlayerRef,
    placed: &Placed,
    take: bool,
    look: Option<Style>,
) -> Option<&'static str> {
    if placed.kind != Kind::Player {
        return Some(text::NOT_SWAPPER);
    }
    refusal(take, price_of(host, player)).or((look == Some(placed.style)).then_some(text::SAME_LOOK))
}

fn stack(host: &dyn Host, placed: &Placed, slot: i32) -> Option<ItemStack> {
    let stack = placed.entity.item_slot(host, slot as u32).ok().flatten();
    stack.filter(|stack| stack.count() > 0)
}

/// Whether the game may put `event.stack` into the first slot, when it asks about that slot. One idol, while both slots are
/// empty; on the server only for the player whose click it is (`click`), so that a drag, which tells no mod of its player,
/// puts nothing in.
pub fn takes(event: &MenuSlotRulesEvent<'_>) -> bool {
    let empty = |slot| event.context.slot(MenuContainer::Main, slot as usize).is_none();
    let his = event.context.player.is_none_or(|player| {
        with(|state| {
            let Some(open) = state.sessions.get(&player) else {
                return true; // a client
            };
            state.swappers.get(&(open.level, open.pos)) == Some(&player)
        })
    });
    is_idol(event.stack) && empty(IN) && empty(OUT) && his
}

/// A click in the fuel view. Whether it must not happen.
pub fn click(host: &mut dyn ServerHost, event: &ContainerClickEvent<'_>, session: &Session) -> bool {
    let look = |stack: Option<&ItemStack>| stack.filter(|stack| is_idol(stack)).map(place::look_of);
    let Some(touched) = touch(event.slot, event.mode, look(event.carried), look(event.clicked)) else {
        return false;
    };
    let at = (session.level, session.pos);
    let Some((player, placed)) = host.player(event.player).zip(data::read(&*host, at.0, at.1)) else {
        return true;
    };
    let empty = [IN, OUT].iter().all(|slot| stack(&*host, &placed, *slot).is_none());
    if !empty {
        let owner = with(|state| state.swappers.get(&at).copied());
        return !session.take || owner.is_some_and(|owner| owner != event.player);
    }
    let Touch::Puts(look) = touched else { return false };
    if let Some(why) = refused(&*host, player, &placed, session.take, look) {
        ui::say(host, event.player, why);
        return true;
    }
    with(|state| state.swappers.insert(at, event.player));
    false
}

/// After the level's tick: the idols there with something in the two slots.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let swappers: Vec<_> = with(|state| {
        let here = state.swappers.iter().filter(|(at, _)| at.0 == level);
        here.map(|(at, player)| (*at, *player)).collect()
    });
    for (at, player) in swappers {
        let Some(placed) = data::read(&*host, at.0, at.1) else {
            continue;
        };
        if !ui::has_open(&*host, player, at) {
            give_back(host, player, &placed);
        } else if let Some(given) = stack(&*host, &placed, IN)
            && let Err(why) = swap(host, player, &placed, place::look_of(&given))
        {
            give_back(host, player, &placed);
            ui::say(host, player, why);
        }
    }
}

fn swap(host: &mut dyn ServerHost, uuid: u128, placed: &Placed, look: Style) -> Result<(), &'static str> {
    let session = with(|state| state.sessions.get(&uuid).cloned());
    let (player, session) = host.player(uuid).zip(session).ok_or(text::GONE)?;
    if let Some(why) = refused(&*host, player, placed, session.take, Some(look)) {
        return Err(why);
    }
    let levels = price_of(&*host, player).map_or(0, |price| price.levels as i32);
    let old = creative::item(&*host as &dyn Host, Kind::Player, placed.style).ok_or(text::GONE)?;
    let entry = placed.entry(host);
    // a transaction undoes the items only: the levels and the block come last, and the levels come back if the block stays
    let done = host.transaction(|host, tx| {
        let mut set = |slot: i32, stack| placed.entity.set_item_slot(host, tx, slot as u32, stack).map_err(drop);
        set(IN, None)?;
        set(OUT, Some(old))?;
        if levels > 0 && !player.give_levels(host, -levels) {
            return Err(());
        }
        if placed.set_property(host, "style", look.name()) {
            return Ok(());
        }
        let _ = player.give_levels(host, levels);
        Err(())
    });
    done.map_err(|()| text::GONE)?;
    with(|state| state.unsaved |= state.registry.set_look(entry.id, look));
    let middle = placed.pos.map(|at| f64::from(at) + 0.5);
    let _ = placed
        .level
        .play_sound(host, SOUND, middle, SoundSource::Blocks, 1.0, 0.8);
    ui::redraw(host, player);
    Ok(())
}

/// The player closed the menu: what he left in the two slots is his.
pub fn closed(host: &mut dyn ServerHost, player: u128, session: &Session) {
    let at = (session.level, session.pos);
    let owner = with(|state| state.swappers.get(&at).copied());
    // nobody's: the server stopped while a player had the menu open
    if !session.take || owner.is_some_and(|owner| owner != player) {
        return;
    }
    if let Some(placed) = data::read(&*host, at.0, at.1) {
        give_back(host, player, &placed);
    }
}

/// What lies in the two slots goes to the player, or to the ground at his feet. A player who is dead or in
/// another level gets it after a later tick.
fn give_back(host: &mut dyn ServerHost, uuid: u128, placed: &Placed) {
    let at = (placed.level, placed.pos);
    let Some(player) = host.player(uuid) else { return };
    for slot in [IN, OUT] {
        let Some(stack) = stack(&*host, placed, slot) else {
            continue;
        };
        let done = host.transaction(|host, tx| {
            placed.entity.set_item_slot(host, tx, slot as u32, None).map_err(drop)?;
            player.give_stack(host, stack).map_err(drop)
        });
        if done.is_err() {
            with(|state| state.swappers.insert(at, uuid));
            return;
        }
    }
    with(|state| state.swappers.remove(&at));
}
