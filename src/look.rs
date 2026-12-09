//! The look of an idol. Idols are collectibles (the owner, 2026-12-04): players craft one look (`crafted` in `world.json`);
//! the others come from the world and from creative mode. An idol keeps its look for good: the item of a broken one carries
//! it in `minecraft:block_state`, with the name of the style. The crafted one needs no such mark. The loot tables write the
//! same components (`keeps_look` in `tools/idols.py`), so equal idols stack.

use crate::style::Style;
use crate::world::crafted;
use mod_api::{Compound, Tag};

/// The block state properties that are the look (also `LOOK` of `tools/idols.py`).
pub const PROPERTIES: [&str; 1] = ["style"];

const BLOCK_STATE: &str = "minecraft:block_state";
const ITEM_NAME: &str = "minecraft:item_name";

/// The name of the style that an item keeps.
fn mark(components: Option<&Compound>) -> Option<String> {
    let Tag::Compound(state) = components?.get(&BLOCK_STATE.into())? else {
        return None;
    };
    match state.get(&PROPERTIES[0].into())? {
        Tag::String(value) => value.to_string().ok(),
        _ => None,
    }
}

/// The style that an item keeps; the crafted idol's without a mark.
pub fn style(components: Option<&Compound>) -> Style {
    mark(components)
        .and_then(|name| Style::parse(&name))
        .unwrap_or_else(crafted)
}

/// Whether the block that a client shows before the server's answer would have another look than the item: the game does not
/// read `minecraft:block_state` then.
pub fn shown_wrong(components: Option<&Compound>) -> bool {
    mark(components).is_some()
}

/// The key of the item's name.
pub fn name_key(style: Style) -> String {
    format!("{}{}", crate::name::LOOK, style.name())
}

/// The components of an item with a look; none for the crafted idol.
pub fn components(style: Style) -> Compound {
    let mut out = Compound::new();
    if style == crafted() {
        return out;
    }
    let mut state = Compound::new();
    state.insert(PROPERTIES[0].into(), Tag::String(style.name().into()));
    out.insert(BLOCK_STATE.into(), Tag::Compound(state));
    let mut name = Compound::new();
    name.insert("translate".into(), Tag::String(name_key(style).as_str().into()));
    out.insert(ITEM_NAME.into(), Tag::Compound(name));
    out
}
