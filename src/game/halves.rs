//! An idol's upper half: a block of its own with one state, only an outline. The lower half draws all of the idol and
//! keeps all that it has, so a look is a state of one block only (design D1).

use super::{block, creative, data};
use crate::registry::{Kind, TOP};
use crate::style::Style;
use mod_api::{
    BlockPos, BlockState, BlockUpdateFlags, CloneItemStackEvent, Direction, Host, InteractionResult, ItemStack,
    LevelHost, LevelRef, LevelTicksHost, OnDestroyedByPlayerEvent, ServerHost, UpdateShapeEvent, UseItemOnEvent,
    UseWithoutItemEvent,
};

pub fn air(level: &dyn LevelHost) -> Option<BlockState> {
    level.block_state_id("minecraft:air")
}

/// Whether the cell over `pos` is in the world and free for the upper half.
pub fn room(level: &dyn LevelHost, pos: BlockPos) -> bool {
    let above = [pos.x, pos.y + 1, pos.z];
    let state = level.block_state(above);
    let free = state.is_some_and(|state| level.block_in_tag(state.block(), "minecraft:replaceable") == Some(true));
    free && above[1] < level.min_y() + level.height()
}

/// Puts the upper half over the idol at `pos`.
pub fn place_top(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    if let Some(top) = (&*host as &dyn Host).block_state_id(TOP) {
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS;
        let _ = level.set_block(host, [pos[0], pos[1] + 1, pos[2]], top, flags);
    }
}

/// The part of the upper half.
pub struct TopPart;

#[mod_api::horizon_part]
impl mod_api::BlockPart for TopPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        block::use_item(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        block::click(host, event.click, false)
    }

    /// Without its lower half it goes.
    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let idol = level.state_block(event.neighbour).and_then(Kind::of_block);
        let alone = event.direction == Direction::Down && idol.is_none();
        alone.then(|| air(level)).flatten()
    }

    /// A player breaks the upper half. With the right tool the lower half follows and drops the idol; in creative, or
    /// with a wrong tool, it goes first and drops only its emeralds.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        if !event.will_harvest
            && let Some(level) = host.player(event.player).and_then(|player| player.level(&*host))
            && let Some((_, pos)) = data::lower(&*host, level, event.pos)
            && let Some(air) = (&*host as &dyn Host).block_state_id("minecraft:air")
        {
            let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::SUPPRESS_DROPS;
            let _ = level.set_block(host, pos, air, flags);
        }
        None
    }

    fn clone_item_stack(&self, host: &dyn Host, event: &mut CloneItemStackEvent<'_>) -> Option<ItemStack> {
        let level = host.level(event.dimension.key().id())?;
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let (kind, pos) = data::lower(host, level, pos)?;
        let style = level.block_property(host, pos, "style");
        let style = style.and_then(|style| Style::parse(&style)).unwrap_or_default();
        creative::item(host, kind, style)
    }
}
