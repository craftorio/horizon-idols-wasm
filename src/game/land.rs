//! Whose land it is, from Grief Protection's command when it is installed.

use super::state::{log, with};
use crate::land::{COMMAND, answer, question};
use crate::taker::Land;
use mod_api::{ConsoleLevel, ServerHost};

/// The owner of the land at `pos`.
pub fn of(host: &mut dyn ServerHost, dimension: &str, pos: [i32; 3]) -> Land {
    if host.commands().command_info(COMMAND).is_none() {
        return Land::Free;
    }
    let result = host.commands().run_command_with_output(&question(dimension, pos));
    let land = answer(&result.feedback);
    if land == Land::Unknown && !with(|state| std::mem::replace(&mut state.said_unknown_land, true)) {
        let said = result.feedback.join(" / ");
        let line = format!("Grief Protection does not say who owns land ({said}): only operators take emeralds out");
        log(host, ConsoleLevel::Warn, &line);
    }
    land
}
