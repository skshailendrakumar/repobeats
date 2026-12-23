//! The options of every card, for `GET /options?card=`.
//!
//! The parsers do not read this: the tests at the end run every listed value
//! and limit through them, so the two cannot drift apart unnoticed.
//!
//! `invalid` says what a wrong value does (`error`, or `ignored`: the default
//! is used) and `out_of_range` what a number past `min` or `max` does.

use super::*;
use serde_json::{Value, json};

const ERROR: &str = "error";
const IGNORED: &str = "ignored";
const CLAMPED: &str = "clamped";

fn flag(name: &str, default: bool) -> Value {
    json!({ "name": name, "type": "boolean", "default": default })
}

fn text(name: &str) -> Value {
    json!({ "name": name, "type": "string", "default": null })
}

/// What the card is about, such as `username` or `repo`.
fn target(name: &str, required: bool) -> Value {
    json!({ "name": name, "type": "string", "default": null, "required": required })
}

fn number(
    name: &str,
    kind: &str,
    default: Value,
    min: Option<f64>,
    max: Option<f64>,
    out_of_range: &str,
) -> Value {
    let bound = |bound: Option<f64>| match bound {
        Some(value) if kind == "integer" => json!(value as i64),
        other => json!(other),
    };
    json!({
        "name": name,
        "type": kind,
        "default": default,
        "min": bound(min),
        "max": bound(max),
        "out_of_range": out_of_range,
    })
}

fn integer(name: &str, default: impl Into<Value>, min: u32, max: u32, out_of_range: &str) -> Value {
    let (min, max) = (f64::from(min), f64::from(max));
    number(
        name,
        "integer",
        default.into(),
        Some(min),
        Some(max),
        out_of_range,
    )
}

/// `{id, label}` entries from a list of `{id, name}` themes or locales.
fn labelled(list: impl IntoIterator<Item = Value>) -> Vec<Value> {
    list.into_iter()
        .map(|entry| {
            let label = entry.get("name").unwrap_or(&entry["id"]).clone();
            json!({ "id": entry["id"], "label": label })
        })
        .collect()
}

fn ids(ids: &[&str]) -> Vec<Value> {
    ids.iter()
        .map(|id| json!({ "id": id, "label": id }))
        .collect()
}

fn one_of(name: &str, values: Vec<Value>, default: impl Into<Value>) -> Value {
    json!({ "name": name, "type": "enum", "default": default.into(), "values": values })
}

/// A comma separated list.
fn many(name: &str, values: Vec<Value>) -> Value {
    json!({ "name": name, "type": "list", "default": null, "values": values })
}

fn color(name: &str, gradient: bool, invalid: &str) -> Value {
    json!({
        "name": name,
        "type": "color",
        "default": null,
        "gradient": gradient,
        "invalid": invalid,
    })
}

/// The theme and, for a translated card, the language.
fn look(kind: CardKind, theme: &str) -> Vec<Value> {
    let mut options = vec![one_of("theme", labelled(themes_of(kind)), theme)];
    if let Some(Value::Array(locales)) = card_locales(kind) {
        options.push(one_of("locale", labelled(locales), "en"));
    }
    options
}

fn animation() -> [Value; 2] {
    [flag("animate", true), flag("disable_animations", false)]
}

fn size() -> Value {
    one_of("size", ids(&["small", "medium", "large"]), "medium")
}

/// `colors`: 4 or 5 hex codes that replace the theme.
fn color_scheme() -> Value {
    text("colors")
}

fn repo_card(kind: CardKind, theme: &str) -> Vec<Value> {
    let mut options = vec![target("repo", true), target("username", false)];
    options.extend(look(kind, theme));
    if kind != CardKind::Overview {
        let periods = ids(&["7", "14", "30", "90", "180", "365"]);
        options.push(one_of("period", periods, "30"));
    }
    options.push(size());
    options.push(color_scheme());
    for name in ["bg_color", "border_color", "panel_color", "title_color"] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    for name in [
        "text_color",
        "muted_color",
        "primary_color",
        "secondary_color",
        "tertiary_color",
    ] {
        options.push(color(name, false, ERROR));
    }
    options
}

