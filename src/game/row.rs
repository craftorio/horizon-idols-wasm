//! What a player presses in an idol's row: a jump there, the star, and the question whether to forget it (design D8).

use super::state::with;
use super::ui::{self, Session};
use super::{known, travel};
use crate::card::{self, Order, Press};
use crate::menu;
use crate::registry::Kind;
use craftorio_ui::{Change, server};
use mod_api::ServerHost;

/// `player` pressed something in the row of idol `id`.
pub fn pressed(host: &mut dyn ServerHost, player: u128, session: &Session, press: Press, id: u32) {
    let order = card::order(press, session.asked == Some(id));
    // another row does not ask any more
    show(host, player, session, session.asked, false);
    with(|state| {
        if let Some(open) = state.sessions.get_mut(&player) {
            open.asked = (order == Order::Ask).then_some(id);
        }
    });
    // only an idol that the server put into his list; a global one is in everybody's
    let Some(entry) = session.list.iter().find(|entry| entry.idol.id == id) else {
        return;
    };
    let own = entry.idol.kind == Kind::Player;
    let mut known = known::read(host, player);
    match order {
        Order::Go => return travel::go(host, player, session, id),
        Order::Ask if own => return show(host, player, session, Some(id), true),
        Order::Forget if own => known.forget(id),
        Order::Star => known.turn_star(id),
        _ => return,
    }
    if known::write(host, player, known)
        && let Some(player) = host.player(player)
    {
        ui::redraw(host, player);
    }
}

/// The row of idol `id` asks whether to forget it, or shows its name again.
fn show(host: &mut dyn ServerHost, player: u128, session: &Session, id: Option<u32>, asks: bool) {
    let Some(entry) = session.list.iter().find(|entry| Some(entry.idol.id) == id) else {
        return;
    };
    let lang = with(|state| state.langs.get(&player).copied().unwrap_or_default());
    for (node, text) in card::texts(lang, entry, asks, menu::INNER) {
        let _ = server::set(host, player, session.token, &node, Change::Text(text));
    }
}
