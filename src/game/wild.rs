//! The structure type `craftorio_idols:wild_idol` and its one piece: an old altar with an idol.

use crate::registry::{Kind, TOP};
use crate::style::Style;
use crate::wild::altar::{Part, SIZE, blocks, front, hash, shapes};
use crate::wild::place::{Ground, around, spot};
use crate::wild::yard::{self, Fill};
use crate::world::{Group, group, groups};
use mod_api::{
    BlockKey, BlockMetadata, BlockState, BoundingBox, Compound, FoundStructure, GenerationContext, PieceBeardifier,
    PieceContext, Registrar, StateConstraint, StructureError, StructurePiece, StructureType, Tag, TerrainAdjustment,
};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// The spots that a chunk is searched at.
const TRIES: i32 = 8;
/// How deep the floor goes down to the ground, and how high an altar is.
const DEEP: i32 = 5;
const HIGH: i32 = 6;
/// Stones that fell off lie up to this far from the middle.
const FAR: i32 = 6;
const STONES: i32 = 4;

static KEYS: OnceLock<HashMap<String, BlockKey>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    // the blocks to clear are known by name, not by key: a block of a mod that is not there has no key
    let own = [Kind::Player.block(), TOP, "minecraft:air", "minecraft:water"].map(str::to_owned);
    let names = own.into_iter().chain(groups().flat_map(Group::blocks));
    let _ = KEYS.set(names.map(|name| (name.clone(), r.block_key(&name))).collect());
    r.register_structure_type("wild_idol", WildType);
}

/// The state `name[key=value,...]`.
fn state(metadata: &dyn BlockMetadata, text: &str) -> Option<BlockState> {
    let (name, rest) = text.trim_end_matches(']').split_once('[').unwrap_or((text, ""));
    let pairs = rest.split(',').filter_map(|pair| pair.split_once('='));
    let properties: Vec<StateConstraint> = pairs.map(|(key, value)| StateConstraint::new(key, value)).collect();
    BlockState::of(metadata, *KEYS.get()?.get(name)?, &properties).ok()
}

pub struct WildType;

#[derive(Clone, Debug, PartialEq)]
pub struct WildPiece {
    /// The cell over the ground in the middle.
    pub at: [i32; 3],
    pub seed: i64,
    pub shape: i32,
    pub turns: i32,
    pub group: String,
    pub look: String,
}

fn word(tag: &Compound, key: &str) -> Option<String> {
    match tag.get(&key.into()) {
        Some(Tag::String(text)) => text.to_string().ok(),
        _ => None,
    }
}

impl StructureType for WildType {
    fn find_generation_point(&self, context: &mut dyn GenerationContext) -> Option<FoundStructure> {
        let config = context.config();
        let Tag::Compound(config) = &*config else { return None };
        let group = group(&word(config, "group")?)?;
        let corner = context.chunk();
        let sea = context.sea_level();
        // no search for a place where the biome is another group's, at the heights of the group
        let [low, high] = group.biome_heights(context.min_y(), context.max_y());
        if !context.column_has_valid_biome(corner.x * 16 + 8, corner.z * 16 + 8, low, high) {
            return None;
        }
        for _ in 0..TRIES {
            let mut draw = |bound: i32| context.random().next_int_bound(bound);
            let at = [corner.x * 16 + draw(16), corner.z * 16 + draw(16)];
            let choice = draw(i32::MAX) as usize;
            let found = spot(
                group.ground(),
                group.depth(),
                at,
                sea,
                &mut |x, z| context.noise_column(x, z),
                &mut |n| choice % n,
            );
            let Some(y) = found else { continue };
            // in a cave, no biome of another group near: the basalt deltas grow columns into the next chunks
            let mut away = around(at, y).map(|[x, y, z]| context.column_has_valid_biome(x, z, y, y));
            if group.ground() == Ground::Cave && !away.all(|valid| valid) {
                continue;
            }
            let mut draw = |bound: usize| context.random().next_int_bound(bound as i32);
            let look = group.look(draw(i32::MAX as usize) as u32).name().to_owned();
            let piece = WildPiece {
                at: [at[0], y, at[1]],
                shape: draw(shapes() as usize),
                turns: draw(4),
                group: group.id.clone(),
                look,
                seed: context.random().next_long(),
            };
            return Some(FoundStructure {
                position: piece.at,
                pieces: vec![Arc::new(piece)],
            });
        }
        None
    }

