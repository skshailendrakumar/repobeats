//! The snake walks cell to cell, always heading for the nearest active day.
//! It never turns back on itself and never crosses its own body.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{ROWS, Scene, Track, xy};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write;

const STEP: f64 = 0.16; // seconds per cell at speed 1
const MAX_LEN: usize = 12;
const WANDER_LIMIT: u32 = 2000; // boxed-in steps before the snake may cross itself

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let (speed, seed) = (options.speed, options.seed);
    let mut rng = Rng::new(seed);
    let step = STEP / speed;
    let mut left: Vec<usize> = (0..s.cells.len())
        .filter(|&i| s.cells[i].level > 0)
        .collect();
    let mut eaten = vec![0.0; s.cells.len()];
    // start off the board on the left
    let mut path: Vec<(i64, i64)> = (-(MAX_LEN as i64)..0).map(|c| (c.max(-3), 3)).collect();
    let lead = path.len() - 1;
    let mut grow_at = Vec::new();

    let cols = s.cols as i64;
    let mut wander = 0u32;
    while !left.is_empty() {
        let head = path[path.len() - 1];
        let blocked = if wander > WANDER_LIMIT {
            HashSet::new()
        } else {
            body_cells(&path, grow_at.len())
        };
        let reach = flood(head, cols, &blocked);
        let dist_of = |i: usize| {
            reach
                .get(&(s.cells[i].col as i64, s.cells[i].row as i64))
                .map(|&(_, d)| d)
        };
        let cell_of = |i: usize| (s.cells[i].col as i64, s.cells[i].row as i64);
        // nearest days first (ties in random order), skipping any whose route
        // would leave the snake boxed in by its own body
        let mut cands: Vec<(u32, usize)> = left
            .iter()
            .filter_map(|&i| dist_of(i).map(|d| (d, i)))
            .collect();
        // a candidate is good when, after its route, the snake can still reach
        // every other day and the right edge. Otherwise keep the best one seen.
        let mut best_route: Option<(Vec<Cell>, (bool, usize))> = None;
        let mut route: Option<Vec<Cell>> = None;
        while let Some(best) = cands.iter().map(|c| c.0).min() {
            let near: Vec<usize> = (0..cands.len()).filter(|&k| cands[k].0 == best).collect();
            let (_, target) = cands.swap_remove(near[rng.below(near.len())]);
            let candidate = route_to(&reach, cell_of(target));
            let (exit, seen, total) =
                room_after(&path, &candidate, cols, grow_at.len(), &left, &cell_of);
            if exit && seen == total {
                route = Some(candidate);
                break;
            }
            if best_route.as_ref().is_none_or(|b| (exit, seen) > b.1) {
                best_route = Some((candidate, (exit, seen)));
            }
        }
        let first = best_route.map(|b| b.0);
        let route = match route.or(first) {
            Some(route) => route,
            None => {
                // boxed in by its own body: take one free step and look again
                wander += 1;
                vec![free_step(&path, cols, &blocked)]
            }
        };
        for (c, r) in route {
            path.push((c, r));
            // anything the head passes over gets eaten too
            if let Some(k) = left
                .iter()
                .position(|&i| (s.cells[i].col as i64, s.cells[i].row as i64) == (c, r))
            {
                let i = left.swap_remove(k);
                eaten[i] = (path.len() - 1 - lead) as f64 * step;
                grow_at.push(eaten[i]);
            }
        }
    }
    // leave through the nearest side edge it can reach round its own body
    let head = path[path.len() - 1];
    let side = |c: i64| c == 0 || c == cols - 1;
    if !side(head.0) {
        let mut reach = flood(head, cols, &body_cells(&path, grow_at.len()));
        if !reach.keys().any(|&(c, _)| side(c)) {
            reach = flood(head, cols, &HashSet::new());
        }
        let exit = reach
            .iter()
            .filter(|&(&(c, _), _)| side(c))
            .min_by_key(|&(&(c, r), &(_, d))| (d, r, c))
            .map(|(&cell, _)| cell);
        if let Some(exit) = exit {
            path.extend(route_to(&reach, exit));
        }
    }
    let (mut c, r) = path[path.len() - 1];
    // carry on the way it was heading; a snake going up or down leaves by the
    // edge it is at
    let heading = c - path[path.len() - 2].0;
    let dir = if heading != 0 {
        heading
    } else if c == 0 && cols > 1 {
        -1
    } else {
        1
    };
    while dir > 0 && c < cols + MAX_LEN as i64 || dir < 0 && c > -(MAX_LEN as i64) - 1 {
        c += dir;
        path.push((c, r.clamp(0, ROWS as i64 - 1)));
    }

    let end = (path.len() - 1 - lead) as f64 * step;
    let dur = end + 4.0;

    let grid = s.grid(|i| {
        let mut t = Track::new("1");
        t.at(eaten[i], "1");
        t.at(eaten[i], "0");
        t.at(end + 1.5, "0");
        t.at(end + 3.0, "1");
        t.attr("opacity", dur, false)
    });

    let lift = s.block_height(1);
    let mut body = String::new();
    for seg in (0..MAX_LEN).rev() {
        let at = |k: usize| {
            let (c, r) = path[k.max(seg) - seg];
            let p = s.pos(c as f64, r as f64);
            (p.0, p.1 - lift)
        };
        let mut track = Track::new(xy(at(lead)));
        for k in lead + 1..path.len() {
            // only keep corners, straight runs interpolate by themselves
            let turn = |j: usize| {
                (
                    path[j - seg].0 - path[j - seg - 1].0,
                    path[j - seg].1 - path[j - seg - 1].1,
                )
            };
            if k + 1 == path.len() || k <= seg || turn(k) != turn(k + 1) {
                track.at((k - lead) as f64 * step, xy(at(k)));
            }
        }
        // the tail appears one segment per few bites
        let mut show = Track::new(if seg < 4 { "1" } else { "0" });
        if seg >= 4
            && let Some(&t) = grow_at.get((seg - 4) * 6 + 3)
        {
            show.at(t, "1");
        }
        let scale = 1.0 - seg as f64 * 0.028;
        let class = if seg == 0 { "a" } else { "h" };
        let eyes = if seg == 0 {
            format!(
                r#"<circle class="bg" cx="-3.5" cy="{:.1}" r="2.2"/><circle class="bg" cx="3.5" cy="{:.1}" r="2.2"/>"#,
                -s.block_height(1) - 2.0,
                -s.block_height(1) - 2.0
            )
        } else {
            String::new()
        };
        let _ = write!(
            body,
            "<g>{}{}{eyes}{}</g>",
            show.attr("opacity", dur, true),
            s.shape(class, 1, scale),
            track.translate(dur)
        );
    }

    s.page(
        "the snake eats the year one day at a time, then it grows back",
        &grid,
        &body,
    )
}

