//! An idol in the menu's list: a button with its head and two lines, the name, and under it the cost, the way there
//! and the place (the owner, 2026-12-04). The numbers are told apart by their marks, colours and sides.

use crate::charging;
use crate::config::Settings;
use crate::cost::{Start, blocks_from};
use crate::fit::{Language, fit, width};
use crate::list::Entry;
use crate::look::name_key;
use crate::menu::{View, WHITE, group, key, light, number};
use crate::registry::Kind as Idols;
use craftorio_ui::text::resolve;
use craftorio_ui::{Align, Kind, Label, Node, Size, Style};

const HEIGHT: f32 = 24.0;
const HEAD: f32 = 16.0;
/// The edge of a row, and the room beside the head.
const PADDING: f32 = 2.0;
/// The marks in the second line: the energy, and the dimension of an idol in another one.
const MARK: f32 = 8.0;
/// The least room between the parts of the second line.
const SPACE: f32 = 3.0;
const COST: u32 = 0xFFFF_D65A;
const WAY: u32 = 0xFFBF_BFBF;
const PLACE: u32 = 0xFFE0_E0E0;

/// What the rows of a list are seen from.
pub struct Seen<'a> {
    pub start: Start,
    pub lang: Language,
    /// The energy that pays: an idol's, or a totem's charge.
    pub total: u32,
    pub settings: &'a Settings,
    /// The wither totem's list: a house in each row, yellow at its home.
    pub home: Option<Option<u32>>,
}

impl<'a> Seen<'a> {
    /// The rows of an idol's menu.
    pub fn of(view: &View<'a>) -> Seen<'a> {
        Seen {
            start: Start::of(view.source),
            lang: view.lang,
            total: view.total,
            settings: view.settings,
            home: None,
        }
    }
}

/// The widget of an idol in the list: `go_<id>`.
pub fn go(id: u32) -> String {
    format!("go_{id}")
}

/// The widgets of an idol in the list that are grey when a jump there is too dear: the button, and its texts.
pub fn parts(id: u32) -> [String; 5] {
    ["go", "name", "cost", "way", "place"].map(|part| format!("{part}_{id}"))
}

/// The small buttons of an idol at the right side of its row: the star, and the cross that forgets it.
const SIDE: f32 = 12.0;
/// How far the sign of a small button is pushed down; the sign stays centred together with its space.
const SIGN_DROP: f32 = 2.0;
const STAR: &str = "★";
const NO_STAR: &str = "☆";
const CROSS: &str = "✕";
const YES: &str = "✔";

/// What a player can press in an idol's row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Go,
    Star,
    Cross,
    /// The wither totem's house.
    Home,
}

pub fn pressed(node: &str) -> Option<(Press, u32)> {
    let (what, id) = node.split_once('_')?;
    let press = match what {
        "go" => Press::Go,
        "star" => Press::Star,
        "cross" => Press::Cross,
        "home" => Press::Home,
        _ => return None,
    };
    Some((press, id.parse().ok()?))
}

/// What a press means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Go,
    Star,
    /// Ask whether to forget the idol.
    Ask,
    Forget,
    /// The answer is no.
    Keep,
    /// The wither totem's home moves here, or goes.
    Home,
}

/// `asked`: the row asks whether to forget its idol. Then the star is the yes, and all else the no, so that a double
/// click on the cross forgets nothing.
pub fn order(press: Press, asked: bool) -> Order {
    match (press, asked) {
        (Press::Star, true) => Order::Forget,
        (_, true) => Order::Keep,
        (Press::Go, false) => Order::Go,
        (Press::Star, false) => Order::Star,
        (Press::Cross, false) => Order::Ask,
        (Press::Home, false) => Order::Home,
    }
}

/// The texts of an idol's row that change when the row asks, and when it does not any more. `wide` is the row's width
/// without the house.
pub fn texts(view_lang: Language, entry: &Entry, asks: bool, wide: f32) -> [(String, Label); 2] {
    let id = entry.idol.id;
    let star = match (asks, entry.star) {
        (true, _) => YES,
        (false, true) => STAR,
        (false, false) => NO_STAR,
    };
    let name = if asks {
        key("forget", Vec::new())
    } else {
        entry.idol.name.label()
    };
    [
        (format!("name_{id}"), fit(view_lang, name, room(wide))),
        (format!("mark_{id}"), Label::text(star)),
    ]
}

