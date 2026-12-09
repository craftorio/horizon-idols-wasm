//! A totem's menu on the server (design D5): a menu of the idols' list type with no block, its own session, its widgets
//! and its presses. It closes when the totem leaves the hand.

use super::super::state::{log, settings, with};
use super::super::{experience, known};
use super::{bind, cast, charge, stack};
use crate::card::{self, Order};
use crate::charging::{BUTTON, Charging};
use crate::config::Mode;
use crate::cost::Start;
use crate::fit::Language;
use crate::list::{self, Entry, Sheet};
use crate::menu::{Chosen, EDGE, LIST};
use crate::pocket::confirm;
use crate::pocket::view::{self, GEMS, GO, Page, View};
use crate::pocket::{Kind, data::Held};
use craftorio_ui::{Event, Node, Place, Target, server};
use mod_api::{ConsoleLevel, Hand, LevelRef, MenuReplace, PlayerRef, ServerHost, Text};
use std::sync::Arc;

/// A totem menu that a player has open.
#[derive(Clone)]
pub struct Session {
    pub kind: Kind,
    pub hand: Hand,
    pub page: Page,
    pub level: LevelRef,
    window: i32,
    pub token: u32,
    /// The idols of the page that he sees (the wither totem's list).
    pub list: Vec<Entry>,
    pub sheet: Sheet,
    /// The idol whose row asks whether to forget it.
    pub asked: Option<u32>,
    /// The chooser's emeralds or levels, and the most it offers.
    pub chosen: Chosen,
    pub most: u32,
}

/// Opens a page of the menu of the totem in `hand` after the level's tick: during a player's own turn his menu has
/// no handle.
pub fn open(player: u128, hand: Hand, page: Page) {
    with(|state| state.totems.opening.push((player, hand, page)));
}

fn lang(player: u128) -> Language {
    with(|state| state.langs.get(&player).copied().unwrap_or_default())
}

/// The player's spot: the block under his feet.
pub fn spot(host: &dyn ServerHost, player: PlayerRef) -> Option<Start> {
    let level = player.level(host)?;
    let at = player.entity().position(host)?;
    let pos = [at[0].floor() as i32, at[1].floor() as i32, at[2].floor() as i32];
    Some(Start::spot(level.dimension_id(), pos))
}

/// The charge button of experience mode for a totem with `charge`.
fn charging(host: &dyn ServerHost, player: PlayerRef, charge: u32) -> Option<Charging> {
    let settings = settings();
    let creative = player.has_infinite_materials(host) == Some(true);
    (settings.fuel == Mode::Experience)
        .then(|| Charging::new(experience::player_of(host, player), charge, &settings, creative))
}

/// The widgets of a page, the wither totem's list page, and the chooser's most.
fn tree(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    kind: Kind,
    held: Held,
    page: Page,
    kept: &Session,
) -> Option<(Node, Vec<Entry>, Sheet, u32)> {
    let uuid = player.uuid();
    let start = spot(&*host, player)?;
    let settings = settings();
    let lang = lang(uuid);
    if let Page::Bind(id) = page {
        let (now, new) = with(|state| {
            (
                held.bound.and_then(|id| state.registry.get(id).cloned()),
                state.registry.get(id).cloned(),
            )
        });
        return Some((
            confirm::tree(now.as_ref(), &new?, lang),
            Vec::new(),
            Sheet::default(),
            0,
        ));
    }
    let known = known::read(host, uuid);
    let mut list = match kind {
        Kind::Wither => with(|state| list::entries_from(&state.registry, &settings, &known, &start, None, lang)),
        Kind::Straw => Vec::new(),
    };
    for entry in &mut list {
        entry.cost = kind.price(entry.cost, &settings);
    }
    let sheet = Sheet::cut(&mut list, kept.sheet.number);
    let target = stack::target(kind, held);
    let charging = charging(&*host, player, held.charge);
    let emeralds = charge::emeralds(&*host, player);
    let creative = player.has_infinite_materials(&*host) == Some(true);
    let most = match settings.fuel {
        Mode::Emeralds => view::gems_most(held.charge, emeralds, &settings, creative),
        Mode::Experience => charging.map_or(0, |charging| charging.most()),
    };
    let view = View {
        kind,
        held,
        settings: &settings,
        lang,
        start: &start,
        target: target.as_ref(),
        list: &list,
        sheet,
        charging,
        emeralds,
        creative,
        chosen: kept.chosen,
    };
    Some((view::tree(&view, page), list, sheet, most))
}

