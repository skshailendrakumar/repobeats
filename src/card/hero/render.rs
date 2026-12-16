//! The hero card: a portrait made of cells, the name as a dot-matrix banner,
//! a one-line description and the city.
//!
//! ```text
//! +------------------------------------------------------+
//! | portrait   . . . . . . . . . . . . . . . . . . . .   |
//! | of cells   . banner: the name in lit dots . . . . .   |
//! |            . . . . . . . . . . . . . . . . . . . .   |
//! |            description (up to two lines)             |
//! |            ■ city                                     |
//! +------------------------------------------------------+
//! ```
//!
//! The card is 814 units wide and 288 high; `size` scales it like the other
//! cards. Every piece of text goes through [`escape`].

use std::fmt::Write as _;

use super::{
    data::HeroData,
    font::{ROWS, lit_dots, text_columns},
    options::{HeroOptions, MAX_NAME},
    portrait::Portrait,
    theme::HeroTheme,
};
use crate::card::{CardOptions, render::ellipsize};

const WIDTH: f64 = 814.0;
const HEIGHT: f64 = 288.0;
const PAD: f64 = 24.0;
/// The portrait is a square of this side.
const PORTRAIT: f64 = 240.0;
/// The banner is `BANNER_ROWS` dots high: the 7 rows of the font and a margin.
const BANNER_ROWS: usize = ROWS + 2;
const BANNER_HEIGHT: f64 = 165.0;
const MIN_BANNER_COLUMNS: usize = 27;
/// Characters of one line of the description.
const LINE: usize = 60;

const MONO: &str =
    r#"ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace"#;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Splits `text` at spaces into at most two lines of `LINE` characters. What
/// does not fit is cut with an ellipsis.
fn wrap(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut words = text.split_whitespace().peekable();
    while let Some(word) = words.next() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if candidate.chars().count() <= LINE {
            current = candidate;
            continue;
        }
        if current.is_empty() {
            // One word longer than a line.
            lines.push(ellipsize(word, LINE));
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_owned();
        }
        if lines.len() == 2 {
            break;
        }
        if words.peek().is_none() && !current.is_empty() {
            break;
        }
    }
    if !current.is_empty() && lines.len() < 2 {
        lines.push(current);
    }
    lines.truncate(2);
    // Anything left over means the last line is cut.
    let used: usize = lines
        .iter()
        .map(|line| line.split_whitespace().count())
        .sum();
    if used < text.split_whitespace().count()
        && let Some(last) = lines.last_mut()
    {
        let trimmed = last.trim_end_matches('…').to_owned();
        *last = ellipsize(&format!("{trimmed} …"), LINE);
    }
    lines
}

fn banner_text(data: &HeroData, options: &HeroOptions) -> String {
    let name = options
        .name
        .as_deref()
        .or(data.name.as_deref())
        .unwrap_or(&data.login);
    ellipsize(name, MAX_NAME)
}

