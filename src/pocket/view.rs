//! The menu of a totem without a block (design D5): its charge and a way to charge it; the straw totem's idol, its price
//! and "Go home"; the wither totem's home and its list of idols with a house in each row (design D10). It uses the
//! panel of the idols' list. Without the game: `game::pocket::menu` sends it.

use super::Kind;
use super::data::Held;
use crate::card::{Seen, card};
use crate::charging::{self, Charging};
use crate::config::{Mode, Settings};
use crate::cost::{Start, blocks_from};
use crate::fit::{Language, fit};
use crate::list::{Entry, Sheet};
use crate::menu::{BAR_ROW, Chosen, DARK, GAP, INNER, SHORT, group, key, label, light, number, row, turn};
use crate::pour;
use crate::registry::Idol;
use craftorio_ui::{Align, BarColor, Kind as Ui, Label, Node, Size, Style};

const HEADER: f32 = 20.0;
const ROOM: f32 = 165.0;
const HEAD: f32 = 16.0;
/// The charge button of emerald mode, and the emerald chooser's nodes.
pub const GEMS: &str = "gems";
pub const GEMS_GO: &str = "gems_go";
pub const GEMS_SUM: &str = "gems_sum";
/// The quick buttons of the emerald chooser and their emeralds; `ALL` is all that fit.
pub const QUICK: [(&str, u32); 4] = [("gems_1", 1), ("gems_5", 5), ("gems_16", 16), ("gems_all", ALL)];
const ALL: u32 = u32::MAX;
/// The straw totem's go button.
pub const GO: &str = "go_home";

/// What a totem's menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    /// The emerald or the levels chooser.
    Charge,
    /// The confirm of a binding to this idol (`confirm.rs`).
    Bind(u32),
}

/// What the menu is drawn from.
pub struct View<'a> {
    pub kind: Kind,
    pub held: Held,
    pub settings: &'a Settings,
    pub lang: Language,
    /// The player's spot.
    pub start: &'a Start,
    /// The straw totem's idol, while it stands; the wither totem's home.
    pub target: Option<&'a Idol>,
    /// The page of the wither totem's list, each with its price.
    pub list: &'a [Entry],
    pub sheet: Sheet,
    /// Experience mode: the charge button.
    pub charging: Option<Charging>,
    /// Emerald mode: the player's emeralds, and whether he is in creative mode.
    pub emeralds: u32,
    pub creative: bool,
    /// The chooser: emeralds or levels; and why the last confirm took nothing.
    pub chosen: Chosen,
}

/// The price of the straw totem's way home from `start`.
pub fn home_price(start: &Start, idol: &Idol, settings: &Settings) -> u32 {
    Kind::Straw.price(crate::cost::cost_from(settings, start, idol), settings)
}

/// The most emeralds that go into a totem with `charge`: as many as fit, and as the player has (all in creative mode).
pub fn gems_most(charge: u32, emeralds: u32, settings: &Settings, creative: bool) -> u32 {
    let fit = super::most(settings).saturating_sub(charge) / settings.emerald.max(1);
    if creative { fit } else { fit.min(emeralds) }
}

/// The emeralds that a press of `node` chooses, from 1 to `most`; none for another node.
pub fn gems_chosen(node: &str, most: u32) -> Option<u32> {
    let wanted = QUICK.iter().find(|(id, _)| *id == node)?.1;
    Some(wanted.clamp(1, most.max(1)))
}

/// The sum line of the emerald chooser.
pub fn gems_sum(count: u32, settings: &Settings) -> Label {
    key(
        "gems_sum",
        vec![number(count), number(count.saturating_mul(settings.emerald))],
    )
}

fn sprite(name: &str) -> Node {
    Node::new(Ui::Icon {
        item: None,
        sprite: Some(format!("craftorio_idols:gui/sprites/{name}")),
    })
    .width(Size::Fixed(HEAD))
    .height(Size::Fixed(HEAD))
}

/// The icon of an idol in the menus: its head, as in the list.
pub fn head(idol: &Idol) -> Node {
    sprite(&format!("style/{}", idol.kind.icon(idol.style)))
}

/// The icon of a totem item.
pub fn item(kind: Kind) -> Node {
    Node::new(Ui::Icon {
        item: Some(kind.item().into()),
        sprite: None,
    })
    .width(Size::Fixed(HEAD))
    .height(Size::Fixed(HEAD))
}

fn column(parts: Vec<Node>, gap: f32) -> Node {
    Node::new(Ui::Column(group(parts, gap, Align::Start)))
}

/// Where the straw totem's idol is: the way there, or its dimension.
fn whereabouts(view: &View, idol: &Idol) -> Label {
    if idol.dimension != view.start.dimension {
        return Label::key(&format!(
            "craftorio_idols.dimension.{}",
            idol.dimension.trim_start_matches("minecraft:")
        ));
    }
    key("blocks", vec![number(blocks_from(view.start, idol))])
}

fn header(view: &View) -> Node {
    let room = INNER - HEAD - GAP;
    let lines = match (view.kind, view.target) {
        (Kind::Straw, Some(idol)) => vec![
            label(fit(view.lang, idol.name.label(), room)),
            label(whereabouts(view, idol)),
        ],
        (Kind::Straw, None) => vec![label(key("totem_unbound", Vec::new())), Node::new(Ui::Spacer)],
        (Kind::Wither, home) => {
            let home = match home {
                Some(idol) => key("totem_home", vec![idol.name.label()]),
                None => key("totem_hint", Vec::new()),
            };
            vec![
                label(key("totem_wither", Vec::new())),
                label(fit(view.lang, home, room)).id("home"),
            ]
        }
    };
    let icon = match (view.kind, view.target) {
        (Kind::Straw, Some(idol)) => head(idol),
        _ => item(view.kind),
    };
    row(vec![icon, column(lines, 1.0).width(Size::Fill(1.0))], HEADER)
}

