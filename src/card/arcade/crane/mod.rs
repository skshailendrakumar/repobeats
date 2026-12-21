//! A crane places one container per active day. Order is random, but lower rows
//! always go in before the rows above them.
//!
//! With `pick=single` it carries one block at a time instead: a day is built from
//! single blocks stacked one by one, and each block takes the day one colour level
//! higher, like the profile calendar gets darker with more contributions.
//!
//! This file holds what both views share: the order of the days and the trips of
//! the crane. Each view only draws them.
//!
//! - `2d/`: the flat view (`view=flat`)
//! - `3d/`: the isometric view (`view=3d`)
use super::options::{ArcadeFill, ArcadeOptions, ArcadePick, ArcadeView};
use super::rng::Rng;
use super::scene::Scene;

// Rust module names cannot start with a digit, so the folders keep their
// `2d`/`3d` names and the modules are called `flat` and `iso`.
#[path = "2d/mod.rs"]
mod flat;
#[path = "3d/mod.rs"]
mod iso;

/// Draws the crane card in the view the options ask for.
pub fn render(scene: &Scene, options: &ArcadeOptions) -> String {
    let order = order(scene, options);
    let steps = steps(scene, options, &order);
    let single = options.pick == ArcadePick::Single;
    // single blocks are many short trips, so they move at a calmer pace
    let pace = if single {
        options.speed * 0.6
    } else {
        options.speed
    };
    match options.view {
        ArcadeView::Flat => flat::render(scene, pace, &steps, single),
        ArcadeView::Iso => iso::render(scene, pace, &steps, single),
    }
}

/// The days with containers, in the order the crane places them.
pub fn order(s: &Scene, options: &ArcadeOptions) -> Vec<usize> {
    let mut rng = Rng::new(options.seed);
    let mut order: Vec<usize> = (0..s.cells.len())
        .filter(|&i| s.cells[i].level > 0)
        .collect();
    rng.shuffle(&mut order);
    if options.fill == ArcadeFill::Columns {
        // keep the random column sequence, but stack each column bottom up
        let mut cols: Vec<usize> = (0..s.cols).collect();
        rng.shuffle(&mut cols);
        order.sort_by_key(|&i| (cols[s.cells[i].col], 7 - s.cells[i].row));
    } else {
        order.sort_by_key(|&i| 7 - s.cells[i].row); // stable: random within a row
    }
    order
}

/// One trip of the crane: one container, or one block of a day.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The day it goes on.
    pub cell: usize,
    /// The colour level of the day once this step is placed.
    pub level: usize,
    /// The level of the day before this step (0 for an empty slot).
    pub from: usize,
}

/// The trips of the crane. With `pick=multiple` there is one per day. With
/// `pick=single` a day gets one trip per block, one for each level up to its own,
/// and the trips are mixed like containers loaded onto a ship: each time the crane
/// takes any day that is ready for its next block, at random, so no day is built
/// in one go. A day's blocks still go on in order, lowest first. A day never gets
/// more blocks than it has contributions, and its last block always lands on the
/// real level, so the finished card matches the calendar.
pub fn steps(s: &Scene, options: &ArcadeOptions, order: &[usize]) -> Vec<Step> {
    if options.pick == ArcadePick::Multiple {
        return order
            .iter()
            .map(|&cell| Step {
                cell,
                level: s.cells[cell].level,
                from: 0,
            })
            .collect();
    }
    // (day, blocks still to place, level of the day so far)
    let mut open: Vec<(usize, usize, usize)> = order
        .iter()
        .map(|&i| {
            let c = &s.cells[i];
            (i, c.level.min(c.count as usize).max(1), 0)
        })
        .collect();
    let mut rng = Rng::new(options.seed ^ 0x5A17);
    let mut steps = Vec::new();
    while !open.is_empty() {
        let at = rng.below(open.len());
        let (cell, left, from) = open[at];
        let c = &s.cells[cell];
        // the last block lands on the real level, the others climb one by one
        let level = if left == 1 { c.level } else { from + 1 };
        steps.push(Step { cell, level, from });
        if left == 1 {
            open.swap_remove(at);
        } else {
            open[at] = (cell, left - 1, level);
        }
    }
    steps
}
