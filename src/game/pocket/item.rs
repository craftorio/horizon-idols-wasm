//! The part of the two totem items: a right-click opens the menu, a held button casts (design D7), and the tooltip of
//! the held totem follows its idol (design D3).

use super::{cast, menu, stack};
use crate::pocket::Kind;
use crate::pocket::data::{self, Held};
use crate::pocket::view::Page;
use mod_api::{
    HostSide, InteractionResult, InventoryTickEvent, ItemStack, ServerHost, ShouldCauseReequipAnimationEvent,
    UseDurationEvent, UseItemEvent,
};

pub struct PocketItem;

/// The ticks of a held use: long, as a bow; the channel is the server's own state.
const USE: i32 = 72000;

/// Whether a stack can cast by holding: from the stack alone, as `use_duration` asks with no player.
pub fn can_hold(kind: Kind, held: Held) -> bool {
    let target = match kind {
        Kind::Straw => held.bound,
        Kind::Wither => held.home,
    };
    target.is_some() && (held.charge > 0 || held.near)
}

fn holdable(host: &dyn mod_api::Host, stack: &ItemStack) -> bool {
    let held = data::read(stack.components().map(|all| all.as_nbt()));
    stack::kind_of(host, stack).is_some_and(|kind| can_hold(kind, held))
}

#[mod_api::horizon_part]
impl mod_api::ItemPart for PocketItem {
    fn use_duration(&self, host: &dyn mod_api::Host, event: &mut UseDurationEvent<'_>) {
        event.duration = if holdable(host, event.stack) { USE } else { 0 };
    }

    /// A totem that can cast starts a use (the game's own, as its duration is over 0); any other opens its menu.
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let hold = match &host {
            HostSide::Server(host) => holdable(&**host, event.stack),
            HostSide::Client(host) => holdable(&**host, event.stack),
        };
        if let HostSide::Server(host) = host {
            let player = host.player(event.player)?;
            if hold {
                cast::pressed(host, player, event.hand);
            } else {
                menu::open(event.player, event.hand, Page::Main);
            }
        }
        if hold { None } else { Some(InteractionResult::Consume) }
    }

    /// Once a second, the held totem: a straw totem whose idol is gone is unbound (it keeps its charge, and the action
    /// bar says so), the tooltip follows a rename, and the stack says whether its way is free from here (`near`).
    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let second = super::super::state::with(|state| state.totems.ticks % 20 == 0);
        if !event.selected || !second {
            return;
        }
        let Some(player) = host.players().acting_player() else {
            return;
        };
        if cast::busy(player.uuid()) {
            return;
        }
        let Some(now) = stack::read(&*host, event.stack) else {
            return;
        };
        let mut held = refreshed(now.kind, now.held);
        held.near = cast::free_way(&*host, player, now.kind, held);
        if let Some(stack) = stack::made(now.kind, &now.stack, held)
            && let Some(living) = host.living(player.entity())
            && living
                .set_hand_item(host, mod_api::Hand::Main, Some(stack))
                .is_ok_and(|done| done)
            && now.kind == Kind::Straw
            && now.held.bound.is_some()
            && held.bound.is_none()
        {
            // the spec: the holder reads that the totem's idol is gone
            super::super::text::tell(host, player, cast::BOUND_GONE);
        }
    }

    /// A new tooltip or charge is no new item: the hand does not bob.
    fn should_cause_reequip_animation(
        &self,
        _host: &dyn mod_api::ClientHost,
        event: &mut ShouldCauseReequipAnimationEvent<'_>,
    ) {
        if event.old.is_some_and(|old| old.same_item(event.stack)) {
            event.reequip = event.slot_changed;
        }
    }
}

/// A totem's state without an idol that is gone: the straw totem is unbound, the wither totem has no home.
pub fn refreshed(kind: Kind, mut held: Held) -> Held {
    if stack::target(kind, held).is_none() {
        held.bound = None;
        held.home = None;
    }
    held
}

/// `living_entity_use_item_stop` on the server: the button went up before the use ran out.
pub fn stopped(host: &mut dyn ServerHost, event: &mod_api::LivingEntityUseItemStopEvent<'_>) {
    if stack::kind_of(&*host, event.stack).is_none() {
        return;
    }
    let entity = event.entity.and_then(|id| host.entity(id as u32));
    let by_entity = entity.and_then(|entity| entity.uuid(host));
    let player = by_entity
        .and_then(|uuid| host.player(uuid))
        .or_else(|| host.players().acting_player());
    if let Some(player) = player {
        cast::released(host, player);
    }
}
