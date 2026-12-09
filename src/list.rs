//! The list of an idol's menu (design D8): where a player can go from it.

use crate::config::Settings;
use crate::cost::{Start, cost_from};
use crate::fit::Language;
use crate::registry::{Idol, Kind, Registry};
use std::collections::BTreeSet;

/// The list has pages of so many idols. Only one goes to the client, so that its message stays small however many idols
/// the player knows: CUI sends none over 32 KiB.
pub const ROWS: usize = 6;

/// One place to go to.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub idol: Idol,
    pub cost: u32,
    /// The player marked it: it is among the first.
    pub star: bool,
}

/// What a player keeps of the idols, as ids of the registry.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Known {
    /// Those he learned.
    pub idols: BTreeSet<u32>,
    /// Those he marked.
    pub stars: BTreeSet<u32>,
}

impl Known {
    pub fn retain(&mut self, keep: impl Fn(u32) -> bool) {
        self.idols.retain(|id| keep(*id));
        self.stars.retain(|id| keep(*id));
    }

    /// Takes an idol off his list, with its mark.
    pub fn forget(&mut self, id: u32) {
        self.retain(|known| known != id);
    }

    pub fn turn_star(&mut self, id: u32) {
        if !self.stars.remove(&id) {
            self.stars.insert(id);
        }
    }
}

/// The idols that a player who knows `known` sees at `source`: those he marked, and then the others. In each group the
/// global idols first, then the idols of this dimension from the nearest, then the others by dimension and by name in his
/// language. The distance counts both X and Z (the owner, 2026-12-06).
pub fn entries(registry: &Registry, settings: &Settings, known: &Known, source: &Idol, lang: Language) -> Vec<Entry> {
    entries_from(registry, settings, known, &Start::of(source), Some(source.id), lang)
}

/// The same list from `start`, without the idol `skip` (the idol one stands at). A totem's list skips none.
pub fn entries_from(
    registry: &Registry,
    settings: &Settings,
    known: &Known,
    start: &Start,
    skip: Option<u32>,
    lang: Language,
) -> Vec<Entry> {
    let shown = |idol: &&Idol| {
        Some(idol.id) != skip
            && match idol.kind {
                Kind::Player => known.idols.contains(&idol.id),
                Kind::Global => true,
                Kind::Departure => false,
            }
    };
    let mut list: Vec<Entry> = registry
        .all()
        .filter(shown)
        .map(|idol| Entry {
            idol: idol.clone(),
            cost: cost_from(settings, start, idol),
            star: known.stars.contains(&idol.id),
        })
        .collect();
    list.sort_by_cached_key(|entry| {
        let idol = &entry.idol;
        let away = idol.dimension != start.dimension;
        let dimension = away.then(|| idol.dimension.clone());
        let global = idol.kind == Kind::Global;
        let near = (!away).then(|| flat(start, idol));
        (!entry.star, !global, dimension, near, idol.name.sort_key(lang), idol.id)
    });
    list
}

/// The square of the distance on the ground (X and Z) from a start to an idol.
fn flat(from: &Start, to: &Idol) -> i64 {
    let d = |i: usize| i64::from(from.pos[i]) - i64::from(to.pos[i]);
    d(0) * d(0) + d(2) * d(2)
}

/// A page of the list: its number from 0, and how many there are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Sheet {
    pub number: usize,
    pub of: usize,
}

impl Sheet {
    /// The page `number` of the list, or the last one when there are fewer.
    pub fn cut(list: &mut Vec<Entry>, number: usize) -> Sheet {
        let of = list.len().div_ceil(ROWS).max(1);
        let number = number.min(of - 1);
        list.drain(..number * ROWS);
        list.truncate(ROWS);
        Sheet { number, of }
    }

    /// The page that a press of the widget `node` shows.
    pub fn turned(self, node: &str) -> Option<usize> {
        match node {
            "before" => self.number.checked_sub(1),
            "next" => Some(self.number + 1).filter(|next| *next < self.of),
            _ => None,
        }
    }
}
