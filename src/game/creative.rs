//! The creative tab: the idol in every style. The tab's own file lists the crafted one.

use crate::look;
use crate::registry::Kind;
use crate::style::Style;
use crate::world::crafted;
use mod_api::{BuildCreativeModeTabContentsEvent, Host, Identifier, ItemStack};

const TAB: &str = "craftorio_idols:idols";

/// The item of an idol with a style. Only a player idol has styles.
pub fn item(host: &dyn Host, kind: Kind, style: Style) -> Option<ItemStack> {
    let id = Identifier::parse(kind.block()).ok()?;
    let mut stack = ItemStack::of(host.item_key(&id)?);
    if kind == Kind::Player {
        stack.apply_components(&look::components(style)).ok()?;
    }
    Some(stack)
}

/// What the tab shows after the crafted idol, which its own file lists: every other look, then the admin idols.
pub fn rest() -> Vec<(Kind, Style)> {
    let looks = Style::all().filter(|style| *style != crafted());
    let admin = [Kind::Global, Kind::Departure].map(|kind| (kind, Style::default()));
    looks.map(|style| (Kind::Player, style)).chain(admin).collect()
}

pub fn fill(host: &dyn Host, event: &mut BuildCreativeModeTabContentsEvent<'_>) {
    if event.tab == TAB {
        let rest = rest().into_iter().filter_map(|(kind, style)| item(host, kind, style));
        event.items.extend(rest);
    }
}