fn graph() -> Vec<Value> {
    let d = GraphOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Graph, d.theme.id));
    options.extend([
        integer("days", 31, 1, 365, ERROR),
        json!({ "name": "from", "type": "date", "default": null, "requires": "to" }),
        json!({ "name": "to", "type": "date", "default": null, "requires": "from" }),
        flag("area", d.area),
        flag("grid", d.grid),
        flag("smooth", d.smooth),
        flag("hide_title", d.hide_title),
        text("custom_title"),
        one_of(
            "labels",
            ids(&["auto", "date", "number", "sideways", "none"]),
            "auto",
        ),
        flag("hide_axis_titles", d.hide_axis_titles),
        flag("hide_summary", d.hide_summary),
        flag("hide_border", d.hide_border),
        integer("radius", d.radius, 0, 16, CLAMPED),
        integer("height", d.height, 200, 600, CLAMPED),
        size(),
    ]);
    for name in [
        "bg_color",
        "border_color",
        "color",
        "title_color",
        "line",
        "point",
        "area_color",
    ] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    options
}

fn languages() -> Vec<Value> {
    let d = LanguagesOptions::default();
    // One of `repo` and `user` has to be given.
    let mut options = vec![target("repo", false), target("user", false)];
    options.extend(look(CardKind::Languages, d.theme.id));
    options.extend([
        one_of(
            "layout",
            ids(&["normal", "compact", "donut", "donut-vertical", "pie"]),
            d.layout.id(),
        ),
        integer("langs_count", Value::Null, 1, 20, ERROR),
        text("hide"),
        flag("hide_progress", d.hide_progress),
        one_of(
            "stats_format",
            ids(&["percentages", "bytes"]),
            "percentages",
        ),
        integer("card_width", d.width, 280, 1_000, ERROR),
        flag("hide_title", d.hide_title),
        flag("hide_border", d.hide_border),
        number(
            "border_radius",
            "number",
            json!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        color("title_color", false, ERROR),
        color("text_color", false, ERROR),
        color("bg_color", true, ERROR),
        color("border_color", false, ERROR),
        color_scheme(),
        text("exclude_repo"),
        number(
            "size_weight",
            "number",
            json!(d.size_weight),
            Some(0.0),
            Some(10.0),
            ERROR,
        ),
        number(
            "count_weight",
            "number",
            json!(d.count_weight),
            Some(0.0),
            Some(10.0),
            ERROR,
        ),
        text("custom_title"),
    ]);
    // one of the two weights has to stay above 0
    for option in &mut options {
        if option["name"] == "size_weight" {
            option["not_both_zero"] = json!("count_weight");
        } else if option["name"] == "count_weight" {
            option["not_both_zero"] = json!("size_weight");
        }
    }
    options
}

fn streak() -> Vec<Value> {
    let d = StreakOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Streak, d.theme.id));
    options.extend([
        one_of("mode", ids(&["daily", "weekly"]), "daily"),
        integer("starting_year", Value::Null, 1970, 2100, ERROR),
        many(
            "exclude_days",
            ids(&["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]),
        ),
        flag("hide_total_contributions", false),
        flag("hide_current_streak", false),
        flag("hide_longest_streak", false),
        flag("short_numbers", false),
        // never narrower than 100 for each column shown
        integer("card_width", 495, 100, 2_000, CLAMPED),
        integer("card_height", 195, 170, 1_000, CLAMPED),
        number(
            "border_radius",
            "number",
            json!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        flag("hide_border", false),
        text("date_format"),
        color("background", true, ERROR),
    ]);
    for name in [
        "border",
        "stroke",
        "ring",
        "fire",
        "currStreakNum",
        "sideNums",
        "currStreakLabel",
        "sideLabels",
        "dates",
        "excludeDaysLabel",
    ] {
        options.push(color(name, false, ERROR));
    }
    options
}

fn stats() -> Vec<Value> {
    let d = StatsOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Stats, d.theme.id));
    let all = [
        "stars",
        "commits",
        "prs",
        "prs_merged",
        "prs_merged_percentage",
        "reviews",
        "issues",
        "discussions_started",
        "discussions_answered",
        "contribs",
    ];
    let optional = [
        "prs_merged",
        "prs_merged_percentage",
        "reviews",
        "discussions_started",
        "discussions_answered",
    ];
    options.extend([
        many("hide", ids(&all)),
        many("show", ids(&optional)),
        flag("show_icons", d.show_icons),
        flag("hide_title", d.hide_title),
        flag("hide_border", d.hide_border),
        flag("hide_rank", d.hide_rank),
        flag("include_all_commits", d.include_all_commits),
        integer("commits_year", Value::Null, 2005, 2100, ERROR),
        text("exclude_repo"),
        integer("line_height", d.line_height, 1, 200, ERROR),
        // also never narrower than what the card holds
        number(
            "card_width",
            "integer",
            Value::Null,
            None,
            Some(2_000.0),
            CLAMPED,
        ),
        flag("text_bold", d.text_bold),
        number(
            "border_radius",
            "number",
            json!(d.border_radius),
            Some(0.0),
            Some(50.0),
            ERROR,
        ),
        text("custom_title"),
        one_of("number_format", ids(&["short", "long"]), "short"),
        integer("number_precision", Value::Null, 0, 2, CLAMPED),
        one_of(
            "rank_icon",
            ids(&["default", "github", "percentile"]),
            "default",
        ),
    ]);
    for name in [
        "title_color",
        "ring_color",
        "icon_color",
        "text_color",
        "bg_color",
        "border_color",
    ] {
        options.push(color(name, name == "bg_color", ERROR));
    }
    options
}

