//! The open menus: the widgets that each player gets, his clicks on them, and the clicks on the fuel slot that take
//! emeralds out (design D8).

use super::data::{self, Placed, is_emerald};
use super::state::{State, log, settings, with};
use super::{experience, known, land, press, swap, text, travel};
use crate::card;
use crate::charging::BUTTON;
use crate::list::{self, Entry, Sheet};
use crate::menu::{self, Chosen, FUEL, LIST, Page, View};
use crate::registry::{Idol, Kind};
use crate::taker::{Asker, Click, Land, Maker, may_rename, may_take, takes};
use craftorio_ui::{Change, Event, Label, Node, Place, Target, Value, server};
use mod_api::{
    ConsoleLevel, ContainerClickEvent, Flow, LevelRef, MenuReplace, PlayerContainerOpenEvent, PlayerRef, ServerHost,
    Text,
};
use std::sync::Arc;

/// An idol menu that a player has open.
#[derive(Clone)]
pub struct Session {
    pub level: LevelRef,
    /// The lower half.
    pub pos: [i32; 3],
    /// The idol's id in the registry.
    pub id: u32,
    page: Page,
    /// The menu's window: 0 until it is open.
    window: i32,
    /// CUI's token of the widgets; 0 when the player's client has none.
    pub token: u32,
    /// The idols of the page that he sees.
    pub list: Vec<Entry>,
    pub sheet: Sheet,
    /// The player may take emeralds out, and swap the idol.
    pub take: bool,
    /// What he reads when he may not.
    refusal: &'static str,
    /// What the player typed as the new name.
    pub typed: String,
    /// The idol whose row asks whether to forget it.
    pub asked: Option<u32>,
    /// The chooser's levels, and the most that its slider offers.
    pub pour: Chosen,
    pub most: u32,
}

/// Whether the player has the slots of the idol at `at` open now. A session can outlive its menu: nobody tells the mod
/// that a teleport to another level closed it.
pub fn has_open(host: &dyn ServerHost, player: u128, at: (LevelRef, [i32; 3])) -> bool {
    let open = with(|state| {
        let open = state.sessions.get(&player)?;
        (open.page == Page::Fuel && (open.level, open.pos) == at).then_some(open.window)
    });
    let menu = host.player(player).and_then(|player| player.container_menu(host));
    open.is_some() && menu.and_then(|menu| menu.container_id(host)) == open
}

/// What a player reads who may not take emeralds out.
pub fn refusal(maker: Maker, land: Land) -> &'static str {
    match (maker, land) {
        (Maker::World { locked: true }, _) => text::EVERYONE,
        (_, Land::Free) => text::NOT_PLACER,
        _ => text::NOT_TAKER,
    }
}

pub fn asker(host: &dyn ServerHost, player: PlayerRef) -> Asker {
    Asker {
        player: player.uuid(),
        operator: player.permission_level(host).unwrap_or(0) >= 2,
    }
}

/// Opens a view of the idol at `pos` for `player`, after the level's tick: during a player's own turn his menu has no
/// handle.
pub fn open(player: u128, level: LevelRef, pos: [i32; 3], page: Page) {
    with(|state| state.opening.push((player, level, pos, page)));
}

/// After the level's tick: the menus that players closed or opened there.
pub fn tick(host: &mut dyn ServerHost, level: LevelRef) {
    let done = |(_, at): &mut (u128, LevelRef)| *at == level;
    for (player, _) in with(|state| state.closing.extract_if(.., done).collect::<Vec<_>>()) {
        let menu = host.player(player).and_then(|player| player.container_menu(&*host));
        // the list is a menu of the mod, the fuel one of its block
        if !menu.is_some_and(|menu| menu.close_container(host)) {
            host.close_menu(player);
        }
    }
    let here = |(_, at, ..): &mut (u128, LevelRef, [i32; 3], Page)| *at == level;
    for (player, level, pos, page) in with(|state| state.opening.extract_if(.., here).collect::<Vec<_>>()) {
        if let Some((player, placed)) = host.player(player).zip(data::read(&*host, level, pos)) {
            // an admin idol has the list only (the owner, 2026-12-05), and the chooser where it needs fuel
            let page = if placed.kind == Kind::Player || page == Page::Charge {
                page
            } else {
                Page::List
            };
            let page = experience::page(&*host, player, &placed, page);
            show(host, player, &placed, page);
        }
    }
}

/// After the level's tick: the list is no block's menu, so the mod closes it when its player goes away or dies.
pub fn close_left(host: &mut dyn ServerHost, level: LevelRef) {
    let lists: Vec<(u128, Session)> = with(|state| {
        let here = state.sessions.iter().filter(|(_, open)| open.level == level);
        here.filter(|(_, open)| open.page != Page::Fuel && open.window != 0)
            .map(|(player, open)| (*player, open.clone()))
            .collect()
    });
    for (player, open) in lists {
        if host
            .player(player)
            .is_none_or(|handle| !travel::can_leave(&*host, handle, &open))
        {
            host.close_menu(player);
        }
    }
}

