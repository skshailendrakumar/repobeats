//! Draws the hero card from made-up text and a local photo, without a token:
//! `cargo run --example hero_preview -- photo.png "theme=ember&portrait_color=original" > out.svg`

use repobeats::card::{CardOptions, HeroData, HeroOptions, render_hero};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let photo = args.next();
    let query = args.next().unwrap_or_default();
    let options = HeroOptions::from_query(&query)?;
    let mut data = HeroData {
        login: "torvalds".into(),
        name: Some("Linus Torvalds".into()),
        bio: Some("Finnish-American software engineer".into()),
        location: Some("Portland, United States".into()),
        avatar: None,
    };
    // `nobio=1` and `place=` only change this preview's made-up profile.
    if query.contains("nobio=1") {
        data.bio = None;
    }
    if let Some(path) = photo {
        data.avatar = Some(std::fs::read(path)?);
    }
    println!("{}", render_hero(&data, CardOptions::default(), &options));
    Ok(())
}
