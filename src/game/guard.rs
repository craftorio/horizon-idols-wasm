//! A player breaks an idol. The rules are `taker::is_own` and `taker::may_break`. Whose own it is needs the land, and the
//! land needs a command: the mod asks when a player starts to dig and when the idol breaks, and remembers the answer.

use super::known::{decode, encode};
use super::state::with;
use super::{blast, data, land, solid, text, ui};
use crate::list::Known;
use crate::taker::{is_own, may_break};
use mod_api::{
    AttachmentCodec, AttachmentType, BlockBreakProgressUpdateEvent, BreakBlockEvent, Compound, Flow, Holder,
    LeftClickBlockEvent, LevelRef, PlayerRef, ServerHost,
};
use std::collections::BTreeSet;

/// The idols that the player started to dig and that are his own, by their ids: his client digs as fast as the server.
pub static OWN: AttachmentType<BTreeSet<u32>> = AttachmentType {
    namespace: crate::NAMESPACE,
    name: "own",
    default: BTreeSet::new,
    codec: Some(AttachmentCodec {
        encode: |own| {
            let idols = own.clone();
            Ok(encode(&Known {
                idols,
                ..Known::default()
            }))
        },
        decode: |data: &Compound| Ok(decode(data).idols),
    }),
    copy_on_death: true,
    sync: true,
};

/// The idol that a player digs.
#[derive(Clone, Copy, Debug)]
pub struct Dig {
    pub level: LevelRef,
    /// The lower half.
    pub pos: [i32; 3],
    pub own: bool,
}

/// The idol at `pos` for `player`: the idol, and whether it is his own.
fn look(host: &mut dyn ServerHost, player: PlayerRef, pos: [i32; 3]) -> Option<(data::Placed, bool)> {
    let placed = data::read(&*host, player.level(&*host)?, pos)?;
    let land = land::of(host, placed.level.dimension_id(), placed.pos);
    let own = is_own(placed.kind, placed.maker(), land, ui::asker(&*host, player));
    Some((placed, own))
}

/// `left_click_block`: a player starts to dig.
pub fn start(host: &mut dyn ServerHost, event: &LeftClickBlockEvent) {
    if !solid::known(event.state) {
        return;
    }
    let Some(player) = host.players().acting_player() else {
        return;
    };
    let Some((placed, own)) = look(host, player, event.pos) else {
        return;
    };
    let (level, pos) = (placed.level, placed.pos);
    with(|state| state.digs.insert(player.uuid(), Dig { level, pos, own }));
    let Some(id) = placed.id else { return };
    let holder = Holder::Player(player.uuid());
    let old = OWN.get(host, holder).unwrap_or_default();
    let new = with(|state| dug(&old, id, own, |id| state.registry.get(id).is_some()));
    if new != old {
        let _ = OWN.set(host, holder, new);
    }
}

/// The player's own idols after he started to dig the idol `id`: without those that are gone, or the list only grows.
pub fn dug(old: &BTreeSet<u32>, id: u32, own: bool, exists: impl Fn(u32) -> bool) -> BTreeSet<u32> {
    let mut new: BTreeSet<u32> = old.iter().copied().filter(|old| *old != id && exists(*old)).collect();
    new.extend(own.then_some(id));
    new
}

/// `block_break_progress_update`: an idol that will explode hisses before it breaks.
pub fn progress(host: &mut dyn ServerHost, event: &BlockBreakProgressUpdateEvent<'_>) {
    const LAST: i32 = 9;
    if event.progress == LAST
        && let Some(dig) = with(|state| state.digs.get(&event.player).copied()).filter(|dig| !dig.own)
        && [dig.pos[1], dig.pos[1] + 1].contains(&event.pos[1])
        && [dig.pos[0], dig.pos[2]] == [event.pos[0], event.pos[2]]
    {
        blast::hiss(host, dig.level, dig.pos);
    }
}

/// `break_block`, after Grief Protection allowed it.
pub fn break_block(host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
    let Some(player) = host.players().acting_player() else {
        return Flow::Continue;
    };
    let Some((placed, own)) = look(host, player, event.pos) else {
        return Flow::Continue;
    };
    let asker = ui::asker(&*host, player);
    if !may_break(placed.maker(), asker) {
        text::tell(host, player, text::EVERYONE);
        event.cancelled = true;
        return Flow::Cancel;
    }
    with(|state| state.broken.insert(placed.pos, own));
    let removes = asker.operator && player.has_infinite_materials(&*host) == Some(true);
    if !own && !removes {
        blast::queue(player.uuid(), placed.level, placed.pos);
    }
    Flow::Continue
}