/// What the pin and gist cards share.
fn repocard(kind: CardKind, theme: &str, radius: f64) -> Vec<Value> {
    let mut options = look(kind, theme);
    options.extend([
        flag("show_owner", false),
        flag("hide_border", false),
        integer("card_height", Value::Null, 100, 1_000, CLAMPED),
        number(
            "border_radius",
            "number",
            json!(radius),
            Some(0.0),
            None,
            IGNORED,
        ),
    ]);
    for name in [
        "title_color",
        "icon_color",
        "text_color",
        "bg_color",
        "border_color",
    ] {
        options.push(color(name, name == "bg_color", IGNORED));
    }
    options
}

fn pin() -> Vec<Value> {
    let d = PinOptions::default();
    let mut options = vec![target("repo", true), target("username", false)];
    options.extend(repocard(CardKind::Pin, d.theme.id, d.border_radius));
    options.push(integer(
        "description_lines_count",
        Value::Null,
        1,
        3,
        CLAMPED,
    ));
    options
}

fn gist() -> Vec<Value> {
    let d = GistOptions::default();
    let mut options = vec![target("id", true)];
    options.extend(repocard(CardKind::Gist, d.theme.id, d.border_radius));
    options
}

fn trophy() -> Vec<Value> {
    let d = TrophyOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Trophy, d.theme.id));
    let mut column = integer("column", 8, 1, 100, ERROR);
    column["also"] = json!([-1]);
    options.extend([
        column,
        integer("row", d.rows, 1, 100, ERROR),
        integer("margin-w", d.margin_width, 0, 500, ERROR),
        integer("margin-h", d.margin_height, 0, 500, ERROR),
        flag("no-bg", d.no_background),
        flag("no-frame", d.no_frame),
        text("title"),
        text("rank"),
    ]);
    options
}

fn hero() -> Vec<Value> {
    let d = HeroOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Hero, d.theme.id));
    options.extend([
        color("accent", false, ERROR),
        text("name"),
        text("description"),
        text("location"),
        one_of("portrait_color", ids(&["theme", "original"]), "theme"),
        integer("cells", 36, 12, 64, ERROR),
        flag("hide_portrait", d.hide_portrait),
        flag("hide_border", d.hide_border),
        size(),
    ]);
    options
}

