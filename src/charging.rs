//! The widgets of the fuel in the bar's row of an idol's menu: the button that opens the fuel view, and in experience
//! mode the charge button left of the bar (design D1 of `idols-experience-amount`). The client's hint over the fuel slot
//! in experience mode is here too.

use crate::config::{Mode, Settings};
use crate::experience::{self, Grey, Offer, Player, Rate};
use crate::menu::{self, BAR_ROW, View, WHITE, group, key, light, number};
use crate::registry::Kind as Idols;
use crate::taker::FUEL_SLOT;
use craftorio_ui::{Align, Kind, Label, Node, Size, Style};

/// The charge button for a player at an idol: what a press does, or why it is grey, and his experience.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Charging {
    pub button: Result<Offer, Grey>,
    pub player: Player,
    pub creative: bool,
}

impl Charging {
    /// The button of `player` at an idol with `total` energy.
    pub fn new(player: Player, total: u32, settings: &Settings, creative: bool) -> Charging {
        let button = experience::button(player, total, Rate::of(settings), creative);
        Charging {
            button,
            player,
            creative,
        }
    }

    /// The most levels that the chooser offers; 0 when it offers none.
    pub fn most(&self) -> u32 {
        match self.button {
            Ok(Offer::Levels(most)) => most,
            _ => 0,
        }
    }
}

/// The node of the charge button.
pub const BUTTON: &str = "experience";

/// A square button of the bar's row: `item` as its icon, with `count` in its corner.
fn square(id: &str, item: &str, count: Option<u32>, tooltip: Vec<Label>, active: bool) -> Node {
    let button = Node::new(Kind::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    let button = button.id(id).width(Size::Fill(1.0)).height(Size::Fill(1.0));
    let icon = Node::new(Kind::Icon {
        item: Some(item.into()),
        sprite: None,
    });
    let mut parts = vec![button.tooltip(tooltip).active(active), icon];
    if let Some(count) = count {
        let count = light(number(count), WHITE).id("count");
        let corner = vec![Node::new(Kind::Spacer).height(Size::Fill(1.0)), count];
        let corner = Node::new(Kind::Column(group(corner, 0.0, Align::End)));
        parts.push(corner.width(Size::Fill(1.0)).height(Size::Fill(1.0)));
    }
    Node::new(Kind::Stack(group(parts, 0.0, Align::Center)))
        .width(Size::Fixed(BAR_ROW))
        .height(Size::Fixed(BAR_ROW))
}

/// The button that opens the fuel view: the emeralds in the slot. In experience mode, while the slot has none, the idol
/// itself: the view is then only the swap's.
pub fn opener(view: &View) -> Node {
    if view.settings.fuel == Mode::Experience && view.emeralds == 0 {
        let tooltip = vec![key("swap", Vec::new())];
        return square("fuel", Idols::Player.block(), None, tooltip, true);
    }
    let tooltip = match view.settings.fuel {
        Mode::Emeralds => key("fuel", Vec::new()),
        Mode::Experience => key("swap", Vec::new()),
    };
    square("fuel", "minecraft:emerald", Some(view.emeralds), vec![tooltip], true)
}

/// The charge button: the player's levels, what his top level gives, why the button is grey, and that experience stays
/// in the idol.
pub fn button(charging: Charging, settings: &Settings) -> Node {
    let mut tooltip = vec![key("charge", Vec::new())];
    if !charging.creative {
        let player = charging.player;
        tooltip.push(key("charge_levels", vec![number(player.level)]));
        if let Some(top) = experience::pour(player, 1, Rate::of(settings)) {
            tooltip.push(key("charge_level", vec![number(top.points), number(top.energy)]));
        }
    }
    let grey = match charging.button {
        Err(Grey::Full) => Some("charge_full"),
        Err(Grey::NoWhole) => Some("charge_whole"),
        Err(Grey::TooLittle) => Some("charge_short"),
        Ok(_) => None,
    };
    tooltip.extend(grey.map(|grey| key(grey, Vec::new())));
    tooltip.push(key("charge_kept", Vec::new()));
    square(
        BUTTON,
        "minecraft:experience_bottle",
        None,
        tooltip,
        charging.button.is_ok(),
    )
}

/// What the fuel view says under the way back: what the fuel is worth.
pub fn worth(settings: &Settings) -> Label {
    match settings.fuel {
        Mode::Emeralds => key("emerald", vec![number(settings.emerald)]),
        Mode::Experience => key(
            "emerald_xp",
            vec![number(settings.experience_per_emerald), number(settings.emerald)],
        ),
    }
}

/// The tooltip of a row's cost.
pub fn cost(cost: u32, settings: &Settings) -> Label {
    match settings.fuel {
        Mode::Emeralds => key("cost", vec![number(cost), number(settings.emerald)]),
        Mode::Experience => key(
            "cost_xp",
            vec![
                number(cost),
                number(settings.experience_per_emerald),
                number(settings.emerald),
            ],
        ),
    }
}

/// Where the fuel slot is on the panel in experience mode.
fn slot() -> [f32; 2] {
    let at = menu::fuel_layout(Mode::Experience).grids[FUEL_SLOT as usize].at;
    [at[0], at[1]]
}

/// On the client in experience mode: what a player reads over the fuel slot.
pub fn slot_hint([x, y]: [f32; 2]) -> Option<&'static str> {
    let [left, top] = slot();
    let over = (left - 1.0..left + 17.0).contains(&x) && (top - 1.0..top + 17.0).contains(&y);
    over.then_some("craftorio_idols.menu.old_emeralds")
}