/// Opens the menu of a view. Its window.
fn window(host: &mut dyn ServerHost, player: PlayerRef, placed: &Placed, page: Page) -> Option<i32> {
    match page {
        Page::Fuel => {
            placed.grow(host);
            player.open_menu(host, placed.entity).ok().filter(|opened| *opened)?;
            player.container_menu(&*host)?.container_id(&*host)
        }
        Page::List | Page::Charge => {
            let menu = host.menu_keys().into_iter().find(|key| key.id(&*host) == LIST)?;
            let title = Text::translate("block.craftorio_idols.idol", Vec::new());
            let opened = player.open_mod_menu(host, menu, title, Vec::new(), Some(placed.pos), MenuReplace::InPlace);
            opened.ok().flatten()
        }
    }
}

/// What a player's open menu of this idol keeps in its next view: the name that he typed and did not save yet, the
/// page of the list, and the chooser's levels.
fn kept(player: u128, id: u32) -> (String, usize, Chosen) {
    let kept = |state: &mut State| {
        let open = state.sessions.get(&player).filter(|open| open.id == id)?;
        Some((open.typed.clone(), open.sheet.number, open.pour))
    };
    with(kept).unwrap_or_default()
}

/// The widgets of a view at `placed` for `player`, and the page of the list in them. `take`: he may swap.
fn tree(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    placed: &Placed,
    entry: &Idol,
    page: Page,
    take: bool,
) -> (Node, Vec<Entry>, Sheet, u32) {
    let uuid = player.uuid();
    let known = known::read(host, uuid);
    let settings = settings();
    let mut list = with(|state| {
        let lang = state.langs.get(&uuid).copied().unwrap_or_default();
        list::entries(&state.registry, &settings, &known, entry, lang)
    });
    let price = swap::price_of(&*host, player);
    let (typed, number, pour) = kept(uuid, entry.id);
    let charging = experience::charging(&*host, player, placed);
    let sheet = Sheet::cut(&mut list, number);
    let view = View {
        source: entry,
        typed: &typed,
        rename: may_rename(entry, asker(&*host, player), settings.rename_by),
        fuel: placed.kind == Kind::Player,
        total: placed.total(),
        emeralds: placed.fuel.emeralds,
        lang: with(|state| state.langs.get(&uuid).copied().unwrap_or_default()),
        list: &list,
        sheet,
        settings: &settings,
        price,
        refusal: swap::refusal(take, price),
        charging,
        pour,
    };
    let most = charging.map_or(0, |charging| charging.most());
    (menu::tree(&view, page), list, sheet, most)
}

/// Puts the widgets on the open menu of a session.
fn attach(host: &mut dyn ServerHost, player: u128, session: &mut Session, tree: Node) {
    let handler: server::Handler = Arc::new(|host: &mut dyn ServerHost, player, event: &Event| {
        press::used(host, player, event);
    });
    let place = Place::inside(menu::EDGE[0], menu::EDGE[1]);
    let target = Target::menu(session.page.menu());
    let (owner, window) = (crate::NAMESPACE, Some(session.window));
    match server::attach(host, player, owner, window, target, place, 0.0, tree, Some(handler)) {
        Ok(token) => session.token = token,
        Err(why) => log(
            host,
            ConsoleLevel::Error,
            &format!("the menu of an idol has no widgets: {why:?}"),
        ),
    }
}

/// Shows a player why he cannot swap, in the menu: it covers the action bar.
pub fn say(host: &mut dyn ServerHost, player: u128, why: &str) {
    if let Some(session) = with(|state| state.sessions.get(&player).cloned()) {
        let _ = server::set(host, player, session.token, "why", Change::Text(Label::key(why)));
    }
}

/// Something in the player's view changed: his price, or his list.
pub fn redraw(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let Some(mut session) = with(|state| state.sessions.get(&uuid).cloned()) else {
        return;
    };
    let Some(placed) = data::read(&*host, session.level, session.pos) else {
        return;
    };
    let entry = placed.entry(host);
    let (tree, list, sheet, most) = tree(host, player, &placed, &entry, session.page, session.take);
    let _ = server::close(host, uuid, session.token);
    (session.list, session.sheet, session.asked, session.most) = (list, sheet, None, most);
    attach(host, uuid, &mut session, tree);
    with(|state| state.sessions.insert(uuid, session));
}

