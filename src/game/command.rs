//! Runs `/idols` (`crate::command`).

use super::data;
use super::state::with;
use crate::command::{Order, USAGES, line, placed, there};
use crate::name::Name;
use crate::registry::{Kind, TOP};
use crate::style::Style;
use crate::world::{Group, groups};
use mod_api::{
    BlockUpdateFlags, Command, CommandArgumentValue, CommandInvocation, Flow, Host, RunModCommandEvent, ServerHost,
    Text,
};

/// The permission level of an operator.
const OPERATOR: u8 = 2;

pub fn usages() -> Vec<Command> {
    USAGES.iter().map(|usage| Command::op(usage, OPERATOR)).collect()
}

/// `run_mod_command`.
pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    let lines = match literals.as_slice() {
        ["idols", "place"] => vec![place(host, event.command).unwrap_or_else(|why| format!("Not placed: {why}"))],
        ["idols", "list"] => list(),
        ["idols", "rename"] => vec![rename(event.command)],
        _ => return Flow::Continue,
    };
    for line in lines {
        let _ = host.commands().feedback(Text::literal(line));
    }
    event.cancelled = true;
    Flow::Cancel
}

fn word<'a>(command: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(text)) => Some(text),
        _ => None,
    }
}

fn place(host: &mut dyn ServerHost, command: &CommandInvocation) -> Result<String, String> {
    let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
        return Err("no place".into());
    };
    let pos = *pos;
    let word = |name| word(command, name);
    let order = Order::parse(
        word("kind").unwrap_or_default(),
        word("front").unwrap_or_default(),
        word("style"),
        word("name"),
    )?;
    let dimension = command.dimension.id(&*host).unwrap_or_default();
    let level = host.level(&dimension).ok_or("no such dimension")?;
    let above = [pos[0], pos[1] + 1, pos[2]];
    if !level.is_loaded(&*host, pos) || !level.is_loaded(&*host, above) {
        return Err("the place is not loaded".into());
    }
    if let Some(old) = data::read(&*host, level, pos).filter(|old| old.kind == order.kind && old.pos == pos) {
        return Ok(there(&old.entry(host)));
    }
    // an admin idol has no styles
    let biome = || {
        let biome = level.biome_at(&*host, pos).unwrap_or_default();
        let here = |group: &&Group| level.biome_in_tag(&*host, &biome, &group.tag()) == Some(true);
        groups().find(here).map_or_else(Style::default, |group| group.look(0))
    };
    let style = match order.kind {
        Kind::Player => order.style.unwrap_or_else(biome),
        _ => Style::default(),
    };
    for (pos, state) in [(pos, order.state(style)), (above, TOP.to_owned())] {
        let state = (&*host as &dyn Host).block_state_id(&state);
        let state = state.ok_or("the game does not know the block")?;
        // the lower half alone is no whole idol: no shape update until both are there
        let flags = BlockUpdateFlags::CLIENTS | BlockUpdateFlags::KNOWN_SHAPE;
        level
            .set_block(host, pos, state, flags)
            .map_err(|why| format!("{why:?}"))?;
    }
    let new = data::read(&*host, level, pos).ok_or("the block did not stay")?;
    if order.kind == Kind::Player {
        new.mark_world(host);
    }
    Ok(placed(&new.register(host, None, order.name(style))))
}

fn list() -> Vec<String> {
    let lines: Vec<String> = with(|state| state.registry.all().map(line).collect());
    if lines.is_empty() {
        return vec!["No idols".into()];
    }
    lines
}

fn rename(command: &CommandInvocation) -> String {
    let Some(CommandArgumentValue::Integer(id)) = command.argument("id") else {
        return "No id".into();
    };
    let Some(name) = word(command, "name").and_then(Name::typed) else {
        return "No name".into();
    };
    let done = with(|state| {
        let done = state.registry.rename(*id as u32, name);
        state.unsaved |= done;
        done
    });
    if done {
        format!("Idol {id} renamed")
    } else {
        format!("No idol {id}")
    }
}
