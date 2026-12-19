//! The arcade card: the contribution calendar of a user played as a game.
//! Everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`ARCADE_THEMES`])
//! - `options.rs`: the options read from a query ([`ArcadeOptions`])
//! - `scene.rs`: the grid, the two projections and the SVG page
//! - `snake.rs`, `bricks.rs`: the 2D games
//! - `crane.rs`, `crane3d.rs`: the container crane, flat and isometric
//!
//! The data is fetched by `Collector::contributions` in `src/collector.rs`.
//! The animations are SMIL, so the card works in a README without scripts.

mod bricks;
mod crane;
mod crane3d;
mod options;
mod rng;
mod scene;
mod snake;
mod theme;

pub use options::{ArcadeFill, ArcadeGame, ArcadeOptions, ArcadePick, ArcadeView};
pub use theme::{ARCADE_THEMES, ArcadeTheme, find_theme as find_arcade_theme};

use crate::{card::CardOptions, model::ContributionCalendar};
use scene::Scene;

/// Draws the arcade card. With `animate` off it is the finished calendar.
pub fn render_arcade(
    calendar: &ContributionCalendar,
    card: CardOptions,
    options: &ArcadeOptions,
) -> String {
    let scene = Scene::new(calendar, card, options);
    if !card.animate {
        let grid = scene.grid(|_| String::new());
        return scene.page("the contribution calendar of the last year", &grid, "");
    }
    match (options.game, options.view) {
        (ArcadeGame::Snake, _) => snake::render(&scene, options),
        (ArcadeGame::Bricks, _) => bricks::render(&scene, options),
        (ArcadeGame::Crane, view) => {
            let order = crane::order(&scene, options);
            let steps = crane::steps(&scene, options, &order);
            let single = options.pick == ArcadePick::Single;
            // single blocks are many short trips, so they move at a calmer pace
            let pace = if single {
                options.speed * 0.6
            } else {
                options.speed
            };
            match view {
                ArcadeView::Flat => crane::render(&scene, pace, &steps, single),
                ArcadeView::Iso => crane3d::render(&scene, pace, &steps, single),
            }
        }
    }
}