    fn load_piece(&self, _: &dyn BlockMetadata, tag: &Compound) -> Result<Arc<dyn StructurePiece>, StructureError> {
        let piece = WildPiece::load(tag);
        piece
            .map(|piece| Arc::new(piece) as Arc<dyn StructurePiece>)
            .ok_or_else(|| StructureError("craftorio_idols: a saved altar that cannot be read".into()))
    }
}

impl WildPiece {
    pub fn load(tag: &Compound) -> Option<WildPiece> {
        let (Some(Tag::IntArray(numbers)), Some(Tag::Long(seed))) = (tag.get(&"at".into()), tag.get(&"seed".into()))
        else {
            return None;
        };
        let [x, y, z, shape, turns] = numbers.as_slice().try_into().ok()?;
        Some(WildPiece {
            at: [x, y, z],
            seed: *seed,
            shape,
            turns,
            group: word(tag, "group").filter(|id| group(id).is_some())?,
            look: word(tag, "look")?,
        })
    }

    /// The box round the middle: `half` to each side, from `low` to `high`.
    fn bounds(&self, half: i32, low: i32, high: i32) -> BoundingBox {
        let [x, y, z] = self.at;
        BoundingBox::new([x - half, y + low, z - half], [x + half, y + high, z + half])
    }

    fn pick(&self, group: &Group, part: Part, pos: [i32; 3]) -> String {
        match part {
            Part::Idol => format!(
                "{}[charge=c2,facing={},style={}]",
                Kind::Player.block(),
                front(self.turns),
                self.look
            ),
            Part::Top => TOP.to_owned(),
            Part::Lantern | Part::Hanging | Part::Torch => group.light(part).unwrap_or_default(),
            Part::Altar if let Some(block) = Style::parse(&self.look).and_then(|look| group.under(look)) => block,
            // the stone of the whole ruin follows the height of its floor
            _ => group.material(part, hash(self.seed, pos), self.at[1]),
        }
    }

    /// The blocks that the features grew in the yard go: columns of basalt, fungi, fire; trees, roots and plants of a
    /// swamp (`yard::fill`).
    fn clear_yard(&self, context: &mut dyn PieceContext, group: &Group, inside: &dyn Fn(i32, i32) -> bool) {
        let clear = group.clear();
        let metadata = context.metadata();
        let (Some(air), Some(water)) = (state(metadata, "minecraft:air"), state(metadata, "minecraft:water")) else {
            return;
        };
        if clear.is_empty() {
            return;
        }
        let [x0, y0, z0] = self.at;
        for [dx, up, dz] in yard::cells() {
            let pos = [x0 + dx, y0 + up, z0 + dz];
            if !inside(pos[0], pos[2]) {
                continue;
            }
            let Some(block) = context.block(pos) else { continue };
            let metadata = context.metadata();
            let Ok(name) = metadata.name(block.block()) else {
                continue;
            };
            let wet = block.property(metadata, "waterlogged").is_ok_and(|v| v == Some("true"));
            match yard::fill(&clear, name, wet, up) {
                Some(Fill::Air) => context.set_block(pos, air),
                Some(Fill::Water) => context.set_block(pos, water),
                None => continue,
            };
        }
    }

