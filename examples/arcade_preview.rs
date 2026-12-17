//! Writes the arcade cards of a made-up calendar to `docs/assets/`:
//! `cargo run --example arcade_preview`.

use chrono::{Days, NaiveDate};
use repobeats::{
    card::{ArcadeOptions, CardOptions, render_arcade},
    model::ContributionCalendar,
};

fn main() -> anyhow::Result<()> {
    let first = NaiveDate::from_ymd_opt(2025, 1, 1).expect("a real date");
    let days = (0..365_u64)
        .map(|i| {
            // uneven but fixed, with quiet and busy months
            let noise = (i * 7919 + 13) % 101;
            let busy = if (i / 30) % 3 == 0 { 70 } else { 35 };
            let count = if noise >= busy {
                0
            } else {
                1 + (i * 31 % 17) as u32
            };
            (first + Days::new(i), count)
        })
        .collect();
    let calendar = ContributionCalendar {
        login: "octocat".into(),
        name: None,
        days,
    };
    for (file, query) in [
        ("arcade-crane", "game=crane"),
        ("arcade-crane-3d", "game=crane&view=3d"),
        ("arcade-snake", "game=snake"),
        ("arcade-bricks", "game=bricks"),
    ] {
        let options = ArcadeOptions::from_query(query)?;
        let svg = render_arcade(&calendar, CardOptions::default(), &options);
        std::fs::write(format!("docs/assets/{file}.svg"), svg)?;
    }
    Ok(())
}