fn chat() -> Vec<Value> {
    let d = ChatOptions::default();
    let mut options = vec![target("username", true)];
    options.extend(look(CardKind::Chat, d.theme.id));
    options.extend([
        one_of(
            "layout",
            ids(&[
                "default",
                "whatsapp",
                "imessage",
                "instagram",
                "telegram",
                "messenger",
            ]),
            "default",
        ),
        text("name"),
        text("status"),
        text("label"),
        // an https address works in the GitHub Action only
        one_of("avatar", ids(&["github", "none"]), "github"),
        text("messages"),
        json!({ "name": "show_time", "type": "boolean", "default": null }),
        json!({ "name": "show_input", "type": "boolean", "default": null }),
        json!({ "name": "time", "type": "time", "default": "09:41", "invalid": IGNORED }),
        integer("width", Value::Null, 320, 1_400, CLAMPED),
        flag("hide_border", d.hide_border),
        number(
            "border_radius",
            "number",
            json!(d.border_radius),
            Some(0.0),
            Some(60.0),
            IGNORED,
        ),
        size(),
    ]);
    for name in [
        "bg_color",
        "header_color",
        "text_color",
        "sent_color",
        "sent_text_color",
        "recv_color",
        "accent_color",
    ] {
        options.push(color(name, false, IGNORED));
    }
    options
}

fn arcade() -> Vec<Value> {
    let d = ArcadeOptions::default();
    let games = ARCADE_GAMES
        .iter()
        .map(|g| json!({ "id": g.id, "label": g.name }))
        .collect();
    let mut options = vec![
        target("username", true),
        one_of("game", games, d.game.info().id),
    ];
    options.extend(look(CardKind::Arcade, d.theme.id));
    options.extend([
        choices("view", &ARCADE_VIEWS, d.view),
        number(
            "speed",
            "number",
            json!(d.speed),
            Some(ARCADE_SPEED_MIN),
            Some(ARCADE_SPEED_MAX),
            ERROR,
        ),
        choices("fill", &ARCADE_FILLS, d.fill),
        choices("pick", &ARCADE_PICKS, d.pick),
        number("seed", "integer", json!(d.seed), Some(0.0), None, ERROR),
        flag("hide_border", d.hide_border),
        size(),
    ]);
    options
}

fn choices<T: Copy + PartialEq>(name: &str, all: &[Choice<T>], default: T) -> Value {
    let values = all
        .iter()
        .map(|c| json!({ "id": c.id, "label": c.label }))
        .collect();
    let default = all.iter().find(|c| c.value == default).map(|c| c.id);
    one_of(name, values, default)
}

