//! The options of the hero card, read from a query or `hero_options`.
//!
//! | Name             | Meaning                                                        | Default            |
//! |------------------|----------------------------------------------------------------|--------------------|
//! | `theme`          | One of the card's themes, see [`super::HERO_THEMES`]           | `ember`            |
//! | `accent`         | Hex color that replaces the theme's accent                     | theme              |
//! | `name`           | Text of the dot banner, up to 24 characters; long names wrap   | the profile name   |
//! | `description`    | The line under the banner                                      | the profile's bio  |
//! | `location`       | The city                                                       | the profile's city |
//! | `portrait_color` | `theme` (the photo's shading in theme colors) or `original`    | `theme`            |
//! | `cells`          | Cells per side of the portrait, 12 to 64                       | `36`               |
//! | `hide_portrait`  | Draw the banner only                                           | `false`            |
//! | `hide_border`    | No border                                                      | `false`            |

use super::{
    portrait::PortraitColor,
    theme::{HeroTheme, find_theme, theme_ids},
};
use crate::{
    card::Rgb,
    params::{ParamError, invalid, parse_bool},
};

pub const MIN_CELLS: usize = 12;
pub const MAX_CELLS: usize = 64;
pub const DEFAULT_CELLS: usize = 36;

/// The longest banner text; more is cut, without an ellipsis.
pub const MAX_NAME: usize = 24;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeroOptions {
    pub theme: &'static HeroTheme,
    pub accent: Option<Rgb>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub portrait_color: PortraitColor,
    pub cells: usize,
    pub hide_portrait: bool,
    pub hide_border: bool,
}

impl Default for HeroOptions {
    fn default() -> Self {
        Self {
            theme: HeroTheme::default_theme(),
            accent: None,
            name: None,
            description: None,
            location: None,
            portrait_color: PortraitColor::Theme,
            cells: DEFAULT_CELLS,
            hide_portrait: false,
            hide_border: false,
        }
    }
}

impl HeroOptions {
    /// The theme with the `accent` put on top.
    pub fn resolved_theme(&self) -> HeroTheme {
        match self.accent {
            Some(accent) => self.theme.with_accent(accent),
            None => *self.theme,
        }
    }

    /// Reads a URL query such as `theme=ice&portrait_color=original`.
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
            match name.to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = find_theme(value)
                        .ok_or_else(|| invalid("theme", value, &format!("use {}", theme_ids())))?;
                }
                "accent" => {
                    options.accent = Some(Rgb::parse(value).ok_or_else(|| {
                        invalid("accent", value, "use a hex color such as e5242b or #e5242b")
                    })?);
                }
                "name" => options.name = Some(value.to_owned()),
                "description" => options.description = Some(value.to_owned()),
                "location" => options.location = Some(value.to_owned()),
                "portrait_color" => {
                    options.portrait_color = match value.to_ascii_lowercase().as_str() {
                        "theme" => PortraitColor::Theme,
                        "original" => PortraitColor::Original,
                        _ => return Err(invalid("portrait_color", value, "use theme or original")),
                    };
                }
                "cells" => {
                    options.cells = value
                        .parse::<usize>()
                        .ok()
                        .filter(|cells| (MIN_CELLS..=MAX_CELLS).contains(cells))
                        .ok_or_else(|| {
                            invalid(
                                "cells",
                                value,
                                &format!("use a number from {MIN_CELLS} to {MAX_CELLS}"),
                            )
                        })?;
                }
                "hide_portrait" => options.hide_portrait = parse_bool("hide_portrait", value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_need_no_query() {
        assert_eq!(HeroOptions::from_query("").unwrap(), HeroOptions::default());
    }

    #[test]
    fn every_name_is_read() {
        let options = HeroOptions::from_query(
            "THEME=ice&accent=%23ff8800&name=Neev&description=Hi&location=Bengaluru\
             &portrait_color=original&cells=40&hide_portrait=true&hide_border=1&other=x",
        )
        .unwrap();
        assert_eq!(options.theme.id, "ice");
        assert_eq!(options.accent, Some(Rgb(255, 136, 0)));
        assert_eq!(options.name.as_deref(), Some("Neev"));
        assert_eq!(options.description.as_deref(), Some("Hi"));
        assert_eq!(options.location.as_deref(), Some("Bengaluru"));
        assert_eq!(options.portrait_color, PortraitColor::Original);
        assert_eq!(options.cells, 40);
        assert!(options.hide_portrait && options.hide_border);
        assert_eq!(options.resolved_theme().accent, Rgb(255, 136, 0));
    }

    #[test]
    fn a_wrong_value_says_what_to_use() {
        for (query, word) in [
            ("theme=nope", "ember"),
            ("accent=red", "hex"),
            ("portrait_color=sepia", "original"),
            ("cells=2", "12"),
            ("cells=999", "64"),
            ("hide_border=maybe", "true or false"),
        ] {
            let error = HeroOptions::from_query(query).unwrap_err().to_string();
            assert!(error.contains(word), "{query}: {error}");
        }
    }
}
