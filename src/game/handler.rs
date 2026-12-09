//! The item capability of an idol, for hoppers and other mods: emeralds go into the slot of the lower half, whichever
//! half they come to, and nothing comes out (design D4). In experience mode nothing goes in.

use super::data::{self, is_emerald};
use super::state::settings;
use crate::fuel::SLOT;
use mod_api::{Host, ItemResource, LevelRef, ResourceHandler, ServerHost, Transaction};

pub struct Handler {
    level: LevelRef,
    pos: [i32; 3],
}

impl Handler {
    pub fn new(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Handler> {
        let (kind, pos) = data::lower(host, level, pos)?;
        (!settings().free(kind)).then_some(Handler { level, pos })
    }

    /// What the slot holds.
    fn stack(&self, host: &dyn Host) -> Option<mod_api::ItemStack> {
        host.block_entity(self.level, self.pos)?
            .item_slot(host, 0)
            .ok()
            .flatten()
    }
}

impl ResourceHandler<ItemResource> for Handler {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        self.stack(&*host)
            .filter(|_| index == 0)
            .map(|stack| ItemResource::of(&stack))
    }

    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.stack(&*host)
            .filter(|_| index == 0)
            .map_or(0, |stack| stack.count())
    }

    fn capacity(&self, _host: &mut dyn ServerHost, index: usize, _resource: &ItemResource) -> u32 {
        if index == 0 { SLOT } else { 0 }
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> bool {
        let same = self.stack(&*host).is_none_or(|stack| resource.matches(&stack));
        index == 0 && same && is_emerald(resource.as_stack()) && settings().fuel.takes_emeralds()
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if !self.is_valid(host, index, resource) {
            return 0;
        }
        let Some(entity) = (&*host as &dyn Host).block_entity(self.level, self.pos) else {
            return 0;
        };
        let have = self.stack(&*host).map_or(0, |stack| stack.count());
        let put = amount.min(SLOT.saturating_sub(have));
        let mut stack = resource.as_stack().clone();
        if put == 0 || stack.set_count(have + put).is_err() {
            return 0;
        }
        if entity.set_item_slot(host, tx, 0, Some(stack)).is_err() {
            return 0;
        }
        super::state::with(|state| state.changed.insert((self.level, self.pos)));
        put
    }

    fn extract(&self, _: &mut dyn ServerHost, _: &Transaction, _: usize, _: &ItemResource, _: u32) -> u32 {
        0
    }
}
