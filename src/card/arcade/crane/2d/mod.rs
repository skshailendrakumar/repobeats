//! The flat (2D) container crane: a trolley runs along a rail above the grid and
//! lowers each container into its slot.
use crate::card::arcade::crane::Step;
use crate::card::arcade::scene::{Scene, Track, xy};
use std::collections::HashMap;
use std::fmt::Write;

const RAIL_Y: f64 = 92.0;

pub fn render(s: &Scene, speed: f64, steps: &[Step], layers: bool) -> String {
    // where the trolley sits above a slot, and how far the hook must drop
    let top = |col: f64, row: f64| (s.pos(col, row).0, RAIL_Y);
    let drop_to = |col: f64, row: f64| s.pos(col, row).1 - top(col, row).1;
    let short: f64 = 22.0; // hook depth while travelling

    let park = (s.cols as f64, 3.0);
    let mut placed: HashMap<(usize, usize), f64> = HashMap::new();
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

    for step in steps {
        let c = &s.cells[step.cell];
        let level = step.level;
        let next = (c.col as f64, c.row as f64);
        let dist = (next.0 - here.0).abs() + (next.1 - here.1).abs();
        // another block for the same day goes on without any travelling
        let travel = if dist == 0.0 {
            0.12 / speed
        } else {
            (0.3 + dist * 0.012) / speed
        };
        // a new container appears on the hook, then travels
        loads[level].at(t, "1");
        claw.at(t, claw.last());
        claw.at(t, claw_at(level));
        trolley.at(t, trolley.last());
        gantry.at(t, gantry.last());
        t += travel;
        trolley.at(t, xy(top(next.0, next.1)));
        gantry.at(t, xy(s.pos(next.0, 0.0)));
        // lower
        let depth = drop_to(next.0, next.1);
        cable.at(t, format!("{:.1}", short + claw_y(level) - 8.0));
        hook.at(t, format!("0,{short:.1}"));
        t += 0.32 / speed;
        cable.at(t, format!("{:.1}", depth + claw_y(level) - 8.0));
        hook.at(t, format!("0,{depth:.1}"));
        // release
        t += 0.08 / speed;
        placed.insert((step.cell, level), t);
        loads[level].at(t, "0");
        cable.at(t, format!("{:.1}", depth + claw_y(level) - 8.0));
        hook.at(t, format!("0,{depth:.1}"));
        // raise
        t += 0.2 / speed;
        cable.at(t, format!("{:.1}", short + claw_y(level) - 8.0));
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