/// The room for the texts of a row.
fn room(wide: f32) -> f32 {
    wide - SIDE - HEAD - 3.0 * PADDING
}

/// A small button with a sign, half of a row high. The glyphs of the font sit high in their line, so the sign has a
/// space above it, which brings the picture itself to the middle of the button.
fn side(id: &str, sign: Node) -> Node {
    let sign = Node::new(Kind::Column(group(
        vec![Node::new(Kind::Spacer).height(Size::Fixed(SIGN_DROP)), sign],
        0.0,
        Align::Center,
    )));
    let button = Node::new(Kind::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    let button = button.id(id).width(Size::Fill(1.0)).height(Size::Fill(1.0));
    Node::new(Kind::Stack(group(vec![button, sign], 0.0, Align::Center)))
        .width(Size::Fixed(SIDE))
        .height(Size::Fixed(HEIGHT / 2.0))
}

/// A plain grey button of the size of a small one, with no sign: where a row has no cross, the place is not left empty.
/// Its id is none of the presses (`pressed`), so a click does nothing.
fn blank(id: &str) -> Node {
    let button = Node::new(Kind::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    button.id(id).width(Size::Fixed(SIDE)).height(Size::Fixed(HEIGHT / 2.0))
}

/// The short name of one of vanilla's dimensions, which have a text and a mark.
fn vanilla(dimension: &str) -> Option<&str> {
    let name = dimension.strip_prefix("minecraft:")?;
    ["overworld", "the_nether", "the_end"].contains(&name).then_some(name)
}

/// The name of a dimension; one of a mod shows its id.
fn dimension(id: &str) -> Label {
    match vanilla(id) {
        Some(name) => Label::key(&format!("craftorio_idols.dimension.{name}")),
        None => Label::text(id),
    }
}

fn sprite(name: &str, size: f32) -> Node {
    Node::new(Kind::Icon {
        item: None,
        sprite: Some(format!("craftorio_idols:gui/sprites/{name}")),
    })
    .width(Size::Fixed(size))
    .height(Size::Fixed(size))
}

/// The distance as it fits into `room`: in metres, else in kilometres with and without a decimal; none when there is
/// no room at all (the tooltip has it).
pub fn distance(lang: Language, blocks: u32, room: f32) -> Option<Label> {
    let km = |text: String| key("km", vec![Label::text(&text)]);
    let tenths = blocks / 100;
    let mut texts = vec![key("blocks", vec![number(blocks)])];
    if blocks >= 1000 {
        texts.push(km(format!("{}.{}", tenths / 10, tenths % 10)));
        texts.push(km((blocks / 1000).to_string()));
    }
    texts
        .into_iter()
        .find(|text| width(&resolve(&lang, text)) as f32 <= room)
}

fn column(children: Vec<Node>) -> Node {
    Node::new(Kind::Column(group(children, 0.0, Align::Start))).width(Size::Fill(1.0))
}

/// The second line: the cost, the distance or the dimension, and at the right side x and z.
fn second(view: &Seen, entry: &Entry, room: f32, [cost, way, place]: [&str; 3]) -> Node {
    let idol = &entry.idol;
    let measured = |text: &str| width(text) as f32;
    // a jump that costs nothing says so (the owner, 0.3.2)
    let price = if entry.cost == 0 {
        resolve(&view.lang, &key("free", Vec::new()))
    } else {
        entry.cost.to_string()
    };
    let left = |at: &str| room - MARK - 1.0 - measured(&price) - measured(at) - 2.0 * SPACE;
    let mut at = format!("{}, {}", idol.pos[0], idol.pos[2]);
    if left(&at) < MARK {
        at = at.replace(' ', "");
    }
    let left = left(&at);
    let mut line = vec![
        sprite("energy", MARK),
        light(Label::text(&price), COST).id(cost),
        Node::new(Kind::Spacer).width(Size::Fixed(SPACE - 1.0)),
    ];
    if idol.dimension == view.start.dimension {
        line.extend(distance(view.lang, blocks_from(&view.start, idol), left).map(|text| light(text, WAY).id(way)));
    } else if let Some(name) = vanilla(&idol.dimension) {
        line.push(sprite(&format!("dimension/{name}"), MARK));
    } else {
        line.push(light(fit(view.lang, dimension(&idol.dimension), left), WAY).id(way));
    }
    line.push(Node::new(Kind::Spacer).width(Size::Fill(1.0)));
    line.push(light(Label::text(&at), PLACE).id(place));
    Node::new(Kind::Row(group(line, 1.0, Align::Center))).width(Size::Fill(1.0))
}

/// An idol of the list, `wide` pixels wide.
pub fn card(view: &Seen, entry: &Entry, wide: f32) -> Node {
    let idol = &entry.idol;
    // the wither totem's house takes a column of its own
    let wide = if view.home.is_some() { wide - SIDE } else { wide };
    let way = if idol.dimension == view.start.dimension {
        key("blocks", vec![number(blocks_from(&view.start, idol))])
    } else {
        dimension(&idol.dimension)
    };
    let place = idol.pos.map(|n| Label::text(&n.to_string())).to_vec();
    let mut tooltip = vec![idol.name.label(), key("place", place), way];
    if idol.kind == crate::registry::Kind::Player {
        tooltip.insert(1, Label::key(&name_key(idol.style)));
    }
    if entry.cost > 0 {
        tooltip.push(charging::cost(entry.cost, view.settings));
    }
    let active = entry.cost <= view.total;
    let [go, _, cost, way, place] = parts(idol.id);
    let [(name, text), (mark, star)] = texts(view.lang, entry, false, wide);
    let lines = vec![
        light(text, WHITE).id(&name),
        second(view, entry, room(wide), [&cost, &way, &place]),
    ];
    let head = sprite(&format!("style/{}", idol.kind.icon(idol.style)), HEAD);
    let mut front = group(vec![head, column(lines)], PADDING, Align::Center);
    front.padding = PADDING;
    let front = Node::new(Kind::Row(front))
        .width(Size::Fill(1.0))
        .height(Size::Fill(1.0));
    let button = Node::new(Kind::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    let button = button.id(&go).width(Size::Fill(1.0)).height(Size::Fill(1.0));
    let mut card = Node::new(Kind::Stack(group(
        vec![button.tooltip(tooltip), front],
        0.0,
        Align::Start,
    )))
    .width(Size::Fixed(wide - SIDE))
    .height(Size::Fixed(HEIGHT));
    for part in parts(idol.id) {
        if let Some(node) = card.find_mut(&part) {
            node.active = active;
        }
    }
    let color = if entry.star { COST } else { WAY };
    let mut sides = vec![side(&format!("star_{}", idol.id), light(star, color).id(&mark))];
    sides.push(if idol.kind == Idols::Player {
        side(&format!("cross_{}", idol.id), light(Label::text(CROSS), WAY))
    } else {
        blank(&format!("none_{}", idol.id))
    });
    let sides = Node::new(Kind::Column(group(sides, 0.0, Align::Start)));
    let mut parts = vec![card, sides];
    parts.extend(view.home.map(|home| house(idol.id, home == Some(idol.id))));
    Node::new(Kind::Row(group(parts, 0.0, Align::Start)))
}

/// The house of a row of the wither totem's list: a whole row high, yellow at the home (design D10).
fn house(id: u32, home: bool) -> Node {
    let (picture, tip) = if home {
        ("home_set", "home_clear")
    } else {
        ("home", "home_set")
    };
    let button = Node::new(Kind::Button {
        label: Label::text(""),
        style: Style::Normal,
    });
    let button = button
        .id(&format!("home_{id}"))
        .width(Size::Fill(1.0))
        .height(Size::Fill(1.0));
    let button = button.tooltip(vec![key(tip, Vec::new())]);
    Node::new(Kind::Stack(group(
        vec![button, sprite(picture, MARK)],
        0.0,
        Align::Center,
    )))
    .width(Size::Fixed(SIDE))
    .height(Size::Fixed(HEIGHT))
}