fn banner(
    svg: &mut String,
    text: &str,
    x: f64,
    y: f64,
    width: f64,
    theme: &HeroTheme,
    animate: bool,
) {
    let columns = (text_columns(text) + 4).max(MIN_BANNER_COLUMNS);
    let pitch = (width / columns as f64).min(BANNER_HEIGHT / BANNER_ROWS as f64);
    let size = pitch * 0.84;
    let radius = size * 0.14;
    let offset = (columns - text_columns(text)) / 2;
    let lit: std::collections::HashSet<(usize, usize)> = lit_dots(text)
        .into_iter()
        .map(|(row, column)| (row + 1, column + offset))
        .collect();
    let left = x + (width - pitch * columns as f64) / 2.0;
    let _ = write!(svg, r#"<g class="banner" fill="{}">"#, theme.dot_off);
    for row in 0..BANNER_ROWS {
        for column in 0..columns {
            if lit.contains(&(row, column)) {
                continue;
            }
            let _ = write!(
                svg,
                r#"<rect x="{:.1}" y="{:.1}" width="{size:.1}" height="{size:.1}" rx="{radius:.1}"/>"#,
                left + pitch * column as f64,
                y + pitch * row as f64
            );
        }
    }
    svg.push_str("</g>");
    let _ = write!(svg, r#"<g fill="{}">"#, theme.accent);
    for row in 0..BANNER_ROWS {
        for column in 0..columns {
            if !lit.contains(&(row, column)) {
                continue;
            }
            let delay = if animate {
                format!(
                    r#" class="dot" style="animation-delay:{}ms""#,
                    150 + column * 22
                )
            } else {
                String::new()
            };
            let _ = write!(
                svg,
                r#"<rect{delay} x="{:.1}" y="{:.1}" width="{size:.1}" height="{size:.1}" rx="{radius:.1}"/>"#,
                left + pitch * column as f64,
                y + pitch * row as f64
            );
        }
    }
    svg.push_str("</g>");
}

fn portrait(svg: &mut String, portrait: &Portrait, x: f64, y: f64, theme: &HeroTheme) {
    let pitch = PORTRAIT / portrait.cells as f64;
    let size = pitch * 0.88;
    let radius = size * 0.12;
    let _ = write!(svg, r#"<g class="portrait" fill="{}">"#, theme.dot_off);
    for (index, color) in portrait.colors.iter().enumerate() {
        // A cell of the group's own color needs no fill of its own.
        let fill = if *color == theme.dot_off {
            String::new()
        } else {
            format!(r#" fill="{color}""#)
        };
        let _ = write!(
            svg,
            r#"<rect{fill} x="{:.2}" y="{:.2}" width="{size:.2}" height="{size:.2}" rx="{radius:.2}"/>"#,
            x + pitch * (index % portrait.cells) as f64,
            y + pitch * (index / portrait.cells) as f64
        );
    }
    svg.push_str("</g>");
}

/// A square of `theme.dot_off` where the portrait would be, when the photo is
/// missing or is not an image.
fn blank(cells: usize, theme: &HeroTheme) -> Portrait {
    Portrait {
        cells,
        colors: vec![theme.dot_off; cells * cells],
    }
}

/// Draws the hero card.
pub fn render_hero(data: &HeroData, card: CardOptions, options: &HeroOptions) -> String {
    let theme = options.resolved_theme();
    let theme = &theme;
    let (width, _) = card.size.dimensions();
    let height = (f64::from(width) * HEIGHT / WIDTH).round();

    let column_x = if options.hide_portrait {
        PAD
    } else {
        PAD + PORTRAIT + 26.0
    };
    let column_width = WIDTH - PAD - column_x;

    let mut svg = String::new();
    let _ = write!(
        svg,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {WIDTH} {HEIGHT}" fill="none" role="img" aria-label="{}">"#,
        escape(&format!("{}'s profile card", data.login))
    );
    let _ = write!(
        svg,
        "<title>{}</title>",
        escape(&banner_text(data, options))
    );
    let _ = write!(svg, "<style>.m{{font-family:{MONO}}}.b{{font-weight:700}}");
    if card.animate {
        svg.push_str(
            ".dot{transform-box:fill-box;transform-origin:center;animation:pop .45s cubic-bezier(.2,.8,.2,1) both}\
             @keyframes pop{from{opacity:0;transform:scale(.4)}}\
             .in{animation:rise .6s ease-out both}\
             @keyframes rise{from{opacity:0;transform:translateY(6px)}}\
             @media (prefers-reduced-motion:reduce){*{animation:none!important}}",
        );
    }
    svg.push_str("</style>");

    let stroke = if options.hide_border {
        "none".to_owned()
    } else {
        theme.border.to_string()
    };
    let _ = write!(
        svg,
        r#"<rect x="0.5" y="0.5" width="{}" height="{}" rx="10" fill="{}" stroke="{stroke}"/>"#,
        WIDTH - 1.0,
        HEIGHT - 1.0,
        theme.panel
    );

    if !options.hide_portrait {
        let cells = match &data.avatar {
            Some(bytes) => {
                Portrait::from_bytes(bytes, options.cells, options.portrait_color, theme)
                    .unwrap_or_else(|_| blank(options.cells, theme))
            }
            None => blank(options.cells, theme),
        };
        portrait(&mut svg, &cells, PAD, PAD, theme);
    }

    banner(
        &mut svg,
        &banner_text(data, options),
        column_x,
        PAD,
        column_width,
        theme,
        card.animate,
    );

    let description = options.description.as_deref().or(data.bio.as_deref());
    let mut y = PAD + BANNER_HEIGHT + 30.0;
    let _ = write!(svg, r#"<g class="in" style="animation-delay:500ms">"#);
    for line in description.map(wrap).unwrap_or_default() {
        let _ = write!(
            svg,
            r#"<text class="m b" x="{column_x}" y="{y}" font-size="13" fill="{}">{}</text>"#,
            theme.text,
            escape(&line)
        );
        y += 20.0;
    }
    if let Some(location) = options.location.as_deref().or(data.location.as_deref()) {
        let _ = write!(
            svg,
            r#"<rect x="{column_x}" y="{:.1}" width="8" height="8" rx="1.5" fill="{}"/><text class="m" x="{:.1}" y="{:.1}" font-size="12" fill="{}">{}</text>"#,
            y + 2.0,
            theme.accent,
            column_x + 14.0,
            y + 10.0,
            theme.muted,
            escape(&ellipsize(location, 48))
        );
    }
    svg.push_str("</g></svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> HeroData {
        HeroData {
            login: "neevbuilds".into(),
            name: Some("Neev".into()),
            bio: Some("Full stack developer who builds cinematic portfolio sites".into()),
            location: Some("Bengaluru, India".into()),
            avatar: None,
        }
    }

    fn draw(data: &HeroData, query: &str) -> String {
        render_hero(
            data,
            CardOptions::default(),
            &HeroOptions::from_query(query).unwrap(),
        )
    }

    #[test]
    fn shows_the_name_the_description_and_the_city() {
        let svg = draw(&data(), "");
        assert!(svg.contains("Full stack developer who builds cinematic portfolio sites"));
        assert!(svg.contains("Bengaluru, India"));
        assert!(svg.contains("<title>Neev</title>"));
        // The banner is 66 lit dots for NEEV, each with a staggered delay.
        assert_eq!(svg.matches(r#"class="dot""#).count(), 66);
    }

    #[test]
    fn the_login_is_the_banner_without_a_name() {
        let mut data = data();
        data.name = None;
        assert!(draw(&data, "").contains("<title>neevbuilds</title>"));
        assert!(draw(&data, "name=Zed").contains("<title>Zed</title>"));
    }

    #[test]
    fn text_is_escaped() {
        let mut data = data();
        data.bio = Some(r#"<script>alert("x")</script> & more"#.into());
        let svg = draw(&data, "");
        assert!(!svg.contains("<script>"));
        assert!(svg.contains("&lt;script&gt;"));
        assert!(svg.contains("&amp; more"));
    }

    #[test]
    fn the_options_replace_the_profile() {
        let svg = draw(&data(), "description=Hello&location=Pune");
        assert!(svg.contains(">Hello<") && svg.contains(">Pune<"));
        assert!(!svg.contains("Bengaluru"));
    }

    #[test]
    fn a_long_description_wraps_to_two_lines_and_is_cut() {
        let long = "word ".repeat(60);
        let lines = wrap(&long);
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('…'));
        assert!(lines.iter().all(|line| line.chars().count() <= LINE));
        assert_eq!(wrap("short"), vec!["short"]);
        assert!(wrap("").is_empty());
    }

    #[test]
    fn a_bad_photo_leaves_an_empty_portrait() {
        let mut data = data();
        data.avatar = Some(b"nope".to_vec());
        let svg = draw(&data, "cells=12");
        assert!(svg.contains(r#"class="portrait""#));
        assert!(svg.matches("<rect").count() > 144);
    }

    #[test]
    fn hide_portrait_and_animation_are_honored() {
        let svg = draw(&data(), "hide_portrait=true");
        assert!(!svg.contains(r#"class="portrait""#));
        let card = CardOptions {
            animate: false,
            ..CardOptions::default()
        };
        let svg = render_hero(&data(), card, &HeroOptions::default());
        assert!(!svg.contains("@keyframes") && !svg.contains(r#"class="dot""#));
    }

    #[test]
    fn size_scales_the_card() {
        let card = CardOptions {
            size: crate::card::CardSize::Small,
            ..CardOptions::default()
        };
        let svg = render_hero(&data(), card, &HeroOptions::default());
        assert!(
            svg.contains(r#"width="610" height="216""#),
            "{}",
            &svg[..200]
        );
    }
}