fn attach(host: &mut dyn ServerHost, player: u128, session: &mut Session, tree: Node) {
    let handler: server::Handler = Arc::new(|host: &mut dyn ServerHost, player, event: &Event| {
        used(host, player, event);
    });
    let place = Place::inside(EDGE[0], EDGE[1]);
    let target = Target::menu(LIST);
    match server::attach(
        host,
        player,
        crate::NAMESPACE,
        Some(session.window),
        target,
        place,
        0.0,
        tree,
        Some(handler),
    ) {
        Ok(token) => session.token = token,
        Err(why) => log(
            host,
            ConsoleLevel::Error,
            &format!("the menu of a totem has no widgets: {why:?}"),
        ),
    }
}

/// Opens or redraws the menu of the totem in `hand`.
fn show(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand, page: Page) {
    let uuid = player.uuid();
    let Some(now) = stack::in_hand(&*host, player, hand) else {
        return;
    };
    let Some(level) = player.level(&*host) else { return };
    let old = with(|state| state.totems.sessions.get(&uuid).cloned());
    let blank = Session {
        kind: now.kind,
        hand,
        page,
        level,
        window: 0,
        token: 0,
        list: Vec::new(),
        sheet: Sheet::default(),
        asked: None,
        chosen: Chosen::default(),
        most: 0,
    };
    // the same totem keeps its page of the list and its chooser
    let kept = old
        .clone()
        .filter(|old| old.kind == now.kind && old.hand == hand)
        .unwrap_or(blank.clone());
    let Some((tree, list, sheet, most)) = tree(host, player, now.kind, now.held, page, &kept) else {
        return;
    };
    let mut session = Session {
        page,
        list,
        sheet,
        most,
        asked: None,
        ..kept
    };
    if let Some(old) = old.filter(|old| old.window != 0 && server::is_open(uuid, old.token)) {
        let _ = server::close(host, uuid, old.token);
        session.window = old.window;
    } else {
        let Some(menu) = host.menu_keys().into_iter().find(|key| key.id(&*host) == LIST) else {
            return;
        };
        let title = Text::translate(format!("item.{}", now.kind.item().replace(':', ".")), Vec::new());
        let opened = player.open_mod_menu(host, menu, title, Vec::new(), None, MenuReplace::InPlace);
        let Some(window) = opened.ok().flatten() else { return };
        session.window = window;
    }
    attach(host, uuid, &mut session, tree);
    with(|state| state.totems.sessions.insert(uuid, session));
}

/// Draws the open menu of a player anew, on `page`.
pub fn redraw(host: &mut dyn ServerHost, uuid: u128, page: Page) {
    let session = with(|state| state.totems.sessions.get(&uuid).cloned());
    if let Some((player, session)) = host.player(uuid).zip(session) {
        show(host, player, session.hand, page);
    }
}

