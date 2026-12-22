//! The options of the arcade card, read from a query or `arcade_options`.
//!
//! | Name          | Meaning                                            | Default  |
//! |---------------|----------------------------------------------------|----------|
//! | `game`        | `crane`, `snake`, `bricks`, `pacman`, `tetris`, `race` or `fishing` | `crane` |
//! | `view`        | `flat` or `3d` (only the crane has `3d`)           | `flat`   |
//! | `theme`       | One of [`super::ARCADE_THEMES`]                    | `dark`   |
//! | `speed`       | 0.25 to 4; 0.5 is half speed                       | `1`      |
//! | `fill`        | Crane order: `layers`, `columns` or `weeks`        | `layers` |
//! | `pick`        | Crane load: `multiple` (a whole day) or `single`   | `multiple` |
//! | `seed`        | A whole number; changes the random order           | `7`      |
//! | `hide_border` | No border                                          | `false`  |

use super::theme::{ArcadeTheme, find_theme, theme_ids};
use crate::params::{ParamError, invalid, parse_bool};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeGame {
    #[default]
    Crane,
    Snake,
    Bricks,
    Pacman,
    Tetris,
    Race,
    Fishing,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeView {
    #[default]
    Flat,
    Iso,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadeFill {
    /// The whole bottom row first, then upward.
    #[default]
    Layers,
    /// Random weeks, each stacked from the bottom.
    Columns,
    /// Any day of any week, in random order. No week or row is finished first.
    Weeks,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ArcadePick {
    /// One container per day: the crane carries the whole stacked day at once.
    #[default]
    Multiple,
    /// One block at a time: a day is built from single blocks stacked one by one,
    /// and its colour gets darker with each block, like the profile calendar.
    Single,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcadeOptions {
    pub game: ArcadeGame,
    pub view: ArcadeView,
    pub theme: &'static ArcadeTheme,
    pub speed: f64,
    pub fill: ArcadeFill,
    pub pick: ArcadePick,
    pub seed: u64,
    pub hide_border: bool,
}

impl Default for ArcadeOptions {
    fn default() -> Self {
        Self {
            game: ArcadeGame::default(),
            view: ArcadeView::default(),
            theme: ArcadeTheme::default_theme(),
            speed: 1.0,
            fill: ArcadeFill::default(),
            pick: ArcadePick::default(),
            seed: 7,
            hide_border: false,
        }
    }
}

impl ArcadeOptions {
    /// Reads a URL query such as `game=crane&view=3d`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let pairs: Vec<_> = form_urlencoded::parse(query.as_bytes()).collect();
        Self::from_pairs(pairs.iter().map(|(k, v)| (k.as_ref(), v.as_ref())))
    }

    /// Names match in any case; unknown names and empty values are ignored and
    /// the last value wins.
    pub fn from_pairs<'a>(
        pairs: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in pairs {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let lower = value.to_ascii_lowercase();
            match name.to_ascii_lowercase().as_str() {
                "game" => {
                    options.game = match lower.as_str() {
                        "crane" => ArcadeGame::Crane,
                        "snake" => ArcadeGame::Snake,
                        "bricks" => ArcadeGame::Bricks,
                        "pacman" | "pac-man" => ArcadeGame::Pacman,
                        "tetris" => ArcadeGame::Tetris,
                        "race" => ArcadeGame::Race,
                        "fishing" => ArcadeGame::Fishing,
                        _ => {
                            return Err(invalid(
                                "game",
                                value,
                                "use crane, snake, bricks, pacman, tetris, race or fishing",
                            ));
                        }
                    };
                }
                "view" => {
                    options.view = match lower.as_str() {
                        "flat" | "2d" => ArcadeView::Flat,
                        "3d" => ArcadeView::Iso,
                        _ => return Err(invalid("view", value, "use flat or 3d")),
                    };
                }
                "theme" => {
                    options.theme = find_theme(value)
                        .ok_or_else(|| invalid("theme", value, &format!("use {}", theme_ids())))?;
                }
                "speed" => {
                    options.speed = lower
                        .parse::<f64>()
                        .ok()
                        .filter(|speed| (0.25..=4.0).contains(speed))
                        .ok_or_else(|| invalid("speed", value, "use a number from 0.25 to 4"))?;
                }
                "fill" => {
                    options.fill = match lower.as_str() {
                        "layers" => ArcadeFill::Layers,
                        "columns" => ArcadeFill::Columns,
                        "weeks" => ArcadeFill::Weeks,
                        _ => return Err(invalid("fill", value, "use layers, columns or weeks")),
                    };
                }
                "pick" => {
                    options.pick = match lower.as_str() {
                        "multiple" => ArcadePick::Multiple,
                        "single" => ArcadePick::Single,
                        _ => return Err(invalid("pick", value, "use multiple or single")),
                    };
                }
                "seed" => {
                    options.seed = lower
                        .parse()
                        .map_err(|_| invalid("seed", value, "use a whole number"))?;
                }
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        if options.view == ArcadeView::Iso && options.game != ArcadeGame::Crane {
            return Err(ParamError::Conflict(
                "`view=3d` is only for `game=crane`; every other game is 2D",
            ));
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_need_no_query() {
        assert_eq!(
            ArcadeOptions::from_query("").unwrap(),
            ArcadeOptions::default()
        );
    }

    #[test]
    fn every_game_is_read_by_name() {
        for (name, game) in [
            ("crane", ArcadeGame::Crane),
            ("snake", ArcadeGame::Snake),
            ("bricks", ArcadeGame::Bricks),
            ("pacman", ArcadeGame::Pacman),
            ("Pac-Man", ArcadeGame::Pacman),
            ("tetris", ArcadeGame::Tetris),
            ("race", ArcadeGame::Race),
            ("FISHING", ArcadeGame::Fishing),
        ] {
            let options = ArcadeOptions::from_query(&format!("game={name}")).unwrap();
            assert_eq!(options.game, game, "{name}");
        }
    }

    #[test]
    fn a_wrong_value_says_what_to_use() {
        for (query, word) in [
            ("game=pong", "bricks"),
            ("view=4d", "flat"),
            ("theme=nope", "halloween"),
            ("speed=0", "0.25"),
            ("speed=NaN", "0.25"),
            ("fill=rows", "columns"),
            ("pick=two", "single"),
            ("seed=-1", "whole"),
            ("game=snake&view=3d", "crane"),
            ("game=tetris&view=3d", "crane"),
            ("game=fishing&view=3d", "crane"),
        ] {
            let error = ArcadeOptions::from_query(query).unwrap_err().to_string();
            assert!(error.contains(word), "{query}: {error}");
        }
    }
}
