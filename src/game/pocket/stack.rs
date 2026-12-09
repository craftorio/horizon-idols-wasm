//! A totem in a player's hand: read, and written back with its look and tooltip (design D1).

use super::super::state::with;
use crate::pocket::Kind;
use crate::pocket::data::{self, Held};
use crate::pocket::lore;
use crate::registry::Idol;
use mod_api::{Hand, ItemStack, PlayerRef, ServerHost};

/// A totem that a player holds.
#[derive(Clone, Debug)]
pub struct InHand {
    pub kind: Kind,
    pub stack: ItemStack,
    pub held: Held,
}

/// The kind of a stack, when it is a totem.
pub fn kind_of(host: &dyn mod_api::Host, stack: &ItemStack) -> Option<Kind> {
    Kind::of_item(&stack.item().id(host))
}

/// What a stack keeps, when it is a totem.
pub fn read(host: &dyn mod_api::Host, stack: &ItemStack) -> Option<InHand> {
    let kind = kind_of(host, stack)?;
    let held = data::read(stack.components().map(|all| all.as_nbt()));
    Some(InHand {
        kind,
        stack: stack.clone(),
        held,
    })
}

/// The totem in a player's hand.
pub fn in_hand(host: &dyn ServerHost, player: PlayerRef, hand: Hand) -> Option<InHand> {
    let living = host.living(player.entity())?;
    read(host, &living.hand_item(host, hand)?)
}

/// The idol that a totem leads to: the straw totem's, the wither totem's home.
pub fn target(kind: Kind, held: Held) -> Option<Idol> {
    let id = match kind {
        Kind::Straw => held.bound,
        Kind::Wither => held.home,
    }?;
    with(|state| state.registry.get(id).cloned())
}

/// The stack with `held`, its look and its tooltip, still.
pub fn made(kind: Kind, stack: &ItemStack, held: Held) -> Option<ItemStack> {
    made_as(kind, stack, held, 0)
}

/// The stack with `held`, its look, its tooltip and its shiver (0 is still).
pub fn made_as(kind: Kind, stack: &ItemStack, held: Held, shiver: u8) -> Option<ItemStack> {
    let idol = target(kind, held);
    let look = match kind {
        Kind::Straw => idol.as_ref().map(|idol| idol.kind.icon(idol.style)),
        Kind::Wither => None,
    };
    let lines = lore::lines(kind, held, idol.as_ref().map(|idol| &idol.name));
    let components = stack.components().map(|all| all.as_nbt());
    let patch = data::patch(components, held, look, shiver, lines);
    if data::same(components, &patch) {
        return None;
    }
    let mut out = stack.clone();
    out.apply_components(&patch).ok()?;
    Some(out)
}

/// Writes `held` into the totem in the player's hand, still. False when the hand holds no such totem any more.
pub fn write(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, held: Held) -> bool {
    write_as(host, player, hand, held, 0)
}

/// Writes `held` and the shiver `shiver` into the totem in the player's hand.
pub fn write_as(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, held: Held, shiver: u8) -> bool {
    let Some(now) = in_hand(&*host, player, hand) else {
        return false;
    };
    let Some(stack) = made_as(now.kind, &now.stack, held, shiver) else {
        return true;
    };
    host.living(player.entity())
        .is_some_and(|living| living.set_hand_item(host, hand, Some(stack)).is_ok_and(|done| done))
}

/// Stills a totem that left the hand during its channel: the slot it was in, if it is still there.
pub fn still_slot(host: &mut dyn ServerHost, player: PlayerRef, slot: usize) {
    let slots = player.inventory_slots(&*host).unwrap_or_default();
    let Some((_, stack)) = slots.into_iter().find(|(at, _)| *at as usize == slot) else {
        return;
    };
    let Some(now) = read(&*host, &stack) else { return };
    if let Some(still) = made(now.kind, &now.stack, now.held) {
        let _ = player.set_inventory_slot(host, slot as u32, Some(still));
    }
}
