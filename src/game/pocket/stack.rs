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

/// The stack with `held`, its look and its tooltip.
pub fn made(kind: Kind, stack: &ItemStack, held: Held) -> Option<ItemStack> {
    let idol = target(kind, held);
    let look = match kind {
        Kind::Straw => idol.as_ref().map(|idol| idol.kind.icon(idol.style)),
        Kind::Wither => None,
    };
    let lines = lore::lines(kind, held, idol.as_ref().map(|idol| &idol.name));
    let components = stack.components().map(|all| all.as_nbt());
    let patch = data::patch(components, held, look, lines);
    if data::same(components, &patch) {
        return None;
    }
    let mut out = stack.clone();
    out.apply_components(&patch).ok()?;
    Some(out)
}

/// Writes `held` into the totem in the player's hand. False when the hand holds no such totem any more.
pub fn write(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, held: Held) -> bool {
    let Some(now) = in_hand(&*host, player, hand) else {
        return false;
    };
    let Some(stack) = made(now.kind, &now.stack, held) else {
        return true;
    };
    host.living(player.entity())
        .is_some_and(|living| living.set_hand_item(host, hand, Some(stack)).is_ok_and(|done| done))
}
