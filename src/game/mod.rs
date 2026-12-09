//! The hooks' way to the rules.

pub mod bare;
pub mod blast;
pub mod block;
pub mod command;
pub mod creative;
pub mod data;
pub mod experience;
pub mod glow;
pub mod guard;
pub mod halves;
pub mod handler;
pub mod known;
pub mod land;
pub mod mode;
pub mod place;
pub mod pocket;
pub mod press;
pub mod row;
pub mod solid;
pub mod state;
pub mod swap;
pub mod text;
pub mod travel;
pub mod ui;
pub mod wild;
pub mod wither;

use crate::menu::{FUEL, LIST};
use crate::registry::{Kind, TOP};
use mod_api::{ITEMS, ItemResource, LevelRef, ModContainer, Registrar, ResourceHandler, ServerHost};

/// The block entity type of every idol (`craftorio_idols:idol`).
const BLOCK_ENTITY_TYPE: &str = "idol";

/// The part of every idol block and of its block entity.
pub struct IdolPart;

/// Declares the block entity type, the parts, the fuel slot and the item capability.
pub fn register(r: &mut dyn Registrar) {
    let _ = data::EMERALD.set(r.item_key("minecraft:emerald"));
    glow::register(r);
    let _ = travel::PORTAL.set(r.particle_key("minecraft:portal"));
    solid::register(r);
    pocket::register(r);
    swap::register(r);
    wild::register(r);
    let blocks = Kind::ALL.map(Kind::block);
    let kind = r.block_entity_type(BLOCK_ENTITY_TYPE).blocks(&blocks).build();
    r.block_entity_part(&kind, IdolPart)
        .expect("the idol type is a native type of this mod");
    r.menu_part(FUEL, block::IdolMenu);
    r.menu_part(LIST, block::ListMenu);
    let top = r.block_key(TOP);
    r.block_part(top, halves::TopPart);
    r.block_capability_before_game(&ITEMS, &top, |host, at, _, _| {
        handler::Handler::new(&*host, at.level, at.pos)
            .map(|handler| Box::new(handler) as Box<dyn ResourceHandler<ItemResource>>)
    });
    for kind in Kind::ALL {
        let id = kind.block();
        let block = r.block_key(id);
        r.block_container(&block, container(kind));
        // the emeralds drop from `pre_remove_side_effects`
        r.block_container_keeps_contents(&block);
        r.block_capability_before_game(&ITEMS, &block, |host, at, _, _| {
            handler::Handler::new(&*host, at.level, at.pos)
                .map(|handler| Box::new(handler) as Box<dyn ResourceHandler<ItemResource>>)
        });
        let item = r.item_key(id);
        r.item_part(item, place::IdolItem);
    }
}

/// The fuel slot, and the two of the swap: no face reaches them (hoppers use the item capability, `handler`). An admin
/// idol has no menu with slots.
pub fn container(kind: Kind) -> ModContainer {
    ModContainer {
        slots: 3,
        menu: (kind == Kind::Player).then(|| FUEL.to_owned()),
        ..Default::default()
    }
}

/// After a level's tick: the work for its idols. Only now can the mod write its blocks (the server has one level in
/// place at a time).
pub fn level_tick(host: &mut dyn ServerHost, level: LevelRef) {
    state::tell_config(host);
    blast::tick(host, level);
    ui::tick(host, level);
    swap::tick(host, level);
    ui::close_left(host, level);
    data::refresh_changed(host, level);
    travel::tick(host, level);
    pocket::level_tick(host, level);
}