/// After the level's tick: the menus that open here, and those whose totem left the hand.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let opening = with(|state| std::mem::take(&mut state.totems.opening));
    let mut later = Vec::new();
    for (uuid, hand, page) in opening {
        let Some(player) = host.player(uuid) else { continue };
        if player.level(&*host) != Some(level) {
            later.push((uuid, hand, page));
            continue;
        }
        if cast::busy(uuid) {
            continue;
        }
        show(host, player, hand, page);
    }
    with(|state| state.totems.opening.extend(later));
    let here: Vec<(u128, Session)> = with(|state| {
        let sessions = state.totems.sessions.iter().filter(|(_, open)| open.level == level);
        sessions.map(|(uuid, open)| (*uuid, open.clone())).collect()
    });
    for (uuid, session) in here {
        let gone = host.player(uuid).is_none_or(|player| {
            stack::in_hand(&*host, player, session.hand).is_none_or(|now| now.kind != session.kind)
        });
        if gone {
            host.close_menu(uuid);
            closed(host, uuid, session.window);
        }
    }
}

/// `menu_closed`: the session of that window goes.
pub fn closed(host: &mut dyn ServerHost, uuid: u128, window: i32) {
    let gone = with(|state| {
        let same = state
            .totems
            .sessions
            .get(&uuid)
            .is_some_and(|open| open.window == window);
        same.then(|| state.totems.sessions.remove(&uuid)).flatten()
    });
    if let Some(session) = gone {
        let _ = server::close(host, uuid, session.token);
    }
}

/// A player used a widget of his totem menu.
fn used(host: &mut dyn ServerHost, uuid: u128, event: &Event) {
    let Some(session) = with(|state| state.totems.sessions.get(&uuid).cloned()) else {
        return;
    };
    let Some(player) = host.player(uuid) else { return };
    let node = event.node.as_str();
    match node {
        "back" => return redraw(host, uuid, Page::Main),
        GEMS => return redraw(host, uuid, Page::Charge),
        BUTTON => return charge::button(host, player, &session),
        confirm::BIND => return bind::confirm(host, player, &session),
        confirm::CANCEL => return host.close_menu(uuid),
        _ => {}
    }
    if charge::used(host, player, &session, event) {
        return;
    }
    let Some(now) = stack::in_hand(&*host, player, session.hand) else {
        return;
    };
    if node == GO {
        if let Some(id) = now.held.bound {
            cast::from_menu(host, player, session.hand, id);
        }
        return;
    }
    if let Some(number) = session.sheet.turned(node) {
        with(|state| {
            if let Some(open) = state.totems.sessions.get_mut(&uuid) {
                open.sheet.number = number;
            }
        });
        return redraw(host, uuid, Page::Main);
    }
    if let Some((press, id)) = card::pressed(node) {
        row(
            host,
            player,
            &session,
            now.held,
            card::order(press, session.asked == Some(id)),
            id,
        );
    }
}

/// A press in a row of the wither totem's list.
fn row(host: &mut dyn ServerHost, player: PlayerRef, session: &Session, mut held: Held, order: Order, id: u32) {
    let uuid = player.uuid();
    with(|state| {
        if let Some(open) = state.totems.sessions.get_mut(&uuid) {
            open.asked = (order == Order::Ask).then_some(id);
        }
    });
    let Some(entry) = session.list.iter().find(|entry| entry.idol.id == id) else {
        return;
    };
    let own = entry.idol.kind == crate::registry::Kind::Player;
    let mut known = known::read(host, uuid);
    match order {
        Order::Go => return cast::from_menu(host, player, session.hand, id),
        Order::Home => {
            held.home = if held.home == Some(id) { None } else { Some(id) };
            stack::write(host, player, session.hand, held);
            return redraw(host, uuid, Page::Main);
        }
        Order::Ask if own => {
            let lang = lang(uuid);
            for (node, text) in card::texts(lang, entry, true, crate::menu::INNER - 12.0) {
                let _ = server::set(host, uuid, session.token, &node, craftorio_ui::Change::Text(text));
            }
            return;
        }
        Order::Forget if own => known.forget(id),
        Order::Star => known.turn_star(id),
        _ => return redraw(host, uuid, Page::Main),
    }
    if known::write(host, uuid, known) {
        redraw(host, uuid, Page::Main);
    }
}