/// The charge button: emeralds or experience.
fn button(view: &View) -> Node {
    if let Some(charging) = view.charging {
        return charging::button(charging, view.settings);
    }
    let room = gems_most(view.held.charge, view.emeralds, view.settings, view.creative);
    let tooltip = vec![key("totem_gems", Vec::new()), key("totem_kept", Vec::new())];
    let button = Node::new(Ui::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    let button = button.id(GEMS).width(Size::Fill(1.0)).height(Size::Fill(1.0));
    let icon = Node::new(Ui::Icon {
        item: Some("minecraft:emerald".into()),
        sprite: None,
    });
    Node::new(Ui::Stack(group(
        vec![button.tooltip(tooltip).active(room > 0), icon],
        0.0,
        Align::Center,
    )))
    .width(Size::Fixed(BAR_ROW))
    .height(Size::Fixed(BAR_ROW))
}

fn charge(view: &View) -> Node {
    let most = super::most(view.settings).max(1);
    let bar = Node::new(Ui::Progress {
        value: (view.held.charge as f32 / most as f32).min(1.0),
        label: None,
        color: BarColor::Green,
    });
    let text = label(key("totem_charge", vec![number(view.held.charge)])).id("energy");
    let charge = column(vec![text, bar.id("charge").width(Size::Fill(1.0))], GAP).width(Size::Fill(1.0));
    row(vec![button(view), charge], BAR_ROW)
}

/// The straw totem's room: the price home, and the go button; grey with the reason.
fn straw(view: &View) -> Node {
    let mut parts = Vec::new();
    let why = match view.target {
        Some(idol) => {
            let price = home_price(view.start, idol, view.settings);
            let text = match price {
                0 => key("totem_free", Vec::new()),
                _ => key("totem_price", vec![number(price)]),
            };
            parts.push(label(fit(view.lang, text, INNER)));
            (price > view.held.charge).then_some("totem_short")
        }
        None => {
            parts.push(label(fit(view.lang, key("totem_bind_how", Vec::new()), INNER)));
            Some("totem_unbound")
        }
    };
    parts.push(Node::new(Ui::Spacer).height(Size::Fill(1.0)));
    let go = Node::new(Ui::Button {
        label: key("totem_go", Vec::new()),
        style: Style::Normal,
    });
    let mut go = go
        .id(GO)
        .width(Size::Fill(1.0))
        .height(Size::Fixed(20.0))
        .active(why.is_none());
    if let Some(why) = why {
        go = go.tooltip(vec![key(why, Vec::new())]);
    }
    parts.push(go);
    column(parts, GAP)
}

/// The wither totem's list, with a house in each row.
fn list(view: &View) -> Node {
    if view.list.is_empty() {
        return column(vec![label(key("empty", Vec::new()))], 0.0);
    }
    let seen = Seen {
        start: view.start.clone(),
        lang: view.lang,
        total: view.held.charge,
        settings: view.settings,
        home: Some(view.held.home),
    };
    let mut parts: Vec<Node> = view.list.iter().map(|entry| card(&seen, entry, INNER)).collect();
    if view.sheet.of > 1 {
        parts.push(Node::new(Ui::Spacer).height(Size::Fill(1.0)));
        parts.push(turn(view.sheet));
    }
    column(parts, 1.0)
}

/// The emerald chooser.
fn gems(view: &View) -> Node {
    let most = gems_most(view.held.charge, view.emeralds, view.settings, view.creative);
    let count = view.chosen.levels.clamp(1, most.max(1));
    let fits = |text: Label| fit(view.lang, text, INNER);
    let quick = QUICK.iter().map(|(id, gems)| {
        let text = if *gems == ALL {
            key("pour_all", Vec::new())
        } else {
            number(*gems)
        };
        pour::button(id, text, *gems <= most || *gems == ALL).width(Size::Fill(1.0))
    });
    let why = view.chosen.why.map_or(Label::text(""), |why| fits(Label::key(why)));
    let kept = Node::new(Ui::Label {
        text: fits(key("totem_kept", Vec::new())),
        color: DARK,
        shadow: false,
        scale: 1.0,
    });
    let parts = vec![
        label(fits(key("totem_have", vec![number(view.emeralds)]))),
        row(quick.collect(), 20.0),
        label(gems_sum(count, view.settings)).id(GEMS_SUM),
        kept,
        light(why, SHORT).id("why"),
        Node::new(Ui::Spacer).height(Size::Fill(1.0)),
        pour::button(GEMS_GO, key("pour_go", Vec::new()), most > 0).width(Size::Fill(1.0)),
        pour::button("back", key("totem_back", Vec::new()), true).width(Size::Fill(1.0)),
    ];
    column(parts, GAP)
}

/// The widgets of a page, from the panel's inner edge. `Bind` is drawn by `confirm.rs`.
pub fn tree(view: &View, page: Page) -> Node {
    let room = match (page, view.settings.fuel, view.kind) {
        (Page::Charge, Mode::Emeralds, _) => gems(view),
        (Page::Charge, Mode::Experience, _) => {
            pour::levels(view.charging, view.chosen, view.lang, view.settings, "totem_kept")
        }
        (_, _, Kind::Straw) => straw(view),
        (_, _, Kind::Wither) => list(view),
    };
    let parts = vec![
        header(view),
        charge(view),
        room.width(Size::Fixed(INNER)).height(Size::Fixed(ROOM)),
    ];
    column(parts, GAP).width(Size::Fixed(INNER))
}
