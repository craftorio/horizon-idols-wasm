//! A player places an idol: it has the look of its item, and it enters the registry (design D7).

use super::{data, halves, swap};
use crate::look;
use crate::name::Name;
use crate::registry::Kind;
use crate::style::Style;
use mod_api::{
    Flow, HostSide, InteractionResult, ItemStack, OnBlockPlacedByEvent, ServerHost, Tag, UseItemOnBlockEvent, UsePhase,
};

/// The part of the idols' items.
pub struct IdolItem;

#[mod_api::horizon_part]
impl mod_api::ItemPart for IdolItem {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(player) = event.placer else { return };
        let Some(level) = player.level(&*host) else { return };
        let style = look_of(event.stack);
        halves::place_top(host, level, event.pos);
        let Some(mut placed) = data::read(&*host, level, event.pos) else {
            return;
        };
        placed.set_property(host, "style", style.name());
        placed.style = style;
        let placer = (placed.kind == Kind::Player).then(|| player.uuid());
        let name = anvil_name(event.stack).unwrap_or_else(|| Name::of(placed.kind, style));
        placed.register(host, placer, name);
    }
}

/// A client shows a placed block at once, but without the look of its item: one saw a straw idol first. So it waits for the
/// server here. A click on a chest or a door still works.
pub fn wait(host: HostSide, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
    let idol = event.click.stack.filter(|stack| swap::is_idol(stack));
    let components = idol.and_then(|stack| stack.components()).map(|all| all.as_nbt());
    let here = matches!(host, HostSide::Client(_)) && matches!(event.phase, UsePhase::ItemAfterBlock);
    if !here || !look::shown_wrong(components) {
        return Flow::Continue;
    }
    event.cancelled = true;
    *event.cancellation_result = InteractionResult::Success;
    Flow::Cancel
}

/// The look that the item gives to an idol.
pub fn look_of(stack: &ItemStack) -> Style {
    look::style(stack.components().map(|all| all.as_nbt()))
}

/// The name that an anvil gave the item: a text component, saved as a string, or as a compound with `text`.
fn anvil_name(stack: &ItemStack) -> Option<Name> {
    let text = match stack.components()?.as_nbt().get(&"minecraft:custom_name".into())? {
        Tag::String(text) => text,
        Tag::Compound(component) => match component.get(&"text".into())? {
            Tag::String(text) => text,
            _ => return None,
        },
        _ => return None,
    };
    Name::typed(&text.to_string().ok()?)
}
