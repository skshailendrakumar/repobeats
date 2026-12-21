//! 3D gantry crane. The gantry rolls along two fixed ground rails, then the
//! trolley slides along the girder, then the container is lowered into place.
use crate::card::arcade::crane::Step;
use crate::card::arcade::scene::{Scene, Track};
use std::collections::HashMap;
use std::fmt::Write;

const HOIST: f64 = 125.0; // underside of the girder
const CARRY: f64 = 42.0; // height of a container while travelling
const FAR: f64 = -1.5; // row of the far rail
const NEAR: f64 = 7.6; // row of the near rail

/// A solid box given in grid units (col, row) and pixels of height.
/// Only the three faces the viewer can see are drawn.
fn solid(s: &Scene, class: &str, c: (f64, f64), r: (f64, f64), z: (f64, f64)) -> String {
    let o = s.pos(0.0, 0.0);
    let p = |col: f64, row: f64, z: f64| {
        let q = s.pos(col, row);
        format!("{:.1},{:.1}", q.0 - o.0, q.1 - o.1 - z)
    };
    let left = [
        p(c.0, r.1, z.0),
        p(c.1, r.1, z.0),
        p(c.1, r.1, z.1),
        p(c.0, r.1, z.1),
    ]
    .join(" ");
    let right = [
        p(c.1, r.0, z.0),
        p(c.1, r.1, z.0),
        p(c.1, r.1, z.1),
        p(c.1, r.0, z.1),
    ]
    .join(" ");
    let top = [
        p(c.0, r.0, z.1),
        p(c.1, r.0, z.1),
        p(c.1, r.1, z.1),
        p(c.0, r.1, z.1),
    ]
    .join(" ");
    format!(
        r##"<polygon class="{class}" points="{left}"/><polygon fill="#000" opacity=".22" points="{left}"/><polygon class="{class}" points="{right}"/><polygon fill="#000" opacity=".42" points="{right}"/><polygon class="{class}" points="{top}"/>"##
    )
}

/// One leg with its wheeled carriage.
fn leg(s: &Scene, row: f64) -> String {
    let mut out = String::new();
    for col in [-0.95, 0.55] {
        out += &solid(s, "m", (col, col + 0.4), (row - 0.3, row + 0.3), (0.0, 8.0));
    }
    out += &solid(s, "a", (-1.1, 1.1), (row - 0.28, row + 0.28), (7.0, 16.0));
    out += &solid(
        s,
        "h",
        (-0.28, 0.28),
        (row - 0.22, row + 0.22),
        (16.0, HOIST),
    );
    out
}

/// Accelerate and brake, so the heavy parts read as having weight.
fn ease(track: &mut Track, t0: f64, t1: f64, from: (f64, f64), to: (f64, f64)) {
    for k in 0..=5 {
        let x = k as f64 / 5.0;
        let e = x * x * (3.0 - 2.0 * x);
        track.at(
            t0 + (t1 - t0) * x,
            format!(
                "{:.1},{:.1}",
                from.0 + (to.0 - from.0) * e,
                from.1 + (to.1 - from.1) * e
            ),
        );
    }
}

