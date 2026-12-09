//! The idol's menu (design D8). It has three views, each on a menu type with a panel of the same size: the list of
//! idols, the fuel with its slot and the player's inventory, and in experience mode the chooser of levels (`pour.rs`) on
//! the list's type. The list has no slots that a player can reach, so no key and no click moves an item there. Without the game: `game::ui` opens the views and sends their widgets.

use crate::card::{Seen, card};
use crate::charging::{self, Charging};
use crate::config::{Mode, Settings};
use crate::fit::{Language, fit};
use crate::fuel::SLOT;
use crate::list::{Entry, Sheet};
use crate::name::{LONGEST, Name};
use crate::pour;
use crate::registry::Idol;
use crate::swap::Price;
use craftorio_ui::menu::{MenuLayout, SLOT as FRAME, SlotGrid};
use craftorio_ui::{Align, BarColor, Group, Kind, Label, Node, Size, Style};
use mod_api::{DrawContext, ItemKey};

/// The menu types of the two views (`data/craftorio_idols/horizon/menu/`): the fuel is the block's container.
pub const FUEL: &str = "craftorio_idols:idol";
pub const LIST: &str = "craftorio_idols:list";

/// What an idol's menu shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    List,
    Fuel,
    /// The chooser of levels (`idols-experience-amount`).
    Charge,
}

impl Page {
    pub fn menu(self) -> &'static str {
        match self {
            Page::List | Page::Charge => LIST,
            Page::Fuel => FUEL,
        }
    }
}

/// The panel is as wide as vanilla's inventory (the owner, 2026-12-04), and the widgets are as wide as its slots.
const WIDTH: f32 = 176.0;
/// The panel's edge around the widgets: the frames of the slots start there.
pub const EDGE: [f32; 2] = [7.0, 6.0];
pub const INNER: f32 = WIDTH - 2.0 * EDGE[0];
const HEADER: f32 = 20.0;
/// The button beside the name field.
const OK: f32 = 24.0;
pub const BAR_ROW: f32 = 18.0;
/// The room under the energy, down to the panel's edge.
const ROOM: f32 = 165.0;
pub const GAP: f32 = 3.0;
/// The row under the idols that turns the pages, and its buttons.
const TURN: f32 = 14.0;
/// A vanilla label on a panel, and on a button.
pub const DARK: u32 = 0xFF40_4040;
pub const WHITE: u32 = 0xFFFF_FFFF;

/// Where the two slots of the swap are, under the way back and the line about the emeralds: an idol goes into the left
/// one and the old one comes out of the right one, with an arrow between them.
const SWAP: f32 = 86.0;
const IN: [f32; 2] = [EDGE[0] + 1.0, SWAP];
const ARROW: [f32; 2] = [IN[0] + FRAME + 4.0, SWAP + 1.0];
const ARROW_WIDTH: f32 = 22.0;
const OUT: [f32; 2] = [ARROW[0] + ARROW_WIDTH + 5.0, SWAP];
/// A slot's own colour, and the same with the idol under it still to see.
const GREY: u32 = 0xFF8B_8B8B;
const VEIL: u32 = 0xA08B_8B8B;
/// The anvil's colours of a price.
const ENOUGH: u32 = 0xFF80_FF20;
pub const SHORT: u32 = 0xFFFF_6060;
const HEIGHT: f32 = 222.0;
/// Far out of every window: where the list's slots are.
const AWAY: f32 = -10_000.0;

/// The panel of the list: no slot that a player can see or reach.
pub fn list_layout() -> MenuLayout {
    MenuLayout {
        width: WIDTH,
        height: HEIGHT,
        grids: vec![SlotGrid {
            at: [AWAY, AWAY],
            columns: 9,
            count: 9,
        }],
        inventory: [AWAY, AWAY],
    }
}

/// The panel of the fuel: the slot under the header, the two of the swap, the player's inventory at the bottom. The fuel
/// slot is left of the bar in emerald mode, and right of it in experience mode (design D2 of `idols-experience-amount`).
pub fn fuel_layout(mode: Mode) -> MenuLayout {
    let x = match mode {
        Mode::Emeralds => IN[0],
        Mode::Experience => EDGE[0] + INNER - FRAME + 1.0,
    };
    MenuLayout {
        width: WIDTH,
        height: HEIGHT,
        grids: [[x, EDGE[1] + HEADER + GAP + 1.0], IN, OUT]
            .map(|at| SlotGrid {
                at,
                columns: 1,
                count: 1,
            })
            .to_vec(),
        inventory: [EDGE[0] + 1.0, 140.0],
    }
}

