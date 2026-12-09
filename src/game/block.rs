//! The part of the idol blocks and of their block entity: the clicks, the ground, the removal and the panel of the
//! menu.

use super::data::{self, is_emerald};
use super::state::{settings, with};
use super::{IdolPart, creative, glow, halves, known, mode, solid, swap, ui};
use crate::charge;
use crate::charging;
use crate::config::Mode;
use crate::menu::{self, Page};
use crate::registry::{Kind, TOP};
use crate::style::Style;
use crate::swap::IN;
use crate::taker::FUEL_SLOT;
use mod_api::{
    BlockClick, BlockEntityClientTickEvent, BlockEntityClientTicksEvent, BlockEntityOnLoadEvent,
    BlockEntityUpdateTagEvent, BlockState, ClientHost, CloneItemStackEvent, Compound, ContentsChangedEvent, Direction,
    Host, HostBlockStates, HostSide, InteractionResult, ItemStack, LevelHost, LevelRandomHost, LevelSide,
    LevelTicksHost, MenuContainer, MenuScreenEvent, MenuSlotRulesEvent, OnBlockStateChangeEvent,
    PreRemoveSideEffectsEvent, RotateEvent, Screen, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost,
    StateForPlacementEvent, Text, UpdateShapeEvent, UseItemOnEvent, UseWithoutItemEvent, WorldgenHost,
};

/// Whether a write took the idol away: its block changed. A new look or charge is a new state of the same block, and the
/// idol stays.
pub fn went<B: PartialEq>(old: B, new: B) -> bool {
    old != new
}

/// A right-click learns the idol; emeralds in the hand go into the slot (in emerald mode), and any other click opens
/// the menu.
pub fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>, hand: bool) -> Option<InteractionResult> {
    let player = host.player(click.player)?;
    let level = player.level(&*host)?;
    let mut placed = data::read(&*host, level, click.pos)?;
    let entry = placed.entry(host);
    placed.stock(host);
    known::learn(host, player, &entry);
    let settings = settings();
    if hand && !settings.free(placed.kind) && settings.fuel.takes_emeralds() {
        let living = host.living(player.entity())?;
        let held = living.hand_item(&*host, click.hand).filter(is_emerald)?;
        let mut fuel = placed.fuel;
        let put = fuel.fits(held.count());
        if put == 0 {
            return Some(InteractionResult::TryWithEmptyHand);
        }
        fuel.emeralds += put;
        if placed.write_fuel(host, fuel) && player.has_infinite_materials(&*host) != Some(true) {
            let _ = living.set_hand_item(host, click.hand, held.shrink(put));
        }
        return Some(InteractionResult::Success);
    }
    ui::open(click.player, level, placed.pos, Page::List);
    Some(InteractionResult::Success)
}

/// A right-click with an item: emeralds go in, a straw totem asks to bind (`idols-totems`), any other item acts as an
/// empty hand.
pub fn use_item(host: &mut dyn ServerHost, at: &BlockClick<'_>) -> Option<InteractionResult> {
    if let Some(result) = super::pocket::bind::click(host, at) {
        return Some(result);
    }
    if !at.stack.is_some_and(is_emerald) {
        return Some(InteractionResult::TryWithEmptyHand);
    }
    click(host, at, true)
}

#[mod_api::horizon_part]
impl mod_api::BlockPart for IdolPart {
    fn use_item_on(&self, host: &mut dyn ServerHost, event: &mut UseItemOnEvent<'_>) -> Option<InteractionResult> {
        use_item(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click, false)
    }

    /// Pick block gives an item with the same look, as the drop.
    fn clone_item_stack(&self, host: &dyn Host, event: &mut CloneItemStackEvent<'_>) -> Option<ItemStack> {
        let kind = Kind::of_block(event.block)?;
        let style = event
            .state
            .property(&host.block_states(), "style")
            .ok()?
            .and_then(Style::parse);
        creative::item(host, kind, style.unwrap_or_default())
    }

