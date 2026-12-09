//! The chooser of levels (design D3 of `idols-experience-amount`): a third view, in the room of the list. The player sets
//! how many of his levels go into the idol, sees what they give, and confirms. Without the game: `game::experience`
//! answers its widgets.

use crate::charging::Charging;
use crate::config::Settings;
use crate::experience::{self, Pour, Rate};
use crate::fit::{Language, fit};
use crate::menu::{Chosen, GAP, INNER, SHORT, View, group, key, label, light, number, row};
use craftorio_ui::{Align, Kind, Label, Node, Size, Style};

/// The slider of the levels.
pub const SLIDER: &str = "pour";
/// The confirm.
pub const GO: &str = "pour_go";
/// The node of the sum, and of its second line.
pub const SUM: &str = "sum";
pub const SUM_ENERGY: &str = "sum_energy";
/// The quick buttons: their nodes and their levels; `ALL` is all that fit.
pub const QUICK: [(&str, u32); 4] = [("pour_1", 1), ("pour_5", 5), ("pour_10", 10), ("pour_all", ALL)];
const ALL: u32 = u32::MAX;
/// One level less and one more.
pub const LESS: &str = "pour_less";
pub const MORE: &str = "pour_more";

/// A button of the chooser's height.
const BUTTON: f32 = 20.0;
/// The line that says that experience stays in the idol.
const KEPT: u32 = 0xFF60_6060;

/// What a press of a widget of the chooser asks for: a number of levels, or the confirm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Levels(u32),
    Confirm,
}

/// What the node `node` asks for, when the player has `chosen` levels and the chooser offers at most `most`. `value` is
/// the slider's. Levels are always from 1 to `most`; none for a node of another view.
pub fn ask(node: &str, value: Option<f64>, chosen: u32, most: u32) -> Option<Ask> {
    let levels = match node {
        GO => return Some(Ask::Confirm),
        SLIDER => value?.round().max(0.0) as u32,
        LESS => chosen.saturating_sub(1),
        MORE => chosen.saturating_add(1),
        _ => QUICK.iter().find(|(id, _)| *id == node).map(|(_, levels)| *levels)?,
    };
    Some(Ask::Levels(levels.clamp(1, most.max(1))))
}

/// The two lines of the sum: "Levels: N = points: P" and "= energy: E".
pub fn sum(pour: Option<Pour>) -> [Label; 2] {
    let pour = pour.unwrap_or(Pour {
        levels: 0,
        points: 0,
        energy: 0,
    });
    [
        key("pour_sum", vec![number(pour.levels), number(pour.points)]),
        key("pour_sum_energy", vec![number(pour.energy)]),
    ]
}

/// A button of the chooser.
pub fn button(id: &str, text: Label, active: bool) -> Node {
    let button = Node::new(Kind::Button {
        label: text,
        style: Style::Normal,
    });
    button.id(id).active(active).height(Size::Fixed(BUTTON))
}

/// The chooser's widgets, in the room of the list.
pub fn chooser(view: &View) -> Node {
    levels(view.charging, view.pour, view.lang, view.settings, "charge_kept")
}

/// The chooser of levels for an idol or a totem: `kept` is the line that says where experience stays. At a most of 1
/// it has no slider and no quick buttons: a slider of one value has no range.
pub fn levels(charging: Option<Charging>, chosen: Chosen, lang: Language, settings: &Settings, kept: &str) -> Node {
    let Some(charging) = charging else {
        return Node::new(Kind::Spacer);
    };
    let most = charging.most();
    let levels = chosen.levels.clamp(1, most.max(1));
    let pour = experience::pour(charging.player, levels, Rate::of(settings));
    let [first, second] = sum(pour);
    let fits = |text: Label| fit(lang, text, INNER);
    let mut parts = vec![label(fits(key("charge_levels", vec![number(charging.player.level)])))];
    if most > 1 {
        let slider = Node::new(Kind::Slider {
            label: key("pour_levels", Vec::new()),
            min: 1.0,
            max: f64::from(most),
            step: 1.0,
            value: f64::from(levels),
        });
        let slider = slider.id(SLIDER).width(Size::Fill(1.0)).height(Size::Fixed(BUTTON));
        let less = button(LESS, Label::text("-"), true).width(Size::Fixed(BUTTON));
        let more = button(MORE, Label::text("+"), true).width(Size::Fixed(BUTTON));
        parts.push(row(vec![less, slider, more], BUTTON));
        let quick = QUICK.iter().map(|(id, levels)| {
            let text = match *levels {
                ALL => key("pour_all", Vec::new()),
                levels => number(levels),
            };
            button(id, text, *levels <= most || *levels == ALL).width(Size::Fill(1.0))
        });
        parts.push(row(quick.collect(), BUTTON));
    }
    parts.push(label(first).id(SUM));
    parts.push(label(second).id(SUM_ENERGY));
    let kept = Node::new(Kind::Label {
        text: fits(key(kept, Vec::new())),
        color: KEPT,
        shadow: false,
        scale: 1.0,
    });
    parts.push(kept);
    let why = chosen.why.map_or(Label::text(""), |why| fits(Label::key(why)));
    parts.push(light(why, SHORT).id("why"));
    parts.push(Node::new(Kind::Spacer).height(Size::Fill(1.0)));
    parts.push(button(GO, key("pour_go", Vec::new()), most > 0).width(Size::Fill(1.0)));
    parts.push(button("back", key("back", Vec::new()), true).width(Size::Fill(1.0)));
    Node::new(Kind::Column(group(parts, GAP, Align::Start)))
}
