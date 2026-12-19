use chrono::{Days, NaiveDate};
use repobeats::{
    card::{ARCADE_THEMES, ArcadeOptions, CardOptions, render_arcade},
    model::ContributionCalendar,
};

const QUERIES: [&str; 9] = [
    "game=crane",
    "game=crane&view=3d",
    "game=crane&fill=columns&speed=4",
    "game=crane&pick=multiple",
    "game=crane&pick=single",
    "game=crane&pick=single&view=3d",
    "game=crane&pick=single&view=3d&fill=columns&speed=4",
    "game=snake",
    "game=bricks",
];

fn calendar(days: u64, count: impl Fn(u64) -> u32) -> ContributionCalendar {
    let first = NaiveDate::from_ymd_opt(2025, 3, 5).unwrap();
    ContributionCalendar {
        login: "octocat".into(),
        name: None,
        days: (0..days)
            .map(|i| (first + Days::new(i), count(i)))
            .collect(),
    }
}

fn draw(data: &ContributionCalendar, query: &str, card: CardOptions) -> String {
    render_arcade(data, card, &ArcadeOptions::from_query(query).unwrap())
}

/// `keyTimes` must run from 0 to 1 without going back, or the browser drops
/// the animation.
fn assert_timelines_are_valid(svg: &str, query: &str) {
    for part in svg.split("keyTimes=\"").skip(1) {
        let times: Vec<f64> = part
            .split('"')
            .next()
            .unwrap()
            .split(';')
            .map(|time| time.parse().unwrap())
            .collect();
        assert_eq!(times.first(), Some(&0.0), "{query}");
        assert_eq!(times.last(), Some(&1.0), "{query}");
        assert!(times.windows(2).all(|pair| pair[0] <= pair[1]), "{query}");
    }
    assert!(!svg.contains("NaN"), "{query}");
}

#[test]
fn every_game_draws_full_sparse_and_empty_years() {
    let calendars = [
        calendar(365, |i| (i % 5) as u32),
        calendar(365, |_| 9),
        calendar(365, |_| 0),
        calendar(1, |_| 3),
        calendar(0, |_| 0),
    ];
    for data in &calendars {
        for query in QUERIES {
            let svg = draw(data, query, CardOptions::default());
            assert!(
                svg.starts_with("<svg") && svg.ends_with("</svg>"),
                "{query}"
            );
            assert!(svg.contains("width=\"814\""), "{query}");
            assert_timelines_are_valid(&svg, query);
        }
    }
}

#[test]
fn a_seed_always_draws_the_same_card() {
    let data = calendar(365, |i| (i % 3) as u32);
    for query in QUERIES {
        let card = CardOptions::default();
        assert_eq!(draw(&data, query, card), draw(&data, query, card));
    }
    let card = CardOptions::default();
    assert_ne!(draw(&data, "seed=1", card), draw(&data, "seed=2", card),);
}

#[test]
fn animate_false_writes_a_still_card() {
    let data = calendar(365, |i| (i % 4) as u32);
    let still = CardOptions {
        animate: false,
        ..CardOptions::default()
    };
    for query in QUERIES {
        let svg = draw(&data, query, still);
        assert!(!svg.contains("<animate"), "{query}");
    }
}

#[test]
fn the_github_themes_use_githubs_colors() {
    let data = calendar(365, |i| (i % 9) as u32);
    let card = CardOptions::default();
    for (theme, colors) in [
        ("github", ["#9be9a8", "#216e39", "#0e4429", "#39d353"]),
        (
            "github-halloween",
            ["#ffee4a", "#03001c", "#631c03", "#fddf68"],
        ),
    ] {
        let svg = draw(&data, &format!("theme={theme}"), card);
        for color in colors {
            assert!(svg.contains(color), "{theme} {color}");
        }
        // empty plus four levels, like GitHub, on the calendar and in the legend
        assert!(
            !svg.contains(r#"<g class="blk"><rect class="l5""#),
            "{theme}"
        );
        assert_eq!(svg.matches(r#"width="15" height="15""#).count(), 5);
    }
}

#[test]
fn every_theme_is_accepted_and_the_login_is_escaped() {
    let mut data = calendar(30, |_| 1);
    data.login = "<a&b>".into();
    for theme in &ARCADE_THEMES {
        let svg = draw(
            &data,
            &format!("theme={}", theme.id),
            CardOptions::default(),
        );
        assert!(svg.contains(theme.palette.bg), "{}", theme.id);
        assert!(svg.contains("&lt;a&amp;b&gt;") && !svg.contains("<a&b>"));
    }
}

#[test]
fn single_pick_stacks_one_block_per_level_and_ends_on_the_real_colour() {
    // counts 1..=40 so every level of the theme shows up
    let data = calendar(120, |i| 1 + (i % 40) as u32);
    for view in ["flat", "3d"] {
        let whole = draw(
            &data,
            &format!("game=crane&view={view}&pick=multiple"),
            CardOptions::default(),
        );
        let single = draw(
            &data,
            &format!("game=crane&view={view}&pick=single"),
            CardOptions::default(),
        );
        let blocks = |svg: &str| svg.matches("class=\"blk\"").count();
        // one block per day when a whole day is carried, several when stacked
        assert_eq!(blocks(&whole), 120, "{view}");
        assert!(blocks(&single) > blocks(&whole), "{view}");
        assert_timelines_are_valid(&single, view);
        // the finished card is the same calendar, so the top level is the same
        let still = |query: &str| {
            draw(
                &data,
                query,
                CardOptions {
                    animate: false,
                    ..CardOptions::default()
                },
            )
        };
        assert_eq!(
            still(&format!("game=crane&view={view}&pick=single")),
            still(&format!("game=crane&view={view}&pick=multiple")),
            "{view}"
        );
    }
}

#[test]
fn single_pick_never_carries_more_blocks_than_contributions() {
    // one contribution a day is one block a day, whatever the level cuts say
    let data = calendar(30, |_| 1);
    let whole = draw(&data, "game=crane&pick=multiple", CardOptions::default());
    let single = draw(&data, "game=crane&pick=single", CardOptions::default());
    assert_eq!(
        whole.matches("class=\"blk\"").count(),
        single.matches("class=\"blk\"").count()
    );
}
