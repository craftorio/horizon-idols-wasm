//! The question to Grief Protection: who owns the land of an idol (design D8). Grief Protection is optional, and a
//! native mod reaches it only through its command.

use crate::taker::Land;

/// The command that must be there.
pub const COMMAND: &str = "adminclaim";

pub fn question(dimension: &str, pos: [i32; 3]) -> String {
    format!("{COMMAND} owner {} {} {dimension}", pos[0], pos[2])
}

/// Reads the answer: `claim owner: none`, `claim owner: server` or `claim owner: <uuid>`.
pub fn answer(feedback: &[String]) -> Land {
    let Some(owner) = feedback
        .iter()
        .find_map(|line| line.trim().strip_prefix("claim owner: "))
    else {
        return Land::Unknown;
    };
    match owner.trim() {
        "none" => Land::Free,
        "server" => Land::Server,
        uuid => u128::from_str_radix(&uuid.replace('-', ""), 16).map_or(Land::Unknown, Land::Player),
    }
}