/// Opens a view at `placed` for `player`, with its widgets.
fn show(host: &mut dyn ServerHost, player: PlayerRef, placed: &Placed, page: Page) {
    let uuid = player.uuid();
    let entry = placed.entry(host);
    let land = land::of(host, &entry.dimension, entry.pos);
    let asker = asker(&*host, player);
    let take = may_take(entry.kind, placed.maker(), land, asker);
    let (tree, list, sheet, most) = tree(host, player, placed, &entry, page, take);
    let (typed, _, pour) = kept(uuid, entry.id);
    let mut session = Session {
        level: placed.level,
        pos: placed.pos,
        id: entry.id,
        page,
        window: 0,
        token: 0,
        list,
        sheet,
        take,
        refusal: refusal(placed.maker(), land),
        typed,
        asked: None,
        pour,
        most,
    };
    // before the menu opens: the session says who may take the emeralds
    let old = with(|state| state.sessions.insert(uuid, session.clone()));
    if let Some(old) = old {
        let _ = server::close(host, uuid, old.token);
        swap::closed(host, uuid, &old);
    }
    let Some(window) = window(host, player, placed, page) else {
        with(|state| state.sessions.remove(&uuid));
        return;
    };
    session.window = window;
    attach(host, uuid, &mut session, tree);
    with(|state| state.sessions.insert(uuid, session));
}

/// `player_container_open`: a fuel menu that this mod did not open gives nothing out.
pub fn opened(host: &mut dyn ServerHost, event: &PlayerContainerOpenEvent<'_>) {
    // the window is 0 while `show` opens the menu
    let mine = |state: &mut State| state.sessions.get(&event.player).is_some_and(|open| open.window == 0);
    let fuel = event.menu == FUEL && !with(mine);
    if let Some((level, pos)) = host.level(event.dimension).zip(event.pos).filter(|_| fuel) {
        open(event.player, level, pos, Page::Fuel);
    }
}

/// `player_container_close` (the fuel) and `menu_closed` (the list, by its window): the session of the closed view
/// goes, not the one of the view that took its place.
pub fn closed(host: &mut dyn ServerHost, player: u128, list: Option<i32>) {
    let gone = with(|state| {
        let open = state.sessions.get(&player)?;
        let same = match list {
            Some(window) => open.window == window,
            None => open.page == Page::Fuel && open.window != 0,
        };
        same.then(|| state.sessions.remove(&player)).flatten()
    });
    if let Some(session) = gone {
        let _ = server::close(host, player, session.token);
        swap::closed(host, player, &session);
    }
}

/// The idol's energy changed: the bar, the charge button and the list of each open menu follow.
pub fn refresh(host: &mut dyn ServerHost, placed: &Placed) {
    let open: Vec<(u128, Session)> = with(|state| {
        let here = |session: &Session| session.level == placed.level && session.pos == placed.pos;
        let sessions = state.sessions.iter().filter(|(_, session)| here(session));
        sessions.map(|(player, session)| (*player, session.clone())).collect()
    });
    let total = placed.total();
    let emeralds = Label::text(&placed.fuel.emeralds.to_string());
    let (label, value) = menu::energy(total, &settings());
    for (player, session) in open {
        // a full idol greys the button; his tooltip and the chooser he sees anew at his next view
        let handle = host.player(player);
        let charging = handle.and_then(|handle| experience::charging(&*host, handle, placed));
        let mut set = |node: &str, change| {
            let _ = server::set(host, player, session.token, node, change);
        };
        set("energy", Change::Text(label.clone()));
        set("count", Change::Text(emeralds.clone()));
        set("charge", Change::Value(Value::Number(value.into())));
        if let Some(charging) = charging {
            set(BUTTON, Change::Active(charging.button.is_ok()));
        }
        for entry in &session.list {
            for part in card::parts(entry.idol.id) {
                set(&part, Change::Active(entry.cost <= total));
            }
        }
    }
}

/// `container_click`: a click that takes emeralds out, by a player who may not, changes nothing.
pub fn click(host: &mut dyn ServerHost, event: &mut ContainerClickEvent<'_>) -> Flow {
    if event.window == 0 {
        return Flow::Continue;
    }
    let session = with(|state| state.sessions.get(&event.player).cloned());
    let Some(session) = session.filter(|open| open.page == Page::Fuel && open.window == event.window) else {
        // another container; or an idol's, opened by something else, until `show` knows the player
        let idol = with(|state| state.opening.iter().any(|(player, ..)| *player == event.player));
        return if idol { cancel(event) } else { Flow::Continue };
    };
    if swap::click(host, event, &session) {
        return cancel(event);
    }
    let slot = data::read(&*host, session.level, session.pos);
    let slot = slot.and_then(|placed| placed.entity.item_slot(&*host, 0).ok().flatten());
    let same_on_cursor = event.carried.is_some_and(|carried| {
        is_emerald(carried) && slot.as_ref().is_none_or(|stack| carried.is_stackable_with(stack))
    });
    let takes = takes(Click {
        slot: event.slot,
        mode: event.mode,
        same_on_cursor,
    });
    if !takes || slot.is_none() || session.take {
        return Flow::Continue;
    }
    if let Some(player) = host.player(event.player) {
        text::tell(host, player, session.refusal);
    }
    cancel(event)
}

fn cancel(event: &mut ContainerClickEvent<'_>) -> Flow {
    event.cancelled = true;
    Flow::Cancel
}
