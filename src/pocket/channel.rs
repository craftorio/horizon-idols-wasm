//! The channel before a jump by totem (design D7): its steps, the rules that cancel it, and the short click.

use crate::config::Settings;

/// A use shorter than this many ticks is a click: it opens the menu (answer 10).
pub const CLICK: u32 = 6;
/// A player who moves more than this many blocks from where he started cancels the channel.
pub const MOVE: f64 = 0.5;
/// The view at the end of a channel, as a share of the normal one.
pub const NARROW: f32 = 0.85;

/// Why a channel ends without a jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Moved,
    Hurt,
    /// The totem left the hand, or the player chose another slot.
    Hand,
    /// He let go of the button during a held cast.
    Released,
    /// He died, left, or changed the dimension.
    Gone,
}

/// What a channel does in a tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// It goes on; its share done, from 0 to 1.
    Wait(f32),
    Jump,
    Cancel(Why),
}

/// What the server sees of a player in a tick of his channel.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    /// Ticks since the press, or since the menu's go.
    pub elapsed: u32,
    /// Blocks from where he started.
    pub moved: f64,
    pub hurt: bool,
    /// The totem is in the same hand and slot.
    pub in_hand: bool,
    /// Alive, online and in the same level.
    pub here: bool,
}

/// The channel's length in ticks.
pub fn ticks(settings: &Settings) -> u32 {
    settings.totem_channel_seconds.max(1) * 20
}

/// The step of a channel. The cancels come before the jump: a hit in the last tick still cancels.
pub fn step(seen: Seen, settings: &Settings) -> Step {
    if !seen.here {
        return Step::Cancel(Why::Gone);
    }
    if !seen.in_hand {
        return Step::Cancel(Why::Hand);
    }
    if settings.totem_cancel_on_damage && seen.hurt {
        return Step::Cancel(Why::Hurt);
    }
    if settings.totem_cancel_on_move && seen.moved > MOVE {
        return Step::Cancel(Why::Moved);
    }
    let length = ticks(settings);
    if seen.elapsed >= length {
        return Step::Jump;
    }
    Step::Wait(seen.elapsed as f32 / length as f32)
}

/// Whether a release after `elapsed` ticks is a click.
pub fn is_click(elapsed: u32) -> bool {
    elapsed < CLICK
}

/// The view's share of the normal one, `done` of the way: it narrows smoothly to `NARROW`, as a drawn bow.
pub fn view(done: f32) -> f32 {
    let done = done.clamp(0.0, 1.0);
    // ease out: quick at first, then slow
    1.0 - (1.0 - NARROW) * (1.0 - (1.0 - done) * (1.0 - done))
}
