//! Every active day is a fish, as big and as bright as its colour level, swimming
//! where the day sits in the calendar. A boat sails along the surface, mostly from
//! the first week to the last, and lowers a hook for one fish at a time. Days
//! without contributions are plankton. When every fish is caught the sea fills up
//! again.
use super::options::ArcadeOptions;
use super::rng::Rng;
use super::scene::{Scene, Track, xy};
use std::fmt::Write;

const SURFACE: f64 = 126.0; // y of the water line
const BOTTOM: f64 = 312.0;
const ROD: (f64, f64) = (14.0, -12.0); // where the line leaves the boat
const SAIL: f64 = 380.0; // pixels per second at speed 1
const DOWN: f64 = 800.0;
const UP: f64 = 1000.0;

pub fn render(s: &Scene, options: &ArcadeOptions) -> String {
    let mut rng = Rng::new(options.seed);
    let pace = options.speed;

    // the boat works from left to right, with the days of nearby weeks mixed up
    let mut order: Vec<usize> = (0..s.cells.len())
        .filter(|&i| s.cells[i].level > 0)
        .collect();
    let key: Vec<usize> = order
        .iter()
        .map(|&i| s.cells[i].col * 4 + rng.below(9))
        .collect();
    let mut keyed: Vec<(usize, usize)> = key.into_iter().zip(order.drain(..)).collect();
    keyed.sort_by_key(|&(k, i)| (k, s.cells[i].row));
    let order: Vec<usize> = keyed.into_iter().map(|(_, i)| i).collect();

    let sea_left = s.pos(-1.6, 0.0).0;
    let sea_right = s.pos(s.cols as f64 + 0.6, 0.0).0;
    let home = sea_left + 24.0;

    let mut boat = Track::new(xy((home, SURFACE)));
    let mut cable = Track::new("0");
    let mut hook = Track::new(format!("{:.1},0", ROD.0));
    let mut loads: Vec<Track> = (0..6).map(|_| Track::new("0")).collect();
    let mut caught = vec![0.0; s.cells.len()];
    let mut t = 0.8 / pace;
    let mut here = home;
    for &i in &order {
        let c = &s.cells[i];
        let (fx, fy) = s.pos(c.col as f64, c.row as f64);
        let depth = fy - SURFACE;
        // sail so the line hangs above the fish
        let to = (fx - ROD.0).clamp(sea_left, sea_right);
        boat.at(t, boat.last());
        t += ((to - here).abs() / SAIL + 0.03) / pace;
        boat.at(t, xy((to, SURFACE)));
        here = to;
        // lower
        cable.at(t, cable.last());
        hook.at(t, hook.last());
        t += (0.05 + depth / DOWN) / pace;
        cable.at(t, format!("{depth:.1}"));
        hook.at(t, format!("{:.1},{depth:.1}", ROD.0));
        // the fish bites and is pulled up with the hook
        caught[i] = t;
        loads[c.level].at(t, "0");
        loads[c.level].at(t, "1");
        t += 0.06 / pace;
        cable.at(t, cable.last());
        hook.at(t, hook.last());
        t += (0.05 + depth / UP) / pace;
        cable.at(t, "0");
        hook.at(t, format!("{:.1},0", ROD.0));
        loads[c.level].at(t, "1");
        loads[c.level].at(t, "0");
    }
    boat.at(t, boat.last());
    // with nothing to catch the boat just sails across the sea and back
    if order.is_empty() {
        t = 6.0 / pace;
        boat.at(t, xy((sea_right - 24.0, SURFACE)));
    }
    t += 1.2 / pace;
    boat.at(t, xy((home, SURFACE)));

    let end = t;
    let dur = end + 4.0;
    let (sea, fish) = sea_and_fish(s, &mut rng, &caught, end, dur);

    let mut hooked = String::new();
    for (level, track) in loads.iter().enumerate().skip(1) {
        let _ = write!(
            hooked,
            r#"<g opacity="0" transform="translate(0,{:.1}) rotate(-90)">{}{}</g>"#,
            6.0 * size(level),
            fish_shape(level, ""),
            track.attr("opacity", dur, true)
        );
    }
    let _ = write!(
        hooked,
        r##"<path d="M0,-3V3Q0,6 -3,5" fill="none" style="stroke:var(--hero)" stroke-width="1.6" stroke-linecap="round"/>"##
    );
    let (rx, ry) = ROD;
    let body = format!(
        r##"<g><g><path d="M-16,-5H17L11,4H-10Z" fill="#8b5a2b"/><line x1="0" y1="-5" x2="0" y2="-26" style="stroke:var(--muted)" stroke-width="1.5"/><path d="M1.5,-26V-8H13Z" style="fill:var(--text)" opacity=".92"/><path d="M-1.5,-25V-12H-11Z" style="fill:var(--text)" opacity=".6"/><line x1="8" y1="-5" x2="{rx}" y2="{ry}" style="stroke:var(--muted)" stroke-width="1.5" stroke-linecap="round"/><line x1="{rx}" y1="{ry}" x2="{rx}" y2="0" style="stroke:var(--text)" stroke-width="1">{}</line><g>{hooked}{}</g><animateTransform attributeName="transform" type="translate" values="0,0;0,-2;0,0" dur="2.4s" repeatCount="indefinite"/></g>{}</g>"##,
        cable.attr("y2", dur, false),
        hook.translate(dur),
        boat.translate(dur),
    );

    s.page(
        "every active day is a fish, the boat catches them all and the sea fills up again",
        &format!("{sea}{fish}"),
        &body,
    )
}

