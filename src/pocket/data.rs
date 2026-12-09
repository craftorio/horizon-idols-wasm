//! What a totem's stack keeps (design D1): its charge, the straw totem's idol and the wither totem's home, in
//! `minecraft:custom_data` under the mod's key; and the look of the bound idol in `minecraft:custom_model_data`.

use mod_api::{Compound, Tag};

pub const CUSTOM_DATA: &str = "minecraft:custom_data";
pub const MODEL: &str = "minecraft:custom_model_data";
/// Vanilla's glint of an enchanted item: a charged totem shows it.
pub const GLINT: &str = "minecraft:enchantment_glint_override";
pub const LORE: &str = "minecraft:lore";
const KEY: &str = crate::NAMESPACE;
const CHARGE: &str = "charge";
const BOUND: &str = "bound";
const HOME: &str = "home";
const NEAR: &str = "near";

/// A totem's state. A missing or wrong key reads as none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    /// Energy, in the idols' unit.
    pub charge: u32,
    /// The straw totem's idol, by its registry id.
    pub bound: Option<u32>,
    /// The wither totem's home, by its registry id.
    pub home: Option<u32>,
    /// The way to the idol or home is free from where the holder stood at the last check (`free_distance`): the
    /// server writes it once a second, so that an empty totem can start by holding (`can_hold` sees the stack only).
    pub near: bool,
}

fn int(data: &Compound, key: &str) -> Option<u32> {
    match data.get(&key.into())? {
        Tag::Int(n) => u32::try_from(*n).ok(),
        Tag::Long(n) => u32::try_from(*n).ok(),
        _ => None,
    }
}

/// The state that a stack's components keep.
pub fn read(components: Option<&Compound>) -> Held {
    let Some(Tag::Compound(custom)) = components.and_then(|all| all.get(&CUSTOM_DATA.into())) else {
        return Held::default();
    };
    let Some(Tag::Compound(ours)) = custom.get(&KEY.into()) else {
        return Held::default();
    };
    Held {
        charge: int(ours, CHARGE).unwrap_or(0),
        bound: int(ours, BOUND),
        home: int(ours, HOME),
        near: int(ours, NEAR) == Some(1),
    }
}

/// The components to apply to a stack with `components` so that it keeps `held`, shows `look` (none: the unbound or
/// wither model), shivers at `shiver` (0 is still; 1 to 3 during a channel, the item model's first float) and has
/// the lore `lore`. A charged totem glints. Other keys of `minecraft:custom_data` stay.
pub fn patch(components: Option<&Compound>, held: Held, look: Option<&str>, shiver: u8, lore: Vec<Tag>) -> Compound {
    let mut custom = match components.and_then(|all| all.get(&CUSTOM_DATA.into())) {
        Some(Tag::Compound(custom)) => custom.clone(),
        _ => Compound::new(),
    };
    let mut ours = Compound::new();
    ours.insert(CHARGE.into(), Tag::Int(held.charge.min(i32::MAX as u32) as i32));
    for (key, id) in [(BOUND, held.bound), (HOME, held.home)] {
        if let Some(id) = id {
            ours.insert(key.into(), Tag::Int(id as i32));
        }
    }
    if held.near {
        ours.insert(NEAR.into(), Tag::Int(1));
    }
    custom.insert(KEY.into(), Tag::Compound(ours));
    let mut out = Compound::new();
    out.insert(CUSTOM_DATA.into(), Tag::Compound(custom));
    if look.is_none() && shiver == 0 {
        out.insert(format!("!{MODEL}").as_str().into(), Tag::Compound(Compound::new()));
    } else {
        let mut model = Compound::new();
        if let Some(look) = look {
            model.insert("strings".into(), Tag::List(vec![Tag::String(look.into())]));
        }
        if shiver > 0 {
            model.insert(
                "floats".into(),
                Tag::List(vec![Tag::Float(f32::from(shiver).to_bits())]),
            );
        }
        out.insert(MODEL.into(), Tag::Compound(model));
    }
    if held.charge > 0 {
        out.insert(GLINT.into(), Tag::Byte(1));
    } else {
        out.insert(format!("!{GLINT}").as_str().into(), Tag::Compound(Compound::new()));
    }
    out.insert(LORE.into(), Tag::List(lore));
    out
}

/// Whether `components` already keep what `patch` would write: then the stack is not written again.
pub fn same(components: Option<&Compound>, patch: &Compound) -> bool {
    patch.iter().all(|(key, value)| {
        let key = key.to_string_lossy();
        match key.strip_prefix('!') {
            Some(gone) => components.is_none_or(|all| all.get(&gone.into()).is_none()),
            None => components.and_then(|all| all.get(&key.as_str().into())) == Some(value),
        }
    })
}
