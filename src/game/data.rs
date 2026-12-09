//! A placed idol on the server: its two cells, and the fuel and the registry id that its lower half keeps.

use super::state::{settings, with};
use crate::arrive::side;
use crate::charge;
use crate::fuel::Fuel;
use crate::name::Name;
use crate::registry::{Idol, Kind, TOP};
use crate::style::Style;
use crate::swap::OUT;
use crate::taker::Maker;
use crate::world::{EMERALDS, Place};
use mod_api::{
    BlockEntityRef, BlockState, BlockUpdateFlags, Compound, Host, HostBlockStates, HostTransaction, ItemKey, ItemStack,
    LevelRef, ServerHost, Tag,
};
use std::sync::OnceLock;

/// `minecraft:emerald`, found when the mod registers.
pub static EMERALD: OnceLock<ItemKey> = OnceLock::new();

/// The fields of the lower half's saved data: the energy left of burnt emeralds, the id in the registry, and the
/// placer's UUID as hex.
const REST: &str = "Rest";
pub const ID: &str = "Idol";
const PLACER: &str = "Placer";
/// Where the world has an idol that nobody placed, and whether it got its emeralds already.
const WORLD: &str = "World";
const STOCKED: &str = "Stocked";

/// An idol in the world. `pos` is its lower half.
pub struct Placed {
    pub level: LevelRef,
    pub pos: [i32; 3],
    pub kind: Kind,
    pub state: BlockState,
    pub style: Style,
    /// Where the face looks.
    pub front: &'static str,
    pub entity: BlockEntityRef,
    pub fuel: Fuel,
    pub id: Option<u32>,
    pub placer: Option<u128>,
    /// Set for an idol that nobody placed.
    pub world: Option<Place>,
    stocked: bool,
}

fn word(data: &Compound, key: &str) -> Option<String> {
    match data.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string().ok(),
        _ => None,
    }
}

/// Where the world has the idol with the saved `data`; none for an idol of a player or of an admin.
pub fn world(kind: Kind, data: &Compound) -> Option<Place> {
    let nobody = kind == Kind::Player && word(data, PLACER).is_none();
    nobody.then(|| Place::parse(&word(data, WORLD).unwrap_or_default()))
}

pub fn is_emerald(stack: &ItemStack) -> bool {
    EMERALD.get() == Some(&stack.item()) && stack.count() > 0
}

pub fn int(data: &Compound, key: &str) -> Option<u32> {
    match data.get(&key.into()) {
        Some(Tag::Int(n)) => u32::try_from(*n).ok(),
        _ => None,
    }
}