pub fn render(s: &Scene, speed: f64, steps: &[Step], layers: bool) -> String {
    let o = s.pos(0.0, 0.0);
    // offset of a grid slot from the origin, on the ground
    let at = |col: f64, row: f64| {
        let p = s.pos(col, row);
        (p.0 - o.0, p.1 - o.1)
    };
    let ground = |col: f64, row: f64| s.pos(col, row);
    let raised = |p: (f64, f64), z: f64| format!("{:.1},{:.1}", p.0, p.1 - z);

    // with single blocks the slab rides higher, clear of the tallest stack
    let carry = if layers { CARRY + 14.0 } else { CARRY };
    // where a stack of this level ends; an empty slot starts at the ground
    let base_of = |level: usize| {
        if level == 0 {
            0.0
        } else {
            s.block_height(level)
        }
    };

    let park = (s.cols as f64 - 1.0, 3.0);
    let mut here = park;
    let first_h = s.block_height(1);

    let mut gantry = Track::new(raised(at(here.0, 0.0), 0.0));
    let mut trolley = Track::new(raised(at(here.0, here.1), 0.0));
    let mut base = Track::new(raised(ground(here.0, here.1), 0.0)); // ground point under the hook
    let mut load = Track::new(raised(ground(here.0, here.1), carry));
    let mut spreader = Track::new(raised(ground(here.0, here.1), carry + first_h));
    let mut sway = Track::new("0,0");
    let mut reach = Track::new(format!("{:.1}", -(carry + first_h)));
    let mut loads: Vec<Track> = (0..6).map(|_| Track::new("0")).collect();
    let mut carrying = Track::new("0");
    let mut placed: HashMap<(usize, usize), f64> = HashMap::new();
    let mut t = 0.0;

    for step in steps {
        let c = &s.cells[step.cell];
        let level = step.level;
        let next = (c.col as f64, c.row as f64);
        // a single block sits on what the day already has; a container on the ground
        let stack_z = if layers { base_of(step.from) } else { 0.0 };
        let h = s.block_height(level) - stack_z;
        // another block for the same day goes on without any travelling
        let same = next == here;

        // a new container is clamped on
        loads[level].at(t, "1");
        carrying.at(t, "1");
        for (track, z) in [(&mut load, carry), (&mut spreader, carry + h)] {
            track.at(t, track.last());
            track.at(t, raised(ground(here.0, here.1), z));
        }
        reach.at(t, reach.last());
        reach.at(t, format!("{:.1}", -(carry + h)));

        // 1. the whole gantry rolls to the week
        let roll = if same {
            0.06
        } else {
            0.4 + (next.0 - here.0).abs() * 0.022
        } / speed;
        let lag = if next.0 > here.0 {
            -1.0
        } else if next.0 < here.0 {
            1.0
        } else {
            0.0
        };
        let mid = (next.0, here.1);
        for (track, from, to) in [
            (&mut gantry, at(here.0, 0.0), at(next.0, 0.0)),
            (&mut trolley, at(here.0, here.1), at(mid.0, mid.1)),
            (&mut base, ground(here.0, here.1), ground(mid.0, mid.1)),
        ] {
            ease(track, t, t + roll, from, to);
        }
        ease(
            &mut load,
            t,
            t + roll,
            (ground(here.0, here.1).0, ground(here.0, here.1).1 - carry),
            (ground(mid.0, mid.1).0, ground(mid.0, mid.1).1 - carry),
        );
        ease(
            &mut spreader,
            t,
            t + roll,
            (
                ground(here.0, here.1).0,
                ground(here.0, here.1).1 - carry - h,
            ),
            (ground(mid.0, mid.1).0, ground(mid.0, mid.1).1 - carry - h),
        );
        // the hanging load trails behind, then swings past when the gantry brakes
        sway.at(t, "0,0");
        sway.at(t + roll * 0.3, format!("{:.1},{:.1}", lag * 8.0, lag * 4.6));
        sway.at(
            t + roll * 0.75,
            format!("{:.1},{:.1}", lag * 3.0, lag * 1.7),
        );
        sway.at(t + roll, format!("{:.1},{:.1}", -lag * 6.0, -lag * 3.5));
        t += roll;

        // 2. the trolley slides along the girder to the weekday
        let slide = if same {
            0.06
        } else {
            0.25 + (next.1 - here.1).abs() * 0.07
        } / speed;
        for (track, from, to) in [
            (&mut trolley, at(mid.0, mid.1), at(next.0, next.1)),
            (&mut base, ground(mid.0, mid.1), ground(next.0, next.1)),
        ] {
            ease(track, t, t + slide, from, to);
        }
        for (track, z) in [(&mut load, carry), (&mut spreader, carry + h)] {
            let (a, b) = (ground(mid.0, mid.1), ground(next.0, next.1));
            ease(track, t, t + slide, (a.0, a.1 - z), (b.0, b.1 - z));
        }
        sway.at(
            t + slide * 0.5,
            format!("{:.1},{:.1}", lag * 3.0, lag * 1.7),
        );
        sway.at(t + slide, "0,0");
        t += slide;

        // 3. lower, unclamp, raise
        let p = ground(next.0, next.1);
        reach.at(t, format!("{:.1}", -(carry + h)));
        t += 0.45 / speed;
        load.at(t, raised(p, stack_z));
        spreader.at(t, raised(p, stack_z + h));
        reach.at(t, format!("{:.1}", -(stack_z + h)));
        t += 0.1 / speed;
        placed.insert((step.cell, level), t);
        loads[level].at(t, "0");
        carrying.at(t, "0");
        load.at(t, raised(p, stack_z));
        spreader.at(t, raised(p, stack_z + h));
        reach.at(t, format!("{:.1}", -(stack_z + h)));
        t += 0.3 / speed;
        spreader.at(t, raised(p, carry + h));
        reach.at(t, format!("{:.1}", -(carry + h)));
        here = next;
    }

    // hold the finished year, drive home, then clear it column by column
    for track in [&mut gantry, &mut trolley, &mut base, &mut spreader] {
        track.at(t + 0.5, track.last());
    }
    let h = steps
        .last()
        .map_or(first_h, |step| s.block_height(step.level.max(1)));
    ease(
        &mut gantry,
        t + 0.5,
        t + 3.0,
        at(here.0, 0.0),
        at(park.0, 0.0),
    );
    ease(
        &mut trolley,
        t + 0.5,
        t + 3.0,
        at(here.0, here.1),
        at(park.0, park.1),
    );
    ease(
        &mut base,
        t + 0.5,
        t + 3.0,
        ground(here.0, here.1),
        ground(park.0, park.1),
    );
    let (a, b) = (ground(here.0, here.1), ground(park.0, park.1));
    ease(
        &mut spreader,
        t + 0.5,
        t + 3.0,
        (a.0, a.1 - carry - h),
        (b.0, b.1 - carry - h),
    );
    let clear = t + 8.0;
    let dur = clear + s.cols as f64 * 0.04 + 1.5;

    let grid = s.grid_with(layers, |i, level| {
        let gone = clear + s.cells[i].col as f64 * 0.04;
        let mut tr = Track::new("0");
        if let Some(&at) = placed.get(&(i, level)) {
            tr.at(at, "0");
            tr.at(at, "1");
        }
        tr.at(gone, tr.last());
        tr.at(gone + 0.4, "0");
        tr.attr("opacity", dur, false)
    });

    // fixed rails with sleepers: the reference that makes the rolling visible
    let mut rails = String::new();
    let last = s.cols as i64 + 1;
    for row in [FAR, NEAR] {
        for col in -1..=last {
            let col = col as f64;
            let _ = write!(
                rails,
                r#"<g transform="translate({:.1},{:.1})" opacity=".55">{}</g>"#,
                o.0,
                o.1,
                solid(
                    s,
                    "m",
                    (col - 0.12, col + 0.12),
                    (row - 0.45, row + 0.45),
                    (0.0, 1.5)
                )
            );
        }
        for edge in [-0.2, 0.2] {
            let (a, b) = (
                ground(-1.4, row + edge),
                ground(last as f64 + 0.4, row + edge),
            );
            let _ = write!(
                rails,
                r#"<path class="rail" stroke-width="2" d="M{:.1},{:.1}L{:.1},{:.1}"/>"#,
                a.0,
                a.1 - 2.0,
                b.0,
                b.1 - 2.0
            );
        }
    }

    // wraps shapes drawn around grid slot (0,0) so they follow a track
    let moving = |inner: &str, track: &Track| {
        format!(
            r#"<g transform="translate({:.1},{:.1})"><g>{inner}{}</g></g>"#,
            o.0,
            o.1,
            track.translate(dur)
        )
    };

    let far = moving(&leg(s, FAR), &gantry);

    let shade = {
        let q = |c: f64, r: f64| format!("{:.1},{:.1}", at(c, r).0, at(c, r).1);
        format!(
            r##"<polygon fill="#000" opacity=".3" points="{} {} {} {}"/>"##,
            q(-0.3, FAR),
            q(0.3, FAR),
            q(0.3, NEAR),
            q(-0.3, NEAR)
        )
    };
    let mut front = moving(&shade, &gantry);

    // shadow of the carried container on the floor
    let _ = write!(
        front,
        r##"<g opacity="0">{}<g><polygon fill="#000" opacity=".45" points="0,-9 15,0 0,9 -15,0"/>{}</g></g>"##,
        carrying.attr("opacity", dur, true),
        base.translate(dur)
    );

    // cables: x follows the trolley, the lower end follows the spreader and swings
    let mut cables = String::new();
    for x in [-7.0, 7.0] {
        let _ = write!(
            cables,
            r#"<line x1="{x}" y1="-{HOIST}" x2="{x}" y2="0" style="stroke:var(--text)" stroke-width="1.5">{}</line>"#,
            reach.attr("y2", dur, false)
        );
    }
    front += &moving(&cables, &trolley);

    let mut boxes = String::new();
    for (level, track) in loads.iter().enumerate().skip(1) {
        // a whole container, or just the slab that lifts a stack one level
        let z = if layers {
            s.block_height(level) - base_of(level - 1)
        } else {
            s.block_height(level)
        };
        let _ = write!(
            boxes,
            r#"<g opacity="0">{}{}</g>"#,
            s.shape_z(&format!("l{level}"), z, 1.0),
            track.attr("opacity", dur, true)
        );
    }
    let clamp = r##"<polygon class="a" points="0,-11 19,0 0,11 -19,0"/><polygon class="a" points="-19,0 0,11 0,15 -19,4"/><polygon class="a" points="19,0 0,11 0,15 19,4"/><polygon fill="#000" opacity=".35" points="-19,0 0,11 19,0 19,4 0,15 -19,4"/>"##;
    let _ = write!(
        front,
        r#"<g><g>{boxes}{}</g><g>{clamp}{}</g>{}</g>"#,
        load.translate(dur),
        spreader.translate(dur),
        sway.translate(dur)
    );

    // near leg, girder with warning stripes, beacon
    let mut girder = leg(s, NEAR);
    girder += &solid(
        s,
        "h",
        (-0.4, 0.4),
        (FAR - 0.4, NEAR + 0.4),
        (HOIST, HOIST + 13.0),
    );
    let mut row = FAR + 0.3;
    while row < NEAR {
        let q = |r: f64, z: f64| format!("{:.1},{:.1}", at(0.4, r).0, at(0.4, r).1 - z);
        let _ = write!(
            girder,
            r##"<polygon fill="#000" opacity=".6" points="{} {} {} {}"/>"##,
            q(row, HOIST),
            q(row + 0.45, HOIST),
            q(row + 0.9, HOIST + 13.0),
            q(row + 0.45, HOIST + 13.0)
        );
        row += 1.4;
    }
    let lamp = at(0.0, FAR);
    let _ = write!(
        girder,
        r#"<circle class="a" cx="{:.1}" cy="{:.1}" r="5"><animate attributeName="opacity" values="1;.15;1" dur="0.9s" repeatCount="indefinite"/></circle>"#,
        lamp.0,
        lamp.1 - HOIST - 19.0
    );
    front += &moving(&girder, &gantry);

    // trolley and operator cab riding on top of the girder
    let mut car = solid(
        s,
        "a",
        (-0.6, 0.6),
        (-0.6, 0.6),
        (HOIST + 13.0, HOIST + 25.0),
    );
    car += &solid(
        s,
        "t",
        (-0.3, 0.3),
        (-0.3, 0.3),
        (HOIST + 25.0, HOIST + 31.0),
    );
    front += &moving(&car, &trolley);

    s.page(
        "the gantry rolls, the trolley slides, the container drops into place",
        &format!("<g class=\"actor\">{rails}{far}</g>{grid}"),
        &front,
    )
}
