//! The charge button and the chooser of levels on the server (`idols-experience-amount`). A press opens the chooser; in
//! creative mode it fills the idol. The chooser's widgets change its levels and its sum without a new tree, so a drag is
//! not lost. The confirm counts anew; the experience goes first, then the fuel, and when the fuel cannot be written the
//! experience comes back.

use super::data::{self, Placed};
use super::state::{settings, with};
use super::travel;
use super::ui::{self, Session};
use crate::charging::Charging;
use crate::config::Mode;
use crate::experience::{self, Offer, Player, Rate};
use crate::fuel::Fuel;
use crate::menu::{Chosen, Page};
use crate::points;
use crate::pour::{self, Ask, SLIDER, SUM, SUM_ENERGY};
use craftorio_ui::{Change, Event, Value, server};
use mod_api::{PlayerRef, ServerHost, SoundSource};

const SOUND: &str = "minecraft:entity.experience_orb.pickup";
const VOLUME: f32 = 0.3;
/// What the chooser says when the confirm takes nothing.
const CHANGED: &str = "craftorio_idols.menu.pour_changed";

/// The player's level and bar.
pub fn player_of(host: &dyn ServerHost, player: PlayerRef) -> Player {
    let experience = player.experience(host);
    experience.map_or(Player::default(), |experience| Player {
        level: experience.level.max(0) as u32,
        progress: experience.progress,
    })
}

/// The button for `player` at `placed`; none where it is not: in emerald mode, and at an idol that needs no fuel.
pub fn charging(host: &dyn ServerHost, player: PlayerRef, placed: &Placed) -> Option<Charging> {
    let settings = settings();
    if settings.fuel != Mode::Experience || settings.free(placed.kind) {
        return None;
    }
    let creative = player.has_infinite_materials(host) == Some(true);
    Some(Charging::new(
        player_of(host, player),
        placed.total(),
        &settings,
        creative,
    ))
}

/// The view that opens: the chooser only while it offers a level, else the list.
pub fn page(host: &dyn ServerHost, player: PlayerRef, placed: &Placed, page: Page) -> Page {
    let offers = charging(host, player, placed).is_some_and(|charging| charging.most() > 0);
    if page == Page::Charge && !offers {
        Page::List
    } else {
        page
    }
}

/// Gives the player a level and the points in its bar.
pub fn set_experience(host: &mut dyn ServerHost, player: PlayerRef, level: u32, bar: u32) -> bool {
    let level = i32::try_from(level).unwrap_or(i32::MAX);
    player.set_experience_levels(host, level) && player.set_experience_points(host, bar as i32)
}

/// Adds `energy` to the idol's rest, with the sound. False when the fuel cannot be written.
fn add(host: &mut dyn ServerHost, placed: &Placed, energy: u32) -> bool {
    let fuel = Fuel {
        rest: placed.fuel.rest.saturating_add(energy),
        ..placed.fuel
    };
    if !placed.write_fuel(host, fuel) {
        return false;
    }
    let middle = placed.pos.map(|at| f64::from(at) + 0.5);
    let _ = placed
        .level
        .play_sound(host, SOUND, middle, SoundSource::Blocks, VOLUME, 1.0);
    true
}

/// The player's chooser of this session: its levels and why.
fn choose(player: u128, pour: Chosen) {
    with(|state| {
        if let Some(open) = state.sessions.get_mut(&player) {
            open.pour = pour;
        }
    });
}

/// The idol of a session and the player, when he may still use its menu.
fn reach(host: &dyn ServerHost, uuid: u128, session: &Session) -> Option<(PlayerRef, Placed)> {
    let player = host.player(uuid)?;
    if !travel::can_leave(host, player, session) {
        return None;
    }
    Some((player, data::read(host, session.level, session.pos)?))
}

/// A press of the charge button in the menu of `session`. Every player who may open the idol may charge it.
pub fn press(host: &mut dyn ServerHost, uuid: u128, session: &Session) {
    let Some((player, placed)) = reach(&*host, uuid, session) else {
        return;
    };
    match charging(&*host, player, &placed).map(|charging| charging.button) {
        Some(Ok(Offer::Fill(energy))) => {
            add(host, &placed, energy);
        }
        Some(Ok(Offer::Levels(_))) => {
            choose(uuid, Chosen { levels: 1, why: None });
            ui::open(uuid, session.level, session.pos, Page::Charge);
        }
        _ => {}
    }
}

/// A widget of the chooser. False when the event is not the chooser's.
pub fn used(host: &mut dyn ServerHost, uuid: u128, session: &Session, event: &Event) -> bool {
    let value = match &event.value {
        Some(Value::Number(value)) => Some(*value),
        _ => None,
    };
    let Some(ask) = pour::ask(&event.node, value, session.pour.levels, session.most) else {
        return false;
    };
    let levels = match ask {
        Ask::Confirm => {
            confirm(host, uuid, session);
            return true;
        }
        Ask::Levels(levels) => levels,
    };
    choose(uuid, Chosen { levels, why: None });
    let player = host.player(uuid).map(|player| player_of(&*host, player));
    let pour = player.and_then(|player| experience::pour(player, levels, Rate::of(&settings())));
    let [first, second] = pour::sum(pour);
    let token = session.token;
    if event.node != SLIDER {
        let _ = server::set(host, uuid, token, SLIDER, Change::Value(Value::Number(levels.into())));
    }
    let _ = server::set(host, uuid, token, SUM, Change::Text(first));
    let _ = server::set(host, uuid, token, SUM_ENERGY, Change::Text(second));
    true
}

/// The confirm: the server counts the most anew, and charges the chosen levels when they still fit.
fn confirm(host: &mut dyn ServerHost, uuid: u128, session: &Session) {
    let Some((player, placed)) = reach(&*host, uuid, session) else {
        return;
    };
    let Some(charging) = charging(&*host, player, &placed) else {
        return;
    };
    let (levels, most) = (session.pour.levels, charging.most());
    if levels > most {
        // his experience or the idol changed: the chooser anew with the new most, or the list
        let why = Some(CHANGED);
        choose(uuid, Chosen { levels: most, why });
        return ui::open(uuid, session.level, session.pos, Page::Charge);
    }
    let now = charging.player;
    let Some(pour) = experience::pour(now, levels, Rate::of(&settings())) else {
        return;
    };
    let Some((after, bar)) = points::take(now.level, now.progress, pour.points) else {
        return;
    };
    if !set_experience(host, player, after, bar) {
        return;
    }
    if !add(host, &placed, pour.energy) {
        set_experience(host, player, now.level, points::in_bar(now.level, now.progress));
        return;
    }
    ui::open(uuid, session.level, session.pos, Page::List);
}