type Cell = (i64, i64);

/// Cells the body takes up, with a margin for the segments it grows while it
/// walks the next route. The head's own cell is not included.
fn body_cells(path: &[Cell], bites: usize) -> HashSet<Cell> {
    let len = (4 + (bites + 2) / 6).min(MAX_LEN) + 2;
    let end = path.len() - 1;
    path[end.saturating_sub(len)..end].iter().copied().collect()
}

fn neighbours(cell: Cell, cols: i64) -> impl Iterator<Item = Cell> {
    [(1, 0), (0, 1), (-1, 0), (0, -1)]
        .into_iter()
        .map(move |(dc, dr)| (cell.0 + dc, cell.1 + dr))
        .filter(move |&(c, r)| c >= 0 && c < cols && r >= 0 && r < ROWS as i64)
}

/// Breadth first search over the board: every cell the head can reach without
/// touching `blocked`, with the cell it came from and its distance.
fn flood(from: Cell, cols: i64, blocked: &HashSet<Cell>) -> HashMap<Cell, (Cell, u32)> {
    let mut seen: HashMap<Cell, (Cell, u32)> = HashMap::new();
    seen.insert(from, (from, 0));
    let mut queue = VecDeque::from([from]);
    while let Some(cell) = queue.pop_front() {
        let d = seen[&cell].1;
        for next in neighbours(cell, cols) {
            if !blocked.contains(&next) && !seen.contains_key(&next) {
                seen.insert(next, (cell, d + 1));
                queue.push_back(next);
            }
        }
    }
    seen
}

/// The cells from the search start (left out) to `goal`.
fn route_to(reach: &HashMap<Cell, (Cell, u32)>, goal: Cell) -> Vec<Cell> {
    let mut route = Vec::new();
    let mut cell = goal;
    while reach[&cell].1 > 0 {
        route.push(cell);
        cell = reach[&cell].0;
    }
    route.reverse();
    route
}

/// One step for a snake with no free way to any day: towards the free
/// neighbour with the most room, or any neighbour but the one it came from.
fn free_step(path: &[Cell], cols: i64, blocked: &HashSet<Cell>) -> Cell {
    let head = path[path.len() - 1];
    let free = neighbours(head, cols).filter(|n| !blocked.contains(n));
    let room = |n: &Cell| flood(*n, cols, blocked).len();
    if let Some(n) = free.max_by_key(room) {
        return n;
    }
    let back = path[path.len() - 2];
    neighbours(head, cols)
        .find(|&n| n != back)
        .or_else(|| neighbours(head, cols).next())
        .unwrap_or(head)
}

/// What the snake can still get to after walking `route`, without touching its
/// body: whether the right edge is free, how many of the other days it can
/// reach, and how many other days there are.
fn room_after(
    path: &[Cell],
    route: &[Cell],
    cols: i64,
    bites: usize,
    left: &[usize],
    cell_of: &impl Fn(usize) -> Cell,
) -> (bool, usize, usize) {
    let Some(&head) = route.last() else {
        return (true, 0, 0);
    };
    let len = (4 + (bites + 2) / 6).min(MAX_LEN) + 2;
    let mut walked: Vec<Cell> = path[path.len().saturating_sub(len)..].to_vec();
    walked.extend_from_slice(route);
    let blocked: HashSet<Cell> = walked[walked.len().saturating_sub(len + 1)..walked.len() - 1]
        .iter()
        .copied()
        .collect();
    // the head must also be able to reach the tail tip, which frees up as the
    // snake moves: that keeps it from walling itself in
    let tip = walked[walked.len().saturating_sub(len + 1)];
    let mut open = blocked.clone();
    open.remove(&tip);
    let chase = flood(head, cols, &open).contains_key(&tip);
    let region = flood(head, cols, &blocked);
    let others: Vec<Cell> = left
        .iter()
        .map(|&i| cell_of(i))
        .filter(|&c| c != head && !route.contains(&c))
        .collect();
    let seen = others.iter().filter(|c| region.contains_key(c)).count();
    let exit = region.keys().any(|&(c, _)| c == cols - 1 || c == 0);
    (exit && chase, seen, others.len())
}
