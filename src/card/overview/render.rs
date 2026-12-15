//! The overview card: stars, forks, open issues, watchers, license, language,
//! last push and latest release of a repository.

use std::fmt::Write as _;

use super::{locale::OverviewLocale, theme::OverviewTheme};
use crate::{
    card::{
        CardOptions,
        render::{
            INNER, Label, Palette, begin_section, compact, ellipsize, end_section, finish, label,
            panel, plain, relative,
        },
    },
    model::RepoOverview,
};

// ----------------------------------------------------------------- overview

struct Tile<'a> {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    stripe: &'a str,
    name: String,
    value: String,
    value_size: u32,
    step: usize,
}

fn tile(svg: &mut String, tile: Tile<'_>, palette: &Palette) {
    begin_section(svg, tile.step);
    panel(svg, tile.x, tile.y, tile.width, tile.height, palette);
    write!(
        svg,
        r#"<rect x="{}" y="{}" width="3" height="{}" rx="1.5" fill="{}"/>"#,
        tile.x + 8,
        tile.y + 10,
        tile.height - 20,
        tile.stripe
    )
    .unwrap();
    label(
        svg,
        plain(
            tile.x + 20,
            tile.y + 24,
            "sans smaller",
            &palette.secondary_text,
        ),
        tile.name,
    );
    label(
        svg,
        Label {
            size: Some(tile.value_size),
            ..plain(
                tile.x + 20,
                tile.y + tile.height - 13,
                "sans bold",
                &palette.text,
            )
        },
        tile.value,
    );
    end_section(svg);
}

/// Stars, forks, open issues, watchers, license, language, last push and latest release.
pub fn render_overview(
    overview: &RepoOverview,
    options: CardOptions,
    theme: &OverviewTheme,
) -> String {
    let palette = &match &options.colors {
        Some(colors) => Palette::custom(colors),
        None => theme.palette(),
    }
    .styled(&options.style);
    let mut body = String::new();
    let locale = OverviewLocale::of(options.locale);

    let header = if overview.description.is_some() {
        66
    } else {
        47
    };
    begin_section(&mut body, 0);
    panel(&mut body, 0, 0, INNER, header, palette);
    label(
        &mut body,
        plain(12, 29, "sans small bold", &palette.accent),
        overview.repository.to_string(),
    );
    if let Some(description) = &overview.description {
        label(
            &mut body,
            plain(12, 52, "sans smaller", &palette.secondary_text),
            ellipsize(description, 110),
        );
    }
    end_section(&mut body);

    let top = header + 10;
    let stripes = &palette.stripes;
    let first = [
        (
            &stripes[0],
            locale.text(locale.stars),
            compact(overview.stars),
        ),
        (
            &stripes[1],
            locale.text(locale.forks),
            compact(overview.forks),
        ),
        (
            &stripes[2],
            locale.text(locale.open_issues),
            compact(overview.open_issues),
        ),
        (
            &stripes[3],
            locale.text(locale.watchers),
            compact(overview.watchers),
        ),
    ];
    for (index, (stripe, name, value)) in first.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top,
                width: 195,
                height: 70,
                stripe,
                name,
                value,
                value_size: 26,
                step: index + 1,
            },
            palette,
        );
    }

    let second = [
        (
            &stripes[4],
            locale.text(locale.license),
            overview
                .license
                .clone()
                .unwrap_or_else(|| locale.text(locale.none)),
        ),
        (
            &stripes[5],
            locale.text(locale.language),
            overview
                .language
                .clone()
                .unwrap_or_else(|| "n/a".to_owned()),
        ),
        (
            &stripes[6],
            locale.text(locale.last_push),
            overview.pushed_at.map_or_else(
                || "n/a".to_owned(),
                // "3 days ago" needs plural rules, so translated cards show
                // the date instead.
                |at| {
                    if locale.is_english() {
                        relative(at, overview.generated_at)
                    } else {
                        at.format("%Y-%m-%d").to_string()
                    }
                },
            ),
        ),
        (
            &stripes[7],
            locale.text(locale.release),
            overview.latest_release.clone().unwrap_or_else(|| {
                if locale.is_english() {
                    "none".to_owned()
                } else {
                    locale.text(locale.none)
                }
            }),
        ),
    ];
    for (index, (stripe, name, value)) in second.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top + 80,
                width: 195,
                height: 60,
                stripe,
                name,
                value: ellipsize(&value, 14),
                value_size: 16,
                step: index + 5,
            },
            palette,
        );
    }
    let svg = finish(body, top + 80 + 60 + 2, options, theme.id, palette);
    if locale.is_english() {
        svg
    } else {
        svg.replacen("<svg ", &format!("<svg xml:lang=\"{}\" ", locale.tag), 1)
    }
}
