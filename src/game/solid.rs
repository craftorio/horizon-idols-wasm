//! An idol that is not the player's own is hard to break and gives nothing (design D4 of `idols-worldgen`): it takes twice
//! as long as obsidian, and drops neither itself nor its emeralds. No explosion destroys an idol, whoever placed
//! it: its block resists as bedrock does (`explosion_resistance`, and the tags `wither_immune` and `dragon_immune`).

use super::data;
use super::guard::OWN;
use super::state::with;
use crate::registry::{Kind, TOP};
use mod_api::{
    BlockDropsEvent, BlockKey, BlockPos, BlockState, Compound, Flow, Hand, Holder, Host, HostBlockStates, HostSide,
    LevelHost, LevelRef, LivingRef, PlayerBreakSpeedEvent, PlayerRef, Registrar,
};
use std::sync::OnceLock;

/// The lower halves by `Kind::ALL`, and every idol's upper half.
struct Keys {
    idols: [BlockKey; 3],
    top: BlockKey,
}

static KEYS: OnceLock<Keys> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let _ = KEYS.set(Keys {
        idols: Kind::ALL.map(|kind| r.block_key(kind.block())),
        top: r.block_key(TOP),
    });
}

fn kind(block: BlockKey) -> Option<Kind> {
    let at = KEYS.get()?.idols.iter().position(|idol| *idol == block)?;
    Some(Kind::ALL[at])
}

/// Whether the state is a half of an idol.
pub fn known(state: BlockState) -> bool {
    kind(state.block()).is_some() || KEYS.get().is_some_and(|keys| keys.top == state.block())
}

/// The kind, the lower half's place and the data of the idol that has a half at `pos`.
fn idol(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<(Kind, [i32; 3], Compound)> {
    let block = level.block(host, pos)?;
    let pos = if block == KEYS.get()?.top {
        [pos[0], pos[1] - 1, pos[2]]
    } else {
        pos
    };
    let kind = kind(level.block(host, pos)?)?;
    Some((kind, pos, host.block_entity(level, pos)?.data(host)?))
}

/// Whether an idol that goes is lost with its emeralds: one of the world, or one that a player breaks who does not own it.
pub fn lost(state: BlockState, pos: BlockPos, data: &Compound) -> bool {
    let Some(kind) = kind(state.block()) else { return false };
    data::world(kind, data).is_some() || with(|state| state.broken.get(&[pos.x, pos.y, pos.z]) == Some(&false))
}

/// `block_drops`: a lost idol drops no item. Its emeralds: `pre_remove_side_effects`.
pub fn drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    if kind(event.state.block()).is_none() {
        return Flow::Continue;
    }
    let data = event.block_entity.and_then(|entity| level.block_entity_data(entity));
    if data.is_none_or(|data| !lost(event.state, event.pos, &data)) {
        return Flow::Continue;
    }
    event.cancelled = true;
    Flow::Cancel
}

/// How much slower an idol breaks that is not the player's own: as a block of twice obsidian's hardness. The game
/// divides by 30 with the right tool for the block, and by 100 without.
pub fn factor(right_for_idol: bool, right_for_obsidian: bool) -> f32 {
    const IDOL: f32 = 1.5;
    const OBSIDIAN: f32 = 50.0;
    let divisor = |right| if right { 30.0 } else { 100.0 };
    IDOL / (2.0 * OBSIDIAN) * divisor(right_for_idol) / divisor(right_for_obsidian)
}

/// The factor for the idol at `pos`; none for another block, and for the player's own idol.
fn digging(
    host: &dyn Host,
    player: PlayerRef,
    pos: [i32; 3],
    own: impl Fn([i32; 3], &Compound) -> bool,
) -> Option<f32> {
    let level = player.level(host)?;
    let (_, low, data) = idol(host, level, pos)?;
    if own(low, &data) {
        return None;
    }
    let states = host.block_states();
    let obsidian = host.block_state_id("minecraft:obsidian")?;
    let held = LivingRef::new(player.entity()).hand_item(host, Hand::Main);
    let right = |state| {
        held.as_ref()
            .is_some_and(|stack| states.is_correct_tool_for_drops(state, stack) == Some(true))
    };
    Some(factor(right(level.block_state(host, pos)?), right(obsidian)))
}

/// `player_break_speed`, on both sides. The server knows whose own the idol is from the start of the digging, and tells the
/// player's client.
pub fn speed(host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
    let factor = match host {
        HostSide::Server(host) => {
            let players = host.players().server_players();
            let player = players.into_iter().find(|p| p.entity().id() == event.player);
            player.and_then(|player| {
                let dig = with(|state| state.digs.get(&player.uuid()).copied());
                digging(&*host, player, event.pos, |low, _| {
                    dig.is_some_and(|dig| dig.own && dig.pos == low)
                })
            })
        }
        HostSide::Client(host) => {
            let player = host.local_player().filter(|p| p.entity().id() == event.player);
            player.and_then(|player| {
                let own = OWN.get_existing(host.attachments(), Holder::Player(player.uuid()));
                let own = own.ok().flatten().unwrap_or_default();
                let mine = |_, data: &Compound| data::int(data, data::ID).is_some_and(|id| own.contains(&id));
                digging(&*host, player, event.pos, mine)
            })
        }
    };
    if let Some(factor) = factor {
        event.new_speed *= factor;
    }
    Flow::Continue
}