/// The options of `kind`, in the order its page would list them.
pub fn options_of(kind: CardKind) -> Vec<Value> {
    let mut options = match kind {
        CardKind::Graph => graph(),
        CardKind::Languages => languages(),
        CardKind::Overview => repo_card(kind, RepoThemes::default().overview.id),
        CardKind::Activity => repo_card(kind, RepoThemes::default().activity.id),
        CardKind::Contributors => repo_card(kind, RepoThemes::default().contributors.id),
        CardKind::Streak => streak(),
        CardKind::Stats => stats(),
        CardKind::Pin => pin(),
        CardKind::Gist => gist(),
        CardKind::Trophy => trophy(),
        CardKind::Hero => hero(),
        CardKind::Arcade => arcade(),
        CardKind::Chat => chat(),
    };
    options.extend(animation());
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs `query` through the parsers the route of `kind` uses.
    fn parse(kind: CardKind, query: &str) -> Result<(), ParamError> {
        let pairs: Vec<_> = form_urlencoded::parse(query.as_bytes())
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        let get = |name: &str| {
            pairs
                .iter()
                .rev()
                .find(|(key, value)| key == name && !value.is_empty())
                .map(|(_, value)| value.as_str())
        };
        card_options(&get)?;
        let repo = format!("repo=octocat/hello&{query}");
        match kind {
            CardKind::Graph => parse_request(&format!("username=octocat&{query}")).map(drop),
            CardKind::Languages => parse_languages_request(&repo).map(drop),
            CardKind::Overview | CardKind::Activity | CardKind::Contributors => {
                parse_repo_request(&repo, kind).map(drop)
            }
            CardKind::Pin => {
                parse_repo_request(&repo, kind)?;
                PinOptions::from_query(query).map(drop)
            }
            CardKind::Gist => GistOptions::from_query(query).map(drop),
            CardKind::Streak => StreakOptions::from_query(query).map(drop),
            CardKind::Stats => StatsOptions::from_query(query).map(drop),
            CardKind::Trophy => TrophyOptions::from_query(query).map(drop),
            CardKind::Hero => HeroOptions::from_query(query).map(drop),
            CardKind::Arcade => ArcadeOptions::from_query(query).map(drop),
            CardKind::Chat => ChatOptions::from_query(query).map(drop),
        }
    }

    fn check(kind: CardKind, name: &str, value: &str, accepted: bool) {
        let query = format!("{name}={value}");
        assert_eq!(
            parse(kind, &query).is_ok(),
            accepted,
            "{kind:?}: {query} should {}be accepted",
            if accepted { "" } else { "not " }
        );
    }

    fn plain(value: &Value) -> String {
        value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned)
    }

    #[test]
    fn the_parsers_accept_what_the_schema_lists() {
        for card in &CARDS {
            for option in options_of(card.kind) {
                let name = option["name"].as_str().unwrap();
                // targets and `from`/`to` are only valid together
                if option.get("required").is_some() || option["type"] == "date" {
                    continue;
                }
                for value in option["values"].as_array().into_iter().flatten() {
                    check(card.kind, name, &plain(&value["id"]), true);
                }
                if !option["default"].is_null() {
                    check(card.kind, name, &plain(&option["default"]), true);
                }
            }
        }
    }

    #[test]
    fn the_parsers_treat_wrong_values_as_the_schema_says() {
        for card in &CARDS {
            for option in options_of(card.kind) {
                let name = option["name"].as_str().unwrap();
                if option.get("required").is_some() {
                    continue;
                }
                match option["type"].as_str().unwrap() {
                    "enum" | "list" => check(card.kind, name, "nope", false),
                    "boolean" => check(card.kind, name, "nope", false),
                    "color" => check(card.kind, name, "nope", option["invalid"] == IGNORED),
                    "integer" | "number" => {
                        let strict = option["out_of_range"] == ERROR;
                        if let Some(min) = option["min"].as_f64() {
                            match option["not_both_zero"].as_str() {
                                Some(other) => {
                                    let alone = min.to_string();
                                    check(card.kind, name, &alone, other == "size_weight");
                                    let query = format!("{alone}&{other}=1");
                                    check(card.kind, name, &query, true);
                                }
                                None => check(card.kind, name, &min.to_string(), true),
                            }
                            // below zero the unsigned options do not parse at all
                            if min > 0.0 {
                                check(card.kind, name, &(min / 2.0).floor().to_string(), !strict);
                            }
                        }
                        if let Some(max) = option["max"].as_f64() {
                            check(card.kind, name, &max.to_string(), true);
                            check(card.kind, name, &(max + 1.0).to_string(), !strict);
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn the_schema_has_every_option_the_parsers_document() {
        let sources = [
            (CardKind::Graph, include_str!("card/graph/options.rs")),
            (
                CardKind::Languages,
                include_str!("card/languages/options.rs"),
            ),
            (CardKind::Overview, include_str!("card/overview/options.rs")),
            (CardKind::Activity, include_str!("card/activity/options.rs")),
            (
                CardKind::Contributors,
                include_str!("card/contributors/options.rs"),
            ),
            (CardKind::Streak, include_str!("card/streak/options.rs")),
            (CardKind::Stats, include_str!("card/stats/options.rs")),
            (CardKind::Pin, include_str!("card/pin/options.rs")),
            (CardKind::Gist, include_str!("card/gist/options.rs")),
            (CardKind::Hero, include_str!("card/hero/options.rs")),
            (CardKind::Chat, include_str!("card/chat/options.rs")),
            (CardKind::Arcade, include_str!("card/arcade/options.rs")),
        ];
        for (kind, source) in sources {
            let schema = options_of(kind);
            let mut found = 0;
            // the first column of the table at the top of the file
            for line in source.lines().filter(|line| line.starts_with("//! | `")) {
                let cell = line.split('|').nth(1).unwrap();
                for name in cell.split('`').skip(1).step_by(2) {
                    found += 1;
                    assert!(
                        schema.iter().any(|option| option["name"] == name),
                        "{kind:?}: the schema misses `{name}`"
                    );
                }
            }
            assert!(found > 0, "{kind:?}: no option table found");
        }
    }
}
