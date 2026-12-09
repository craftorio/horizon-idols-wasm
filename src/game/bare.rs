//! Nothing is attached to an idol (the owner, 2026-12-05). A block supports others as its template does, and the template of
//! the idols' blocks has no support on its sides and on top. Some things ask only for a solid block, so a click on an idol
//! never uses the item in the hand either.

use super::data;
use mod_api::{EntityPlaceEvent, Flow, Host, HostSide, LevelRef, RightClickBlockEvent, ServerHost, TriState};

/// What stands on any solid block: it could come onto an idol by a click on the block beside it.
const ON_TOP: [&str; 3] = ["minecraft:all_signs", "minecraft:banners", "minecraft:wool_carpets"];

fn idol(host: &dyn Host, level: Option<LevelRef>, pos: [i32; 3]) -> bool {
    level.is_some_and(|level| data::lower(host, level, pos).is_some())
}

/// A click on an idol places no block, no frame and no painting, also while the player sneaks.
pub fn click(host: HostSide, event: &mut RightClickBlockEvent<'_>) {
    let pos = event.click.pos;
    let idol = match host {
        HostSide::Server(host) => {
            let level = host.player(event.click.player).and_then(|player| player.level(&*host));
            idol(&*host, level, pos)
        }
        HostSide::Client(host) => {
            let level = host.local_player().and_then(|player| player.level(&*host));
            idol(&*host, level, pos)
        }
    };
    if idol {
        *event.use_item = TriState::False;
    }
}

/// A sign, a banner or a carpet does not come onto an idol.
pub fn place(host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
    let level = event.placer.and_then(|placer| placer.level(&*host));
    let below = [event.pos.x, event.pos.y - 1, event.pos.z];
    let block = event.state.block();
    let loose = ON_TOP.iter().any(|tag| host.block_in_tag(block, tag) == Some(true));
    if loose && idol(&*host, level, below) {
        event.cancelled = true;
        return Flow::Cancel;
    }
    Flow::Continue
}
