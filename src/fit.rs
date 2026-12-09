//! Texts that must fit into a width. The server makes the menu, and it does not know the client's font: the widths here
//! are those of vanilla's font, and for other letters never too small. A text that fits goes to the client as it is (a
//! translation key stays one); a longer one is cut with "…" in the player's own language.

use craftorio_ui::Label;
use craftorio_ui::text::{Lang, resolve};
use std::collections::BTreeMap;
use std::sync::LazyLock;

const EN: &str = include_str!("../assets/craftorio_idols/lang/en_us.json");
const RU: &str = include_str!("../assets/craftorio_idols/lang/ru_ru.json");
const UK: &str = include_str!("../assets/craftorio_idols/lang/uk_ua.json");

/// The language of a player: one of the mod's three; English for every other one, as the game does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    #[default]
    En,
    Ru,
    Uk,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::En, Language::Ru, Language::Uk];

    /// The language of a client's `language` option.
    pub fn of(code: &str) -> Language {
        match code {
            "ru_ru" => Language::Ru,
            "uk_ua" => Language::Uk,
            _ => Language::En,
        }
    }
}

type Texts = BTreeMap<String, String>;
static TEXTS: LazyLock<[Texts; 3]> =
    LazyLock::new(|| [EN, RU, UK].map(|text| serde_json::from_str(text).unwrap_or_default()));

impl Lang for Language {
    fn translate(&self, key: &str) -> Option<String> {
        TEXTS[*self as usize].get(key).cloned()
    }
}

/// How far a letter moves the pen, in GUI pixels.
fn advance(c: char) -> u32 {
    match c {
        'i' | '!' | '.' | ',' | ':' | ';' | '|' | '·' => 2,
        '\'' | 'l' | '`' => 3,
        't' | 'I' | '[' | ']' | ' ' | 'ї' | 'і' => 4,
        'f' | 'k' | '<' | '>' | '(' | ')' | '{' | '}' | '*' | '"' => 5,
        ' '..='}' => 6,
        'А'..='я' | 'Є' | 'є' | 'Ї' | 'І' | 'Ґ' | 'ґ' | 'ё' | 'Ё' => match c {
            'Ж' | 'Ф' | 'Ш' | 'Щ' | 'Ъ' | 'Ы' | 'Ю' | 'ж' | 'ф' | 'ш' | 'щ' | 'ъ' | 'ы' | 'ю' => 7,
            _ => 6,
        },
        _ => 9,
    }
}

pub fn width(text: &str) -> u32 {
    text.chars().map(advance).sum()
}

/// `label` as it fits into `room` GUI pixels.
pub fn fit(lang: Language, label: Label, room: f32) -> Label {
    let room = room as u32;
    let text = resolve(&lang, &label);
    if width(&text) <= room {
        return label;
    }
    let mut used = advance('…');
    let fits = |c: &char| {
        used += advance(*c);
        used <= room
    };
    let cut: String = text.chars().take_while(fits).collect();
    Label::text(&format!("{}…", cut.trim_end()))
}

/// `label` in lines of at most `room` GUI pixels, broken between words; a word longer than a line is cut.
pub fn wrap(lang: Language, label: Label, room: f32) -> Vec<Label> {
    let text = resolve(&lang, &label);
    if width(&text) <= room as u32 {
        return vec![label];
    }
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if width(line) + advance(' ') + width(word) <= room as u32 => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
        .into_iter()
        .map(|line| fit(lang, Label::text(&line), room))
        .collect()
}
