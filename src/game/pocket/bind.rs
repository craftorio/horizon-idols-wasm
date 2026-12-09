//! Binding a straw totem at an idol (design D3): a right-click asks through a confirm screen; only the confirm binds,
//! after the server checks anew that the totem, the idol and the player are where they were.

use super::super::data;
use super::super::state::with;
use super::super::{known, text, travel};
use super::menu::{Session, open};
use super::stack;
use crate::pocket::Kind;
use crate::pocket::confirm::{self, Ask};
use crate::pocket::view::Page;
use mod_api::{BlockClick, InteractionResult, PlayerRef, ServerHost, SoundSource};

const SOUND: &str = "minecraft:block.respawn_anchor.set_spawn";

/// A right-click on an idol with a straw totem: the idol is learned, and the screen asks. None when the item is no
/// straw totem: the idol acts as it does for other items.
pub fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
    let totem = click.stack.and_then(|stack| stack::read(&*host, stack))?;
    if totem.kind != Kind::Straw {
        return None;
    }
    let player = host.player(click.player)?;
    let level = player.level(&*host)?;
    let mut placed = data::read(&*host, level, click.pos)?;
    let entry = placed.entry(host);
    placed.stock(host);
    known::learn(host, player, &entry);
    match confirm::ask(totem.held.bound, &entry) {
        Ask::Nobody => text::tell(host, player, confirm::NOBODY),
        Ask::Same => text::tell(host, player, confirm::SAME),
        Ask::Screen => open(click.player, click.hand, Page::Bind(entry.id)),
    }
    Some(InteractionResult::Success)
}

/// "Bind": the totem in the same hand, the idol still standing and near.
pub fn confirm(host: &mut dyn ServerHost, player: PlayerRef, session: &Session) {
    let uuid = player.uuid();
    let Page::Bind(id) = session.page else { return };
    let Some(now) = stack::in_hand(&*host, player, session.hand).filter(|now| now.kind == Kind::Straw) else {
        return host.close_menu(uuid);
    };
    let Some(idol) = with(|state| state.registry.get(id).cloned()) else {
        text::tell(host, player, text::GONE);
        return host.close_menu(uuid);
    };
    let near = player.entity().position(&*host).is_some_and(|at| {
        let squares: f64 = (0..3).map(|i| (at[i] - f64::from(idol.pos[i]) - 0.5).powi(2)).sum();
        squares <= travel::REACH * travel::REACH
    });
    let here = player
        .level(&*host)
        .is_some_and(|level| level.dimension_id() == idol.dimension);
    if !near || !here || !travel::stands(&*host, &idol) {
        text::tell(host, player, text::GONE);
        return host.close_menu(uuid);
    }
    let mut held = now.held;
    held.bound = Some(id);
    if stack::write(host, player, session.hand, held) {
        let _ = player.play_sound(host, SOUND, SoundSource::Players, 0.3, 1.0);
    }
    host.close_menu(uuid);
}
