//! The confirm of a straw totem's binding (design D3): a right-click on an idol shows the binding now and this idol, a
//! comment, and the buttons to bind and to cancel. Only the confirm binds.

use super::Kind;
use super::view::{head, item};
use crate::fit::{Language, wrap};
use crate::menu::{GAP, INNER, group, key, label, row};
use crate::registry::{Idol, Kind as Idols};
use craftorio_ui::{Align, Kind as Ui, Label, Node, Size, Style};

pub const BIND: &str = "bind";
pub const CANCEL: &str = "cancel";
/// What the action bar says instead of a screen.
pub const SAME: &str = "craftorio_idols.totem_same";
pub const NOBODY: &str = "craftorio_idols.totem_nobody";

/// What a right-click on an idol with a straw totem does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// The screen of the binding.
    Screen,
    /// The totem is bound to this idol already.
    Same,
    /// Nobody travels to a departure idol.
    Nobody,
}

/// The answer for a totem bound to `bound` at `idol`.
pub fn ask(bound: Option<u32>, idol: &Idol) -> Ask {
    if idol.kind == Idols::Departure {
        return Ask::Nobody;
    }
    if bound == Some(idol.id) {
        return Ask::Same;
    }
    Ask::Screen
}

/// One side of the screen: "Now" or "New", a head, and the name under it in up to two lines.
fn side(title: &str, icon: Node, name: Label, lang: Language, wide: f32) -> Node {
    let mut parts = vec![label(key(title, Vec::new())), icon];
    parts.extend(wrap(lang, name, wide).into_iter().take(2).map(label));
    Node::new(Ui::Column(group(parts, GAP, Align::Center))).width(Size::Fixed(wide))
}

/// A comment in as many lines as it needs.
fn said(parts: &mut Vec<Node>, lang: Language, text: Label) {
    parts.extend(wrap(lang, text, INNER).into_iter().map(label));
}

fn button(id: &str, text: &str) -> Node {
    let button = Node::new(Ui::Button {
        label: key(text, Vec::new()),
        style: Style::Normal,
    });
    button.id(id).width(Size::Fill(1.0)).height(Size::Fixed(20.0))
}

/// The screen: `now` is the idol the totem leads to (none when unbound), `new` the clicked one.
pub fn tree(now: Option<&Idol>, new: &Idol, lang: Language) -> Node {
    let arrow = 12.0;
    let wide = (INNER - arrow - 2.0 * GAP) / 2.0;
    let left = match now {
        Some(idol) => side("totem_now", head(idol), idol.name.label(), lang, wide),
        None => side(
            "totem_now",
            item(Kind::Straw),
            key("totem_unbound", Vec::new()),
            lang,
            wide,
        ),
    };
    let right = side("totem_new", head(new), new.name.label(), lang, wide);
    let arrow = label(Label::text("→")).width(Size::Fixed(arrow));
    let mut parts = Vec::new();
    said(&mut parts, lang, key("totem_bind_title", Vec::new()));
    parts.push(row(vec![left, arrow, right], 64.0));
    said(&mut parts, lang, key("totem_bind_only", Vec::new()));
    if let Some(old) = now {
        said(&mut parts, lang, key("totem_bind_forgets", vec![old.name.label()]));
    }
    parts.push(Node::new(Ui::Spacer).height(Size::Fill(1.0)));
    parts.push(row(
        vec![button(BIND, "totem_bind"), button(CANCEL, "totem_cancel")],
        20.0,
    ));
    Node::new(Ui::Column(group(parts, GAP, Align::Start)))
        .width(Size::Fixed(INNER))
        .height(Size::Fixed(209.0))
}