    /// Stones that fell off lie round the altar, each on its own ground.
    fn stones(&self, context: &mut dyn PieceContext, group: &Group, inside: &dyn Fn(i32, i32) -> bool) {
        for n in 0..STONES {
            let roll = hash(self.seed, [n, 77, n]);
            let side = (roll % (2 * FAR as u32 + 1)) as i32 - FAR;
            let edge = if roll >> 8 & 1 == 0 { FAR - 1 } else { 1 - FAR };
            let (x, z) = if roll >> 9 & 1 == 0 { (side, edge) } else { (edge, side) };
            let (x, z) = (self.at[0] + x, self.at[2] + z);
            if !inside(x, z) {
                continue;
            }
            let free = |context: &mut dyn PieceContext, y| context.block([x, y, z]).is_some_and(|s| context.is_air(s));
            let firm =
                |context: &mut dyn PieceContext, y| context.block([x, y, z]).is_some_and(|s| context.solid_render(s));
            let heights = (-2..=2).rev().map(|up| self.at[1] + up);
            let Some(y) = heights.into_iter().find(|y| free(context, *y) && firm(context, y - 1)) else {
                continue;
            };
            let part = if roll >> 10 & 1 == 0 { Part::Slab } else { Part::Floor };
            if let Some(stone) = state(context.metadata(), &group.material(part, roll, self.at[1])) {
                context.set_block([x, y, z], stone);
            }
        }
    }
}

impl StructurePiece for WildPiece {
    fn bounding_box(&self) -> BoundingBox {
        self.bounds(FAR, -DEEP - 1, HIGH)
    }

    fn beardifier(&self) -> Option<PieceBeardifier> {
        let bounds = self.bounds(SIZE / 2, -1, HIGH);
        Some(PieceBeardifier::new(bounds, TerrainAdjustment::BeardThin, 1))
    }

    fn post_process(&self, context: &mut dyn PieceContext) -> Result<(), StructureError> {
        let bad = |what: &str| StructureError(format!("craftorio_idols: no {what}"));
        let group = group(&self.group).ok_or_else(|| bad("such group"))?;
        let chunk = context.chunk_box();
        let inside =
            |x: i32, z: i32| (chunk.min[0]..=chunk.max[0]).contains(&x) && (chunk.min[2]..=chunk.max[2]).contains(&z);
        let air = state(context.metadata(), "minecraft:air").ok_or_else(|| bad("air"))?;
        self.clear_yard(context, group, &inside);
        let [x0, y0, z0] = self.at;
        let half = SIZE / 2;
        // grass, snow and low ground over the floor
        for (dx, dz) in (-half..=half).flat_map(|x| (-half..=half).map(move |z| (x, z))) {
            if dx.abs() + dz.abs() > half + 1 || !inside(x0 + dx, z0 + dz) {
                continue;
            }
            for y in y0..y0 + HIGH - 1 {
                context.set_block([x0 + dx, y, z0 + dz], air);
            }
        }
        for ([dx, dy, dz], part) in blocks(self.seed, self.shape, self.turns) {
            let pos = [x0 + dx, y0 + dy, z0 + dz];
            if !inside(pos[0], pos[2]) {
                continue;
            }
            let text = self.pick(group, part, pos);
            if text.is_empty() {
                continue; // a lantern where the group has none
            }
            let block = state(context.metadata(), &text).ok_or_else(|| bad(&text))?;
            context.set_block(pos, block);
            if part == Part::Floor {
                for y in (pos[1] - DEEP..pos[1]).rev() {
                    let below = [pos[0], y, pos[2]];
                    if context.block(below).is_none_or(|under| context.solid_render(under)) {
                        break;
                    }
                    context.set_block(below, block);
                }
            }
            if part == Part::Idol {
                let mut data = Compound::new();
                data.insert("id".into(), Tag::String(Kind::Player.block().into()));
                data.insert("World".into(), Tag::String("wild".into()));
                context.block_entity(pos, data);
            }
        }
        self.stones(context, group, &inside);
        Ok(())
    }

    fn add_additional_save_data(&self, tag: &mut Compound) {
        let [x, y, z] = self.at;
        tag.insert("at".into(), Tag::IntArray(vec![x, y, z, self.shape, self.turns]));
        tag.insert("seed".into(), Tag::Long(self.seed));
        tag.insert("group".into(), Tag::String(self.group.as_str().into()));
        tag.insert("look".into(), Tag::String(self.look.as_str().into()));
    }
}
