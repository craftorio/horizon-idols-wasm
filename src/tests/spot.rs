//! The search for an altar's floor stops early (a start has a time budget), and finds what the full search found.

use crate::wild::place::{Depth, Ground, YARD, floors, spot};
use mod_api::{NoiseBlock, NoiseColumn};
use std::cell::Cell;

use NoiseBlock::{Air, Solid, Water};

/// The search before 0.4.0: every column of both rings first, then the choice.
fn full(ground: Ground, depth: Depth, sea: i32, column: &dyn Fn(i32, i32) -> NoiseColumn, pick: usize) -> Option<i32> {
    let near = |columns: &[Vec<i32>], y: i32| {
        let close = |there: &&Vec<i32>| there.iter().any(|other| (other - y).abs() <= 2);
        columns.iter().filter(close).count()
    };
    let ring = |far: i32| -> Vec<Vec<i32>> {
        let ways = (-1..=1).flat_map(|x| (-1..=1).map(move |z| [x * far, z * far]));
        let ways = ways.filter(|way| *way != [0, 0]);
        ways.map(|[x, z]| floors(ground, depth, &column(x, z))).collect()
    };
    let mut found = floors(ground, depth, &column(0, 0));
    if ground == Ground::Surface {
        found.retain(|y| *y >= sea);
    }
    if found.is_empty() {
        return None;
    }
    let close = ring(3);
    let yard = if ground == Ground::Cave { ring(YARD) } else { Vec::new() };
    let need = yard.len().saturating_sub(2);
    let good: Vec<(usize, i32)> = found
        .iter()
        .filter(|y| near(&close, **y) == close.len())
        .map(|y| (near(&yard, *y), *y))
        .filter(|(room, _)| *room >= need)
        .collect();
    let best = good.iter().map(|(room, _)| *room).max()?;
    let best: Vec<i32> = good.into_iter().filter(|(r, _)| *r == best).map(|(_, y)| y).collect();
    Some(best[pick % best.len()])
}

/// A world of columns from y 0 to 128 made from a number: floors, roofs and water at heights that change from point to
/// point.
fn world(seed: u64) -> impl Fn(i32, i32) -> NoiseColumn {
    move |x, z| {
        let mut h = seed ^ (x as u64).wrapping_mul(0x9E37_79B9) ^ (z as u64).wrapping_mul(0x85EB_CA6B);
        let mut next = |bound: u64| {
            h = h
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (h >> 33) % bound
        };
        let floor = 36 + 2 * next(3) as usize;
        let mut blocks = vec![Solid; 128];
        for (y, block) in blocks.iter_mut().enumerate() {
            if (floor..floor + 10 + next(3) as usize).contains(&y) {
                *block = Air;
            }
            if (70..80).contains(&y) && next(4) > 0 {
                *block = if next(9) == 0 { Water } else { Air };
            }
        }
        NoiseColumn::new(0, blocks)
    }
}

#[test]
fn the_search_finds_what_the_full_search_found() {
    let mut altars = 0;
    for seed in 0..400 {
        let world = world(seed);
        for (ground, depth) in [(Ground::Cave, Some([34, 99])), (Ground::Surface, None)] {
            for pick in 0..3 {
                let quick = spot(ground, depth, [0, 0], 63, &mut |x, z| world(x, z), &mut |n| pick % n);
                assert_eq!(quick, full(ground, depth, 63, &world, pick), "seed {seed} {ground:?}");
                altars += usize::from(quick.is_some());
            }
        }
    }
    assert!(altars > 50, "{altars}: the worlds have altars");
}

#[test]
fn a_spot_without_room_asks_few_columns() {
    let asked = Cell::new(0);
    let cave = |floor: i32| {
        let mut blocks = vec![Solid; 128];
        blocks[floor as usize..floor as usize + 12].fill(Air);
        NoiseColumn::new(0, blocks)
    };
    // a floor in the middle, rock next to it: two columns
    let mut narrow = |x: i32, z: i32| {
        asked.set(asked.get() + 1);
        if [x, z] == [0, 0] {
            cave(50)
        } else {
            NoiseColumn::new(0, vec![Solid; 128])
        }
    };
    assert_eq!(
        spot(Ground::Cave, Some([34, 99]), [0, 0], 32, &mut narrow, &mut |_| 0),
        None
    );
    assert_eq!(asked.get(), 2);
    // room next to it, walls in the yard: three walls end the search
    asked.set(0);
    let mut pocket = |x: i32, z: i32| {
        asked.set(asked.get() + 1);
        if x.abs().max(z.abs()) < YARD {
            cave(50)
        } else {
            NoiseColumn::new(0, vec![Solid; 128])
        }
    };
    assert_eq!(
        spot(Ground::Cave, Some([34, 99]), [0, 0], 32, &mut pocket, &mut |_| 0),
        None
    );
    assert_eq!(asked.get(), 1 + 8 + 3);
}