/// The arrow between the slots of the swap, as the furnace has one, and a pale idol in the first one: what goes in.
pub fn draw_swap(draw: &mut dyn DrawContext, [x, y]: [f32; 2], idol: Option<ItemKey>) {
    let [left, top] = [x + ARROW[0], y + ARROW[1]];
    draw.fill([left, top + 6.0, ARROW_WIDTH - 8.0, 3.0], GREY);
    for column in 0..8 {
        let half = 7.0 - column as f32;
        let at = left + ARROW_WIDTH - 8.0 + column as f32;
        draw.fill([at, top + 7.0 - half, 1.0, 2.0 * half + 1.0], GREY);
    }
    let at = [x + IN[0], y + IN[1]];
    if idol.is_some_and(|idol| draw.item(idol, at, 16.0)) {
        draw.fill([at[0], at[1], 16.0, 16.0], VEIL);
    }
}

/// What a player reads over the empty slots of the swap and the arrow.
pub fn swap_hint([x, y]: [f32; 2]) -> Option<&'static str> {
    let over = |from: f32, to: f32| (from - 1.0..to).contains(&x) && (SWAP - 1.0..SWAP + FRAME - 1.0).contains(&y);
    if over(IN[0], OUT[0] - 3.0) {
        return Some("craftorio_idols.menu.swap_in");
    }
    over(OUT[0], OUT[0] + FRAME - 1.0).then_some("craftorio_idols.menu.swap_out")
}

/// What the menu shows.
pub struct View<'a> {
    /// The player may rename the idol.
    pub rename: bool,
    /// The idol has a fuel slot.
    pub fuel: bool,
    /// The idol's energy.
    pub total: u32,
    /// The emeralds in its slot.
    pub emeralds: u32,
    /// The idol the player stands at.
    pub source: &'a Idol,
    /// The new name that he typed and did not save yet.
    pub typed: &'a str,
    pub lang: Language,
    /// The idols of the page.
    pub list: &'a [Entry],
    pub sheet: Sheet,
    pub settings: &'a Settings,
    /// What a swap costs him.
    pub price: Option<Price>,
    /// Why he cannot swap.
    pub refusal: Option<&'static str>,
    /// The charge button: where the idol needs fuel, in experience mode.
    pub charging: Option<Charging>,
    /// What the chooser of levels shows.
    pub pour: Chosen,
}

/// The chooser's levels, and why the last confirm took nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Chosen {
    pub levels: u32,
    pub why: Option<&'static str>,
}

pub fn key(name: &str, args: Vec<Label>) -> Label {
    Label::key_with(&format!("craftorio_idols.menu.{name}"), args)
}

pub fn number(n: u32) -> Label {
    Label::text(&n.to_string())
}

pub fn label(text: Label) -> Node {
    Node::new(Kind::Label {
        text,
        color: DARK,
        shadow: false,
        scale: 1.0,
    })
}

/// A text on a button.
pub fn light(text: Label, color: u32) -> Node {
    Node::new(Kind::Label {
        text,
        color,
        shadow: true,
        scale: 1.0,
    })
}

pub fn group(children: Vec<Node>, gap: f32, align: Align) -> Group {
    Group {
        children,
        gap,
        padding: 0.0,
        align,
    }
}

pub fn row(children: Vec<Node>, height: f32) -> Node {
    Node::new(Kind::Row(group(children, GAP, Align::Center)))
        .width(Size::Fill(1.0))
        .height(Size::Fixed(height))
}

/// The label over the charge bar, and the bar's value.
pub fn energy(total: u32, settings: &Settings) -> (Label, f32) {
    let most = (SLOT * settings.emerald) as f32;
    (key("energy", vec![number(total)]), (total as f32 / most).min(1.0))
}

fn header(view: &View) -> Node {
    let name = &view.source.name;
    if !view.rename {
        return row(vec![label(fit(view.lang, name.label(), INNER))], HEADER);
    }
    let value = match name {
        _ if !view.typed.is_empty() => view.typed.to_owned(),
        Name::Text { text } => text.clone(),
        Name::Key { .. } => String::new(),
    };
    let width = INNER - OK - GAP;
    let field = Node::new(Kind::TextField {
        value,
        max_length: LONGEST,
        // a text field has an edge of 4 pixels
        hint: Some(fit(view.lang, name.label(), width - 8.0)),
    });
    let button = Node::new(Kind::Button {
        label: Label::text("OK"),
        style: Style::Normal,
    });
    let button = button
        .id("rename")
        .width(Size::Fixed(OK))
        .tooltip(vec![key("rename", Vec::new())]);
    row(vec![field.id("name").width(Size::Fixed(width)), button], HEADER)
}

fn list(view: &View) -> Node {
    if view.list.is_empty() {
        return Node::new(Kind::Column(group(
            vec![label(key("empty", Vec::new()))],
            0.0,
            Align::Start,
        )));
    }
    let seen = Seen::of(view);
    let mut parts: Vec<Node> = view.list.iter().map(|entry| card(&seen, entry, INNER)).collect();
    if view.sheet.of > 1 {
        // at the bottom, also under a short page
        parts.push(Node::new(Kind::Spacer).height(Size::Fill(1.0)));
        parts.push(turn(view.sheet));
    }
    Node::new(Kind::Column(group(parts, 1.0, Align::Start)))
}