    /// The idol needs room for its upper half; the template turns its face to the player.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        (!halves::room(level, event.context.pos)).then_some(None)
    }

    /// Without its upper half the idol breaks.
    fn update_shape(&self, level: &mut dyn LevelTicksHost, event: &mut UpdateShapeEvent) -> Option<BlockState> {
        let top = level.state_block(event.neighbour) == Some(TOP);
        (event.direction == Direction::Up && !top)
            .then(|| halves::air(level))
            .flatten()
    }

    /// A template turns an idol: the game turns its face, and forgets the states that this mod added.
    fn rotate(&self, context: &dyn WorldgenHost, event: &mut RotateEvent<'_>) {
        let looks = Style::all().map(|style| ("style", style.name()));
        let charges = charge::STEPS.map(|step| ("charge", step));
        for (name, value) in looks.chain(charges) {
            let has = context.state_with_property(event.state, name, value) == Some(event.state);
            if let Some(turned) = context.state_with_property(*event.rotated, name, value).filter(|_| has) {
                *event.rotated = turned;
            }
        }
    }

    /// The idol goes, by any cause (a command skips the block entity's own hook): its entry leaves the registry.
    fn on_block_state_change(&self, level: LevelSide<'_>, event: &mut OnBlockStateChangeEvent) {
        if matches!(level, LevelSide::Server(_)) && went(event.old.block(), event.new.block()) {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            with(|state| state.unsaved |= state.registry.remove_at(event.dimension.key().id(), pos));
        }
    }

    /// Emeralds went in or out: the core follows after the level's tick.
    fn contents_changed(&self, _host: &mut dyn ServerHost, event: &mut ContentsChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        with(|state| state.changed.insert((event.level, pos)));
    }
}

#[mod_api::horizon_part]
impl mod_api::BlockEntityPart for IdolPart {
    /// Clients get the idol's id: they know by it whether the player learned the idol, and whether it is his own. They
    /// also get the server's fuel mode.
    fn block_entity_update_tag(&self, event: &mut BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
        let mut tag = Compound::new();
        tag.insert(data::ID.into(), event.entity.nbt.get(&data::ID.into())?.clone());
        mode::tag(&mut tag);
        Some(tag)
    }

    /// The core of an idol that comes with its chunk follows after the level's tick: an older version may have saved its
    /// charge on another scale.
    fn block_entity_on_load(&self, host: HostSide, event: &mut BlockEntityOnLoadEvent) {
        let HostSide::Server(host) = host else { return };
        if let (Some(level), Some(pos)) = (event.entity.level(host), event.entity.position(host)) {
            with(|state| state.changed.insert((level, pos)));
        }
    }

    /// The idol goes: its emeralds drop, or are lost with it. What lies in the slots of the swap is a player's.
    fn pre_remove_side_effects(&self, _: &mut dyn LevelRandomHost, event: &mut PreRemoveSideEffectsEvent<'_>) {
        let lost = solid::lost(event.state, event.pos, &event.entity.nbt);
        let kept = event.entity.items.iter().skip(usize::from(lost));
        event.drops.extend(kept.flatten().cloned());
    }

    fn block_entity_client_ticks(&self, _host: &dyn ClientHost, event: &mut BlockEntityClientTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_client_tick(&self, host: &mut dyn ClientHost, event: &mut BlockEntityClientTickEvent<'_>) {
        glow::tick(host, event);
    }

    fn screen(&self, _host: &dyn Host, _event: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(menu::fuel_layout(mode::current()).screen())
    }

    fn screen_draw(&self, _host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        menu::fuel_layout(mode::current()).draw_background(event.draw, event.origin);
        menu::draw_swap(event.draw, event.origin, swap::idol());
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        // an idol in the hand hides the slots enough
        let carried = host.screen_menu().and_then(|menu| menu.carried(host)).flatten();
        let closed = || (mode::current() == Mode::Experience).then_some(event.at);
        let hint = menu::swap_hint(event.at).or_else(|| closed().and_then(charging::slot_hint));
        let hint = hint.filter(|_| carried.is_none());
        let line = hint.map(|key| Text::translate(key, Vec::new()));
        event.lines.extend(line.and_then(|line| host.text_string(&line).ok()));
    }
}

/// The part of the menu: the fuel slot takes emeralds only (none in experience mode), the first slot of the swap an idol,
/// and the second nothing.
pub struct IdolMenu;

#[mod_api::horizon_part]
impl mod_api::MenuPart for IdolMenu {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        let fuel = event.slot as i32 == FUEL_SLOT && is_emerald(event.stack) && mode::current().takes_emeralds();
        let swap = event.container == MenuContainer::Main && event.slot as i32 == IN;
        if swap {
            event.max_stack = 1;
        }
        if event.container == MenuContainer::Main && !fuel && !(swap && swap::takes(event)) {
            event.may_place = false;
        }
    }
}

/// The part of the list's menu: the panel, with no slot a player can reach.
pub struct ListMenu;

#[mod_api::horizon_part]
impl mod_api::MenuPart for ListMenu {
    fn menu_screen(&self, _host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(menu::list_layout().screen())
    }
}
