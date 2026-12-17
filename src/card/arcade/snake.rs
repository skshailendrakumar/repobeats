//! The snake walks cell to cell, always heading for the nearest active day.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{ROWS, Scene, Track, xy};
use std::fmt::Write;

const STEP: f64 = 0.16; // seconds per cell at speed 1
const MAX_LEN: usize = 12;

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

    while !left.is_empty() {
        let (mut c, mut r) = path[path.len() - 1];
        let dist = |i: usize| (s.cells[i].col as i64 - c).abs() + (s.cells[i].row as i64 - r).abs();
        let best = left.iter().map(|&i| dist(i)).min().unwrap();
        let near: Vec<usize> = left.iter().copied().filter(|&i| dist(i) == best).collect();
        let target = near[rng.below(near.len())];
        let (tc, tr) = (s.cells[target].col as i64, s.cells[target].row as i64);
        while (c, r) != (tc, tr) {
            if c != tc {
                c += (tc - c).signum();
            } else {
                r += (tr - r).signum();
            }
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
    // leave through the right edge
    let (mut c, r) = path[path.len() - 1];
    while c < s.cols as i64 + MAX_LEN as i64 {
        c += 1;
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
