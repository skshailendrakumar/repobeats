//! A crane places one container per active day. Order is random, but lower rows
//! always go in before the rows above them.
use super::options::{ArcadeFill, ArcadeOptions};
use super::rng::Rng;
use super::scene::{Scene, Track, xy};
use std::fmt::Write;

const RAIL_Y: f64 = 92.0; // flat view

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

pub fn render(s: &Scene, speed: f64, order: &[usize]) -> String {
    // where the trolley sits above a slot, and how far the hook must drop
    let top = |col: f64, row: f64| (s.pos(col, row).0, RAIL_Y);
    let drop_to = |col: f64, row: f64| s.pos(col, row).1 - top(col, row).1;
    let short: f64 = 22.0; // hook depth while travelling

    let park = (s.cols as f64, 3.0);
    let mut placed = vec![0.0; s.cells.len()];
    let mut trolley = Track::new(xy(top(park.0, park.1)));
    let mut gantry = Track::new(xy(s.pos(park.0, 0.0)));
    let mut cable = Track::new(format!("{short:.1}"));
    let mut hook = Track::new(format!("0,{short:.1}"));
    let mut loads: Vec<Track> = (0..6).map(|_| Track::new("0")).collect();
    // the claw grips the top of whatever container it carries
    let claw_y = |_: usize| -9.0;
    let claw_at = |level: usize| format!("0,{:.1}", claw_y(level));
    let mut claw = Track::new(claw_at(1));
    let mut t = 0.0;
    let mut here = park;

    for &i in order {
        let c = &s.cells[i];
        let next = (c.col as f64, c.row as f64);
        let dist = (next.0 - here.0).abs() + (next.1 - here.1).abs();
        let travel = (0.3 + dist * 0.012) / speed;
        // a new container appears on the hook, then travels
        loads[c.level].at(t, "1");
        claw.at(t, claw.last());
        claw.at(t, claw_at(c.level));
        trolley.at(t, trolley.last());
        gantry.at(t, gantry.last());
        t += travel;
        trolley.at(t, xy(top(next.0, next.1)));
        gantry.at(t, xy(s.pos(next.0, 0.0)));
        // lower
        let depth = drop_to(next.0, next.1);
        cable.at(t, format!("{:.1}", short + claw_y(c.level) - 8.0));
        hook.at(t, format!("0,{short:.1}"));
        t += 0.32 / speed;
        cable.at(t, format!("{:.1}", depth + claw_y(c.level) - 8.0));
        hook.at(t, format!("0,{depth:.1}"));
        // release
        t += 0.08 / speed;
        placed[i] = t;
        loads[c.level].at(t, "0");
        cable.at(t, format!("{:.1}", depth + claw_y(c.level) - 8.0));
        hook.at(t, format!("0,{depth:.1}"));
        // raise
        t += 0.2 / speed;
        cable.at(t, format!("{:.1}", short + claw_y(c.level) - 8.0));
        hook.at(t, format!("0,{short:.1}"));
        here = next;
    }
    trolley.at(t, trolley.last());
    gantry.at(t, gantry.last());
    trolley.at(t + 1.0, xy(top(park.0, park.1)));
    gantry.at(t + 1.0, xy(s.pos(park.0, 0.0)));

    // hold the finished year, then clear it column by column
    let clear = t + 6.0;
    let dur = clear + s.cols as f64 * 0.04 + 1.5;
    let grid = s.grid(|i| {
        let gone = clear + s.cells[i].col as f64 * 0.04;
        let mut tr = Track::new("0");
        tr.at(placed[i], "0");
        tr.at(placed[i], "1");
        tr.at(gone, "1");
        tr.at(gone + 0.4, "0");
        tr.attr("opacity", dur, false)
    });

    let mut body = String::new();
    let (x0, x1) = (s.pos(-1.0, 0.0).0, s.pos(s.cols as f64 + 1.0, 0.0).0);
    let _ = write!(
        body,
        r#"<path class="rail" stroke-width="4" d="M{x0:.1},{RAIL_Y}H{x1:.1}M{x0:.1},{RAIL_Y}V310M{x1:.1},{RAIL_Y}V310"/>"#
    );

    let mut boxes = String::new();
    for (level, track) in loads.iter().enumerate().skip(1) {
        let _ = write!(
            boxes,
            r#"<g opacity="0">{}{}</g>"#,
            s.shape(&format!("l{level}"), level, 1.0),
            track.attr("opacity", dur, true)
        );
    }
    let _ = write!(
        body,
        r#"<g><line x1="0" y1="0" x2="0" y2="0" style="stroke:var(--text)" stroke-width="1.5">{}</line><g>{boxes}<g><path d="M-10,5L-9,-2L0,-8L9,-2L10,5" fill="none" style="stroke:var(--accent)" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>{}</g>{}</g><rect class="h" x="-17" y="-8" width="34" height="14" rx="4"/>{}</g>"#,
        cable.attr("y2", dur, false),
        claw.translate(dur),
        hook.translate(dur),
        trolley.translate(dur)
    );

    s.page(
        "the crane stacks the year from the bottom row up",
        &grid,
        &body,
    )
}