/// The kind of the idol at `pos` and its lower half's place, for either half.
pub fn lower(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<(Kind, [i32; 3])> {
    let block = |pos| level.block(host, pos).map(|block| block.id(host));
    let below = [pos[0], pos[1] - 1, pos[2]];
    let pos = if block(pos)? == TOP { below } else { pos };
    Some((Kind::of_block(&block(pos)?)?, pos))
}

/// The idol at `pos` (either half).
pub fn read(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Placed> {
    let (kind, pos) = lower(host, level, pos)?;
    let state = level.block_state(host, pos)?;
    let metadata = host.block_states();
    let property = |name: &str| state.property(&metadata, name).ok().flatten();
    let entity = host.block_entity(level, pos)?;
    let data = entity.data(host)?;
    let emeralds = entity
        .item_slot(host, 0)
        .ok()
        .flatten()
        .map_or(0, |stack| stack.count());
    let placer = word(&data, PLACER).and_then(|hex| u128::from_str_radix(&hex, 16).ok());
    Some(Placed {
        level,
        pos,
        kind,
        state,
        style: property("style").and_then(Style::parse).unwrap_or_default(),
        front: property("facing").and_then(side)?,
        entity,
        fuel: Fuel {
            emeralds,
            rest: int(&data, REST).unwrap_or(0),
        },
        id: int(&data, ID),
        placer,
        world: world(kind, &data),
        stocked: int(&data, STOCKED).is_some(),
    })
}

impl Placed {
    pub fn total(&self) -> u32 {
        self.fuel.total(settings().emerald)
    }

    /// Who the idol comes from.
    pub fn maker(&self) -> Maker {
        match self.placer {
            Some(player) => Maker::Player(player),
            None => Maker::World {
                locked: self.world.is_some_and(|place| settings().locked(place)),
            },
        }
    }

    /// The first use of an idol of the world: it gets its emeralds, once; in experience mode their energy.
    pub fn stock(&mut self, host: &mut dyn ServerHost) {
        if self.world.is_none() || self.stocked {
            return;
        }
        let mut data = Compound::new();
        data.insert(STOCKED.into(), Tag::Int(1));
        self.stocked = self.entity.merge_data(host, data).is_ok();
        if self.stocked {
            let settings = settings();
            self.fuel = self.fuel.stocked(settings.fuel, EMERALDS, settings.emerald);
            self.write_fuel(host, self.fuel);
        }
    }

    /// An operator puts the idol into the world.
    pub fn mark_world(&self, host: &mut dyn ServerHost) {
        let mut data = Compound::new();
        data.insert(WORLD.into(), Tag::String(Place::of_look(self.style).name().into()));
        let _ = self.entity.merge_data(host, data);
    }

    /// Writes the fuel. The step of the core follows after the level's tick.
    pub fn write_fuel(&self, host: &mut dyn ServerHost, fuel: Fuel) -> bool {
        let old = self.entity.item_slot(&*host, 0).ok().flatten();
        let stack = match (old, EMERALD.get()) {
            _ if fuel.emeralds == 0 => None,
            (Some(mut stack), _) => stack.set_count(fuel.emeralds).is_ok().then_some(stack),
            (None, Some(item)) => {
                let mut stack = ItemStack::of(*item);
                stack.set_count(fuel.emeralds).is_ok().then_some(stack)
            }
            (None, None) => return false,
        };
        let mut data = Compound::new();
        data.insert(REST.into(), Tag::Int(fuel.rest.min(i32::MAX as u32) as i32));
        let done = host
            .transaction(|host, tx| {
                self.entity.merge_data(host, data).map_err(drop)?;
                self.entity.set_item_slot(host, tx, 0, stack).map_err(drop)
            })
            .is_ok();
        with(|state| state.changed.insert((self.level, self.pos)));
        done
    }

    /// Gives the block entity all its slots, before its menu opens. The game keeps the list of items only as long as the
    /// last full slot, and shows a menu of that many slots; the player's client has all of them, so that each click
    /// would hit another slot than the one he sees.
    pub fn grow(&self, host: &mut dyn ServerHost) {
        let last = OUT as u32;
        if let (Ok(None), Some(item)) = (self.entity.item_slot(&*host, last), EMERALD.get()) {
            let _ = host.transaction(|host, tx| {
                self.entity
                    .set_item_slot(host, tx, last, Some(ItemStack::of(*item)))
                    .map_err(drop)?;
                self.entity.set_item_slot(host, tx, last, None).map_err(drop)
            });
        }
    }

    /// The idol's entry in the registry. An idol that has none (an old file, a copy of another idol) gets one.
    pub fn entry(&self, host: &mut dyn ServerHost) -> Idol {
        let dimension = self.level.dimension_id();
        let known = with(|state| {
            let entry = self.id.and_then(|id| state.registry.get(id));
            entry
                .filter(|entry| entry.pos == self.pos && entry.dimension == dimension)
                .cloned()
        });
        known.unwrap_or_else(|| self.register(host, self.placer, Name::of(self.kind, self.style)))
    }

    /// Adds the idol to the registry, and keeps its id and its placer in the block.
    pub fn register(&self, host: &mut dyn ServerHost, placer: Option<u128>, name: Name) -> Idol {
        let mut entry = Idol {
            id: 0,
            kind: self.kind,
            dimension: self.level.dimension_id().to_owned(),
            pos: self.pos,
            front: self.front.to_owned(),
            style: self.style,
            placer,
            name,
        };
        // the registry knows which names are free
        entry = with(|state| {
            state.unsaved = true;
            let id = state.registry.add(entry.clone());
            state.registry.get(id).cloned().unwrap_or(entry)
        });
        let mut data = Compound::new();
        data.insert(ID.into(), Tag::Int(entry.id as i32));
        if let Some(placer) = placer {
            data.insert(PLACER.into(), Tag::String(format!("{placer:032x}").as_str().into()));
        }
        let _ = self.entity.merge_data(host, data);
        entry
    }

    /// Changes a property of the idol in place: its block entity and its entry in the registry stay. Whether it is so now.
    pub fn set_property(&self, host: &mut dyn ServerHost, name: &str, value: &str) -> bool {
        let Ok(state) = self.state.with(&host.block_states(), name, value) else {
            return false;
        };
        if state == self.state {
            return true;
        }
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::SKIP_BLOCK_ENTITY_SIDE_EFFECTS;
        self.level.set_block(host, self.pos, state, flags).is_ok()
    }
}

/// After the level's tick: the core of each idol whose slot changed there shows its charge.
pub fn refresh_changed(host: &mut dyn ServerHost, level: LevelRef) {
    let changed = with(|state| state.changed.extract_if(|(at, _)| *at == level).collect::<Vec<_>>());
    for (level, pos) in changed {
        let Some(placed) = read(&*host, level, pos) else {
            continue;
        };
        // an idol of the world shows its emeralds before its first use
        let coming = if placed.world.is_some() && !placed.stocked {
            EMERALDS
        } else {
            0
        };
        let settings = settings();
        let step = if settings.free(placed.kind) {
            charge::FULL
        } else {
            charge::step(placed.total() + coming * settings.emerald, settings.emerald)
        };
        placed.set_property(host, "charge", step);
        super::ui::refresh(host, &placed);
    }
}
