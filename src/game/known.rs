//! The idols that a player learned, and those he marked (design D3): the attachment `craftorio_idols:known`, kept after
//! death.

use crate::list::Known;
use crate::registry::{Idol, Kind};
use mod_api::{AttachmentCodec, AttachmentType, Compound, Holder, PlayerRef, ServerHost, SoundSource, Tag, Text};
use std::collections::BTreeSet;

pub static KNOWN: AttachmentType<Known> = AttachmentType {
    namespace: crate::NAMESPACE,
    name: "known",
    default: Known::default,
    codec: Some(AttachmentCodec {
        encode: |known| Ok(encode(known)),
        decode: |data: &Compound| Ok(decode(data)),
    }),
    copy_on_death: true,
    // the player's own client shows particles at the idols he knows
    sync: true,
};

const LEARN_SOUND: &str = "minecraft:entity.player.levelup";
const IDS: &str = "Idols";
const STARS: &str = "Stars";

pub fn encode(known: &Known) -> Compound {
    let mut data = Compound::new();
    for (key, ids) in [(IDS, &known.idols), (STARS, &known.stars)] {
        data.insert(key.into(), Tag::IntArray(ids.iter().map(|id| *id as i32).collect()));
    }
    data
}

/// A list that an older version saved has no stars.
pub fn decode(data: &Compound) -> Known {
    let ids = |key: &str| match data.get(&key.into()) {
        Some(Tag::IntArray(ids)) => ids.iter().map(|id| *id as u32).collect(),
        _ => BTreeSet::new(),
    };
    Known {
        idols: ids(IDS),
        stars: ids(STARS),
    }
}

pub fn read(host: &mut dyn ServerHost, player: u128) -> Known {
    KNOWN.get(host, Holder::Player(player)).unwrap_or_default()
}

/// Writes a player's list, without the idols that are gone.
pub fn write(host: &mut dyn ServerHost, player: u128, mut known: Known) -> bool {
    super::state::with(|state| known.retain(|id| state.registry.get(id).is_some()));
    KNOWN.set(host, Holder::Player(player), known).is_ok()
}

/// `player` used `idol`: when it is a player idol he does not know, he learns it and reads its name.
pub fn learn(host: &mut dyn ServerHost, player: PlayerRef, idol: &Idol) {
    if idol.kind != Kind::Player {
        return;
    }
    let mut known = read(host, player.uuid());
    if !known.idols.insert(idol.id) {
        return;
    }
    if write(host, player.uuid(), known) {
        let _ = player.play_sound(host, LEARN_SOUND, SoundSource::Players, 0.2, 1.0);
        let name = super::text::name(&idol.name);
        let _ = player.tell(host, Text::translate(super::text::LEARNED, vec![name]));
    }
}