/// Scale of a fish of a colour level.
fn size(level: usize) -> f64 {
    0.6 + 0.1 * level as f64
}

/// A fish facing right, centred on the origin, filled by the colour of its level.
fn fish_shape(level: usize, extra: &str) -> String {
    let k = size(level);
    format!(
        r##"<g class="l{level}"{extra}><ellipse rx="{:.1}" ry="{:.1}"/><path d="M{:.1},0L{:.1},{:.1}L{:.1},{:.1}Z"/><circle cx="{:.1}" cy="{:.1}" r="{:.1}" fill="#0b1020"/></g>"##,
        6.0 * k,
        3.7 * k,
        -4.5 * k,
        -10.0 * k,
        -4.2 * k,
        -10.0 * k,
        4.2 * k,
        3.0 * k,
        -0.9 * k,
        0.9 * k
    )
}

/// The water with its waves, and a fish (or a speck of plankton) for every day.
fn sea_and_fish(s: &Scene, rng: &mut Rng, caught: &[f64], end: f64, dur: f64) -> (String, String) {
    let (left, right) = (s.pos(-1.6, 0.0).0, s.pos(s.cols as f64 + 0.6, 0.0).0);
    let mut sea = format!(
        r##"<defs><linearGradient id="sea" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#2f8cff" stop-opacity=".30"/><stop offset="1" stop-color="#0b3a7a" stop-opacity=".48"/></linearGradient><clipPath id="sea-clip"><rect x="{left:.1}" y="{:.1}" width="{:.1}" height="{:.1}" rx="8"/></clipPath></defs><rect x="{left:.1}" y="{SURFACE}" width="{:.1}" height="{:.1}" rx="8" fill="url(#sea)"/>"##,
        SURFACE - 6.0,
        right - left,
        BOTTOM - SURFACE + 6.0,
        right - left,
        BOTTOM - SURFACE
    );
    // a wave is 28 px long, so sliding it by 28 px loops without a jump
    let mut wave = format!("M{:.1},{SURFACE}", left - 28.0);
    for _ in 0..((right - left) / 28.0).ceil() as usize + 3 {
        wave.push_str("q7,-5 14,0q7,5 14,0");
    }
    let _ = write!(
        sea,
        r##"<g clip-path="url(#sea-clip)"><path d="{wave}" fill="none" stroke="#7cc4ff" stroke-width="2" opacity=".85"><animateTransform attributeName="transform" type="translate" values="0,0;28,0" dur="1.6s" repeatCount="indefinite"/></path></g>"##
    );

    let mut fish = String::new();
    for (i, c) in s.cells.iter().enumerate() {
        let (x, y) = s.pos(c.col as f64, c.row as f64);
        if c.level == 0 {
            let _ = write!(
                fish,
                r#"<circle class="l0" cx="{x:.1}" cy="{y:.1}" r="1.4" opacity=".7"/>"#
            );
            continue;
        }
        let flip = if rng.below(2) == 0 {
            ""
        } else {
            " scale(-1,1)"
        };
        let swim = 2.2 + rng.below(20) as f64 / 10.0;
        let from = -(rng.below(30) as f64) / 10.0;
        let mut gone = Track::new("1");
        gone.at(caught[i], "1");
        gone.at(caught[i], "0");
        gone.at(end + 1.5, "0");
        gone.at(end + 3.0, "1");
        let _ = write!(
            fish,
            r#"<g class="blk" transform="translate({x:.1},{y:.1}){flip}">{}{}</g>"#,
            fish_shape(c.level, ""),
            // the animated group is the fish itself, so the swim is added around it
            format_args!(
                r#"<animateTransform attributeName="transform" type="translate" additive="sum" values="0,0;2.5,-1;0,0;-2.5,1;0,0" dur="{swim:.1}s" begin="{from:.1}s" repeatCount="indefinite"/>{}"#,
                gone.attr("opacity", dur, false)
            )
        );
    }
    (sea, fish)
}