/// The page before, the number of this one, and the next one.
pub fn turn(sheet: Sheet) -> Node {
    let button = |id: &str, sign: &str, active: bool| {
        let button = Node::new(Kind::Button {
            label: Label::text(""),
            style: Style::Normal,
        });
        let button = button.id(id).width(Size::Fill(1.0)).height(Size::Fill(1.0));
        let sign = light(Label::text(sign), if active { WHITE } else { GREY });
        Node::new(Kind::Stack(group(
            vec![button.active(active), sign],
            0.0,
            Align::Center,
        )))
        .width(Size::Fixed(HEADER))
        .height(Size::Fixed(TURN))
    };
    let space = || Node::new(Kind::Spacer).width(Size::Fill(1.0));
    let number = Label::text(&format!("{} / {}", sheet.number + 1, sheet.of));
    let parts = vec![
        button("before", "<", sheet.number > 0),
        space(),
        label(number),
        space(),
        button("next", ">", sheet.number + 1 < sheet.of),
    ];
    row(parts, TURN)
}

/// The row of the swap: the price beside the second slot, in the anvil's colours.
fn swap(view: &View) -> Node {
    let slots = OUT[0] - 1.0 + FRAME - EDGE[0];
    let mut parts = vec![Node::new(Kind::Spacer).width(Size::Fixed(slots))];
    if let Some(price) = view.price {
        let colour = if price.enough { ENOUGH } else { SHORT };
        parts.push(light(key("levels", vec![number(price.levels)]), colour).id("levels"));
    }
    row(parts, BAR_ROW)
}

/// What the fuel is worth; in experience mode, with what the slot still does.
fn worth(view: &View) -> Node {
    let settings = view.settings;
    let worth = label(fit(view.lang, charging::worth(settings), INNER));
    match settings.fuel {
        Mode::Emeralds => worth,
        Mode::Experience => worth.tooltip(vec![key("old_emeralds", Vec::new())]),
    }
}

/// Under the energy in the fuel view: the way back, what an emerald is worth, and the swap.
fn fuel(view: &View) -> Node {
    let back = Node::new(Kind::Button {
        label: key("back", Vec::new()),
        style: Style::Normal,
    });
    let why = view.refusal.map_or(Label::text(""), Label::key);
    let parts = vec![
        back.id("back").width(Size::Fixed(INNER)),
        worth(view),
        swap(view),
        light(why, SHORT).id("why"),
        Node::new(Kind::Spacer).height(Size::Fill(1.0)),
        label(Label::key("container.inventory")),
    ];
    Node::new(Kind::Column(group(parts, GAP, Align::Start))).height(Size::Fixed(ROOM - 78.0))
}

/// The widgets of a view, from the panel's inner edge.
pub fn tree(view: &View, page: Page) -> Node {
    let (text, value) = energy(view.total, view.settings);
    let bar = Node::new(Kind::Progress {
        value,
        label: None,
        color: BarColor::Green,
    });
    let charge = Node::new(Kind::Column(group(
        vec![label(text).id("energy"), bar.id("charge").width(Size::Fill(1.0))],
        GAP,
        Align::Start,
    )));
    let charge = charge.width(Size::Fill(1.0));
    let button = view.charging.map(|charging| charging::button(charging, view.settings));
    let room = match page {
        Page::List => list(view).height(Size::Fixed(ROOM)),
        Page::Charge => pour::chooser(view).height(Size::Fixed(ROOM)),
        Page::Fuel => fuel(view),
    };
    let space = || Node::new(Kind::Spacer).width(Size::Fixed(BAR_ROW));
    let bar = match (view.fuel, button) {
        // an idol without a slot that needs no fuel: its list alone
        (false, None) => {
            let room = list(view).height(Size::Fixed(ROOM + BAR_ROW + GAP));
            let parts = vec![header(view), room.width(Size::Fixed(INNER))];
            return Node::new(Kind::Column(group(parts, GAP, Align::Start))).width(Size::Fixed(INNER));
        }
        (false, Some(button)) => vec![button, charge],
        // experience mode: the charge button left, the way to the second view right; the slot itself is the menu's
        (true, Some(button)) if page == Page::Fuel => vec![button, charge, space()],
        (true, Some(button)) => vec![button, charge, charging::opener(view)],
        (true, None) if page == Page::Fuel => vec![space(), charge],
        (true, None) => vec![charging::opener(view), charge],
    };
    let parts = vec![header(view), row(bar, BAR_ROW), room.width(Size::Fixed(INNER))];
    Node::new(Kind::Column(group(parts, GAP, Align::Start))).width(Size::Fixed(INNER))
}
