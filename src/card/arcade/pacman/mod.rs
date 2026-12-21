//! Pac-Man eats the active days, always heading for the nearest one, while four
//! ghosts wander the board. The ghosts never touch him: each step they pick a
//! neighbouring cell that he is not in and not coming from.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{ROWS, Scene, Track, xy};
use std::fmt::Write;

const STEP: f64 = 0.16; // seconds per cell at speed 1
const GHOSTS: [&str; 4] = ["#ff4d4d", "#ffb8de", "#22d3ee", "#ffb347"];
const PACMAN: &str = "#ffd60a";
const ENTRY: (i64, i64) = (-3, 3);
/// Seconds the ghosts keep wandering after Pac-Man has left the board.
const AFTER: f64 = 3.0;

type Spot = (i64, i64);

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let mut rng = Rng::new(options.seed);
    let step = STEP / options.speed;
    let (path, eaten) = pacman_path(s, &mut rng, step);
    let end = (path.len() - 1) as f64 * step;
    let dur = end + 4.0;

    // the ghosts walk until a little after the last bite
    let steps = path.len() - 1 + (AFTER / step) as usize;
    let walks: Vec<Vec<Spot>> = (0..GHOSTS.len())
        .map(|_| ghost_walk(s, &mut rng, &path, steps))
        .collect();

    let grid = s.grid(|i| {
        let mut t = Track::new("1");
        t.at(eaten[i], "1");
        t.at(eaten[i], "0");
        t.at(end + 1.5, "0");
        t.at(end + 3.0, "1");
        t.attr("opacity", dur, false)
    });

    let mut body = String::new();
    for (color, walk) in GHOSTS.iter().zip(&walks) {
        let _ = write!(body, "{}", ghost(s, color, walk, step, dur));
    }
    let _ = write!(body, "{}", pacman(s, &path, step, options.speed, dur));
    s.page(
        "Pac-Man eats the year one day at a time, then the dots come back",
        &grid,
        &body,
    )
}

/// The cells Pac-Man steps on, one per `step`, and when each day is eaten.
fn pacman_path(s: &Scene, rng: &mut Rng, step: f64) -> (Vec<Spot>, Vec<f64>) {
    let mut left: Vec<usize> = (0..s.cells.len())
        .filter(|&i| s.cells[i].level > 0)
        .collect();
    let mut eaten = vec![0.0; s.cells.len()];
    // he comes in from the left edge
    let mut path: Vec<Spot> = (ENTRY.0..0).map(|c| (c, ENTRY.1)).collect();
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
            // anything he passes over is eaten too
            if let Some(k) = left
                .iter()
                .position(|&i| (s.cells[i].col as i64, s.cells[i].row as i64) == (c, r))
            {
                let i = left.swap_remove(k);
                eaten[i] = (path.len() - 1) as f64 * step;
            }
        }
    }
    // and leaves through the right edge
    let (mut c, r) = path[path.len() - 1];
    while c < s.cols as i64 + 3 {
        c += 1;
        path.push((c, r.clamp(0, ROWS as i64 - 1)));
    }
    (path, eaten)
}

/// A random walk of one ghost, one cell per step. It prefers to keep going
/// straight and avoids the cell Pac-Man is in, is entering, or is leaving.
fn ghost_walk(s: &Scene, rng: &mut Rng, path: &[Spot], steps: usize) -> Vec<Spot> {
    const DIRS: [Spot; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let pac = |k: usize| path[k.min(path.len() - 1)];
    let inside = |c: i64, r: i64| c >= 0 && c < s.cols as i64 && r >= 0 && r < ROWS as i64;
    let mut at = (rng.below(s.cols) as i64, rng.below(ROWS) as i64);
    let mut heading = DIRS[rng.below(4)];
    let mut walk = vec![at];
    for k in 0..steps {
        let free = |strict: bool| -> Vec<Spot> {
            DIRS.iter()
                .copied()
                .filter(|d| {
                    let n = (at.0 + d.0, at.1 + d.1);
                    inside(n.0, n.1) && n != pac(k + 1) && (!strict || n != pac(k))
                })
                .collect()
        };
        let mut options = free(true);
        if options.is_empty() {
            options = free(false);
        }
        if options.is_empty() {
            walk.push(at);
            continue;
        }
        // no U-turns while there is somewhere else to go
        let ahead: Vec<Spot> = options
            .iter()
            .copied()
            .filter(|d| (d.0, d.1) != (-heading.0, -heading.1))
            .collect();
        if !ahead.is_empty() {
            options = ahead;
        }
        heading = if options.contains(&heading) && rng.below(100) < 70 {
            heading
        } else {
            options[rng.below(options.len())]
        };
        at = (at.0 + heading.0, at.1 + heading.1);
        walk.push(at);
    }
    walk
}

/// One animated position along a list of cells, keeping only the corners
/// (a straight run interpolates by itself).
fn follow(s: &Scene, spots: &[Spot], step: f64) -> Track {
    let at = |k: usize| xy(s.pos(spots[k].0 as f64, spots[k].1 as f64));
    let turn = |k: usize| (spots[k].0 - spots[k - 1].0, spots[k].1 - spots[k - 1].1);
    let mut track = Track::new(at(0));
    for k in 1..spots.len() {
        if k + 1 == spots.len() || turn(k) != turn(k + 1) {
            track.at(k as f64 * step, at(k));
        }
    }
    track
}

fn pacman(s: &Scene, path: &[Spot], step: f64, speed: f64, dur: f64) -> String {
    // the angle he faces, changing only when he turns
    let angle = |from: Spot, to: Spot| match (to.0 - from.0, to.1 - from.1) {
        (0, 1) => "90",
        (-1, 0) => "180",
        (0, -1) => "270",
        _ => "0",
    };
    let mut face = Track::new("0");
    let mut now = "0";
    for k in 1..path.len() {
        let next = angle(path[k - 1], path[k]);
        if next != now {
            face.at(k as f64 * step, next);
            now = next;
        }
    }
    let mouth = |half: f64| {
        let (x, y) = (9.0 * half.to_radians().cos(), 9.0 * half.to_radians().sin());
        format!("M0,0L{x:.2},{:.2}A9,9 0 1 0 {x:.2},{y:.2}Z", -y)
    };
    let (open, shut) = (mouth(38.0), mouth(2.0));
    let chomp = 0.32 / speed;
    format!(
        r##"<g><g><path fill="{PACMAN}" stroke="#000" stroke-opacity=".55" stroke-width="1.2" stroke-linejoin="round" d="{open}"><animate attributeName="d" values="{open};{shut};{open}" dur="{chomp:.2}s" repeatCount="indefinite"/></path>{}</g>{}</g>"##,
        face.rotate(dur),
        follow(s, path, step).translate(dur)
    )
}

fn ghost(s: &Scene, color: &str, walk: &[Spot], step: f64, dur: f64) -> String {
    format!(
        r##"<g><path fill="{color}" stroke="#000" stroke-opacity=".4" stroke-width="1" d="M-8,8V-1A8,8 0 0 1 8,-1V8L5.3,5.6L2.7,8L0,5.6L-2.7,8L-5.3,5.6Z"/><circle cx="-3" cy="-1.5" r="2.4" fill="#fff"/><circle cx="3" cy="-1.5" r="2.4" fill="#fff"/><circle cx="-2.4" cy="-1.2" r="1.2" fill="#1b2a6b"/><circle cx="3.6" cy="-1.2" r="1.2" fill="#1b2a6b"/>{}</g>"##,
        follow(s, walk, step).translate(dur)
    )
}
