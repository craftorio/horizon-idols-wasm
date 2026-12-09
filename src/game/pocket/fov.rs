//! The view during a channel (design D7): the server marks the player with the synced attachment
//! `craftorio_idols:channel`, and his client narrows the view smoothly, as a drawn bow does.

use crate::pocket::channel;
use mod_api::{AttachmentCodec, AttachmentType, ClientHost, Compound, ComputeFovModifierEvent, Holder, Tag};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};

/// A channel: its number (the server's tick at its start) and its length in ticks; none when `ticks` is 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cast {
    pub id: u32,
    pub ticks: u32,
}

pub static CAST: AttachmentType<Cast> = AttachmentType {
    namespace: crate::NAMESPACE,
    name: "channel",
    default: Cast::default,
    codec: Some(AttachmentCodec {
        encode: |cast| Ok(encode(*cast)),
        decode: |data: &Compound| Ok(decode(data)),
    }),
    copy_on_death: false,
    // the player's own client narrows his view
    sync: true,
};

fn encode(cast: Cast) -> Compound {
    let mut data = Compound::new();
    data.insert("Id".into(), Tag::Int(cast.id as i32));
    data.insert("Ticks".into(), Tag::Int(cast.ticks as i32));
    data
}

fn decode(data: &Compound) -> Cast {
    let int = |key: &str| match data.get(&key.into()) {
        Some(Tag::Int(n)) => *n as u32,
        _ => 0,
    };
    Cast {
        id: int("Id"),
        ticks: int("Ticks"),
    }
}

/// The client's ticks, and the channel it saw last with the tick it saw it at.
static TICKS: AtomicU64 = AtomicU64::new(0);
static SEEN: Mutex<Option<(Cast, u64)>> = Mutex::new(None);

/// `client_tick_post`: the local player's channel, read here (the view's hook cannot read attachments).
pub fn client_tick(host: &mut dyn ClientHost) {
    let now = TICKS.fetch_add(1, Ordering::Relaxed) + 1;
    let player = host.local_player();
    let cast = player.and_then(|player| {
        CAST.get_existing(host.attachments(), Holder::Player(player.uuid()))
            .ok()
    });
    let cast = cast.flatten().filter(|cast| cast.ticks > 0);
    let mut seen = SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    *seen = match (cast, *seen) {
        (None, _) => None,
        (Some(cast), Some((old, at))) if old == cast => Some((cast, at)),
        (Some(cast), _) => Some((cast, now)),
    };
}

/// `compute_fov_modifier`: the view narrows while the server says a channel runs. A value left from a stopped server
/// is ignored once its time is long over.
pub fn modifier(event: &mut ComputeFovModifierEvent<'_>) {
    let now = TICKS.load(Ordering::Relaxed);
    let seen = *SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some((cast, start)) = seen else { return };
    let elapsed = now.saturating_sub(start);
    if elapsed > u64::from(cast.ticks) + 40 {
        return;
    }
    event.modifier *= channel::view(elapsed as f32 / cast.ticks as f32);
}
