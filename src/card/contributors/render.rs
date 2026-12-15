//! The contributors card: ranked contributors with a bar per person.

use std::fmt::Write as _;

use super::{locale::ContributorsLocale, theme::ContributorsTheme};
use crate::{
    card::{
        CardOptions, CardRenderError,
        locale_code::fit,
        render::{
            INNER, Label, Palette, begin_section, end_section, finish, label, opacity, panel,
            plain, truncate_name,
        },
    },
    model::ActivitySnapshot,
};

/// Ranked contributors for the selected period, one bar per person (top 10).
pub fn render_contributors(
    snapshot: &ActivitySnapshot,
    options: CardOptions,
    theme: &ContributorsTheme,
) -> Result<String, CardRenderError> {
    const MAX_ROWS: usize = 10;
    let days = options.period.get();
    if snapshot.current.len() < days {
        return Err(CardRenderError(days));
    }
    let palette = &match &options.colors {
        Some(colors) => Palette::custom(colors),
        None => theme.palette(),
    }
    .styled(&options.style);
    let mut ranked = snapshot
        .contributors
        .iter()
        .filter_map(|contributor| {
            let start = contributor.days.len().checked_sub(days)?;
            let total: u32 = contributor.days[start..].iter().sum();
            (total > 0).then_some((contributor.name.as_str(), total))
        })
        .collect::<Vec<_>>();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
    let people = ranked.len();
    let all: u32 = ranked.iter().map(|(_, total)| total).sum();
    ranked.truncate(MAX_ROWS);

    let locale = ContributorsLocale::of(options.locale);
    let mut body = String::new();
    begin_section(&mut body, 0);
    panel(&mut body, 0, 0, INNER, 47, palette);
    if locale.is_english() {
        label(
            &mut body,
            plain(12, 29, "sans small bold", &palette.accent),
            "Top Contributors",
        );
        label(
            &mut body,
            Label {
                end: true,
                ..plain(801, 29, "mono smaller", &palette.secondary_text)
            },
            format!(
                "{people} {} · {all} contributions · last {days} days",
                if people == 1 {
                    "contributor"
                } else {
                    "contributors"
                }
            ),
        );
    } else {
        label(
            &mut body,
            plain(12, 29, "sans small bold", &palette.accent),
            locale.text(locale.title),
        );
        // Without plurals: "Contributors: 3 · Contributions: 40 · last 30 days".
        let summary = locale.text(&format!(
            "{}: {people} · {}: {all} · {}",
            locale.contributors,
            locale.contributions,
            locale.last_days.replace("{p}", &days.to_string()),
        ));
        write!(
            body,
            r#"<text x="801" y="29" text-anchor="end" class="mono smaller" fill="{}"{}>{summary}</text>"#,
            palette.secondary_text,
            fit(&summary, 560.0, 12.0),
        )
        .unwrap();
    }
    end_section(&mut body);

    if ranked.is_empty() {
        begin_section(&mut body, 1);
        panel(&mut body, 0, 58, INNER, 40, palette);
        label(
            &mut body,
            plain(12, 83, "sans smaller", &palette.secondary_text),
            locale.text(locale.no_activity),
        );
        end_section(&mut body);
        return Ok(tagged(finish(body, 99, options, theme.id, palette), locale));
    }

    let rows = ranked.len() as u32;
    let panel_height = rows * 24 + 12;
    begin_section(&mut body, 1);
    panel(&mut body, 0, 58, INNER, panel_height, palette);
    end_section(&mut body);
    let max = ranked[0].1;
    for (index, (name, total)) in ranked.iter().enumerate() {
        let y = 58 + 6 + index as u32 * 24;
        begin_section(&mut body, index + 2);
        label(
            &mut body,
            plain(12, y + 15, "mono bold smaller", &palette.contributor),
            truncate_name(name),
        );
        let width = (f64::from(*total) / f64::from(max) * 500.0).max(3.0);
        write!(
            body,
            r#"<rect class="hbar w{}" x="200" y="{}" width="{width:.1}" height="10" rx="2" fill="{}" opacity="{:.2}"/>"#,
            index.min(15),
            y + 5,
            palette.contributor,
            opacity(*total, max).max(0.45),
        )
        .unwrap();
        label(
            &mut body,
            Label {
                end: true,
                ..plain(801, y + 15, "mono smaller", &palette.secondary_text)
            },
            format!(
                "{total} ({}%)",
                trim_percent(f64::from(*total) * 100.0 / f64::from(all))
            ),
        );
        end_section(&mut body);
    }
    let svg = finish(body, 58 + panel_height + 1, options, theme.id, palette);
    Ok(tagged(svg, locale))
}

/// Writes the language on translated cards.
fn tagged(svg: String, locale: &ContributorsLocale) -> String {
    if locale.is_english() {
        svg
    } else {
        svg.replacen("<svg ", &format!("<svg xml:lang=\"{}\" ", locale.tag), 1)
    }
}

fn trim_percent(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}
