//! What a player presses in an idol's menu: the ways to the other views, the pages of the list, the name, and the
//! chooser of levels.

use super::state::{settings, with};
use super::ui::{self, Session};
use super::{experience, row};
use crate::card;
use crate::charging::BUTTON;
use crate::menu::Page;
use crate::name::Name;
use crate::taker::may_rename;
use craftorio_ui::{Action, Event, Value};
use mod_api::ServerHost;

/// A player used a widget. CUI checked the event against the tree.
pub fn used(host: &mut dyn ServerHost, player: u128, event: &Event) {
    let Some(session) = with(|state| state.sessions.get(&player).cloned()) else {
        return;
    };
    if let Some((press, id)) = card::pressed(&event.node) {
        return row::pressed(host, player, &session, press, id);
    }
    if event.node == BUTTON {
        return experience::press(host, player, &session);
    }
    if experience::used(host, player, &session, event) {
        return;
    }
    let page = match event.node.as_str() {
        "fuel" => Some(Page::Fuel),
        "back" => Some(Page::List),
        _ => None,
    };
    if let Some(page) = page {
        return ui::open(player, session.level, session.pos, page);
    }
    if let Some(number) = session.sheet.turned(&event.node) {
        return turn(host, player, number);
    }
    if event.node == "name"
        && let Some(Value::Text(text)) = &event.value
    {
        with(|state| {
            if let Some(open) = state.sessions.get_mut(&player) {
                open.typed = text.clone();
            }
        });
    }
    let submitted = event.node == "name" && event.action == Action::Submitted;
    if submitted || event.node == "rename" {
        rename(host, player, &session);
        // after the level's tick, as a view opens
        with(|state| state.closing.push((player, session.level)));
    }
}

/// Shows another page of the list.
fn turn(host: &mut dyn ServerHost, player: u128, number: usize) {
    with(|state| {
        if let Some(open) = state.sessions.get_mut(&player) {
            open.sheet.number = number;
        }
    });
    if let Some(player) = host.player(player) {
        ui::redraw(host, player);
    }
}

/// Gives the idol the name that the player typed.
fn rename(host: &mut dyn ServerHost, player: u128, session: &Session) {
    let Some(asker) = host.player(player).map(|player| ui::asker(&*host, player)) else {
        return;
    };
    let by = settings().rename_by;
    with(|state| {
        let name = Name::typed(&state.sessions.get(&player)?.typed)?;
        let allowed = state
            .registry
            .get(session.id)
            .is_some_and(|idol| may_rename(idol, asker, by));
        state.unsaved |= allowed && state.registry.rename(session.id, name);
        Some(())
    });
}
