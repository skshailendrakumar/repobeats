//! Brick breaker simulated in grid space: active days are bricks, the paddle
//! never misses and aims each return at a brick that is still standing.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{Scene, Track, xy};
use std::fmt::Write;

const SPEED: f64 = 22.0; // grid cells per second at speed 1
const PADDLE_ROW: f64 = 11.0;
const CEILING: f64 = -1.0;
const DT: f64 = 0.01; // simulation step, in cells travelled
const MAX_VX: f64 = 0.92; // flattest return angle (horizontal share of the direction)
// Used when returns stop breaking bricks. The last few bricks can sit too far
// to the side to reach at MAX_VX, and the ball then repeats the same path for
// ever. A flatter shot always reaches them.
const MAX_VX_STUCK: f64 = 0.998;
const STUCK_RETURNS: u32 = 3; // returns without a broken brick before aiming flatter

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let (speed, seed) = (options.speed, options.seed);
    let mut rng = Rng::new(seed);
    let cps = SPEED * speed;
    let mut brick: Vec<Vec<Option<usize>>> = vec![vec![None; 7]; s.cols];
    let mut left = 0;
    for (i, c) in s.cells.iter().enumerate() {
        if c.level > 0 {
            brick[c.col][c.row] = Some(i);
            left += 1;
        }
    }
    let (min_x, max_x) = (-0.7, s.cols as f64 - 0.3);
    let mut broken = vec![0.0; s.cells.len()];
    let (mut x, mut y) = (s.cols as f64 / 2.0, PADDLE_ROW);
    let (mut vx, mut vy): (f64, f64) = (0.6, -0.8);
    let mut travelled = 0.0;
    let mut idle_returns = 0u32; // paddle returns since the last broken brick
    let mut ball = vec![(0.0, x, y)];
    let mut paddle = vec![(0.0, x)];
    // a brick is one cell wide, its row is round(y)
    let lookup = |b: &Vec<Vec<Option<usize>>>, x: f64, y: f64| -> Option<(usize, usize)> {
        let (c, r) = (x.round(), y.round());
        if c < 0.0 || r < 0.0 || c >= b.len() as f64 || r >= 7.0 {
            return None;
        }
        b[c as usize][r as usize].map(|_| (c as usize, r as usize))
    };

    while left > 0 && travelled < 40_000.0 {
        travelled += DT;
        let (nx, ny) = (x + vx * DT, y + vy * DT);
        let mut bounced = false;
        if nx < min_x || nx > max_x {
            vx = -vx;
            bounced = true;
        }
        if ny < CEILING {
            vy = -vy;
            bounced = true;
        }
        if let Some((c, r)) = lookup(&brick, nx, ny) {
            let i = brick[c][r].take().unwrap();
            broken[i] = travelled / cps;
            left -= 1;
            idle_returns = 0;
            // flip the axis on which the ball crossed into the brick
            if x.round() != nx.round() {
                vx = -vx;
            } else {
                vy = -vy;
            }
            bounced = true;
        }
        if vy > 0.0 && ny >= PADDLE_ROW {
            y = PADDLE_ROW;
            paddle.push((travelled / cps, x));
            // aim at a random standing brick
            let standing: Vec<(usize, usize)> = (0..s.cols)
                .flat_map(|c| (0..7).map(move |r| (c, r)))
                .filter(|&(c, r)| brick[c][r].is_some())
                .collect();
            idle_returns += 1;
            if !standing.is_empty() {
                let max_vx = if idle_returns > STUCK_RETURNS {
                    MAX_VX_STUCK
                } else {
                    MAX_VX
                };
                let (c, r) = standing[rng.below(standing.len())];
                let (dx, dy) = (c as f64 - x, r as f64 - y);
                let len = dx.hypot(dy);
                vx = (dx / len).clamp(-max_vx, max_vx);
                vy = -(1.0 - vx * vx).sqrt();
            }
            bounced = true;
        }
        if bounced {
            ball.push((travelled / cps, x, y));
        } else {
            x = nx;
            y = ny;
        }
    }
    let end = travelled / cps;
    ball.push((end, x, y));
    let dur = end + 4.0;

    let grid = s.grid(|i| {
        let mut t = Track::new("1");
        t.at(broken[i], "1");
        t.at(broken[i], "0");
        t.at(end + 1.5, "0");
        t.at(end + 3.0, "1");
        t.attr("opacity", dur, false)
    });

    let lift = s.block_height(1);
    let screen = |x: f64, y: f64| {
        let p = s.pos(x, y);
        (p.0, p.1 - lift)
    };
    let mut ball_track = Track::new(xy(screen(ball[0].1, ball[0].2)));
    for &(t, x, y) in &ball[1..] {
        ball_track.at(t, xy(screen(x, y)));
    }
    let mut pad_track = Track::new(xy(s.pos(paddle[0].1, PADDLE_ROW + 0.6)));
    for &(t, x) in &paddle[1..] {
        pad_track.at(t, xy(s.pos(x, PADDLE_ROW + 0.6)));
    }
    let mut body = String::new();
    let (a, b) = (s.pos(-2.0, 0.0), s.pos(2.0, 0.0));
    let _ = write!(
        body,
        r#"<g><line x1="{:.1}" y1="{:.1}" x2="{:.1}" y2="{:.1}" style="stroke:var(--accent)" stroke-width="10" stroke-linecap="round"/>{}</g>"#,
        (a.0 - b.0) / 2.0,
        (a.1 - b.1) / 2.0,
        (b.0 - a.0) / 2.0,
        (b.1 - a.1) / 2.0,
        pad_track.translate(dur)
    );
    let _ = write!(
        body,
        r#"<g><circle class="h" r="7"/>{}</g>"#,
        ball_track.translate(dur)
    );

    s.page(
        "every active day is a brick, the wall rebuilds when it is cleared",
        &grid,
        &body,
    )
}
