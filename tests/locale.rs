//! `locale=` on the graph and languages cards.

use chrono::{Duration, NaiveDate};
use repobeats::{
    card::{
        ACTIVITY_LOCALES, CONTRIBUTORS_LOCALES, CardOptions, GIST_LOCALES, GRAPH_LOCALES,
        GistOptions, GraphOptions, LANGUAGE_LOCALES, LanguagesOptions, LanguagesSubject,
        OVERVIEW_LOCALES, PIN_LOCALES, PinOptions, STATS_LOCALES, STREAK_LOCALES, StatsOptions,
        StreakOptions, TROPHY_LOCALES, TrophyOptions, parse_activity_locale,
        parse_contributors_locale, parse_gist_locale, parse_overview_locale, parse_pin_locale,
        parse_streak_locale, render_graph, render_languages,
    },
    domain::RepositoryName,
    model::ContributionCalendar,
};

const IDS: [&str; 64] = [
    "en", "hi", "es", "fr", "de", "pt-br", "it", "ru", "ja", "kr", "cn", "zh-tw", "ar", "nl", "sv",
    "no", "da", "fi", "pl", "ro", "el", "tr", "uk", "vi", "th", "he", "fa", "hu", "ca", "bg", "et",
    "sw", "sr", "sr-latn", "id", "ms", "fil", "pt", "bn", "gu", "mr", "pa", "ta", "te", "kn", "ml",
    "ne", "ur", "am", "as", "bho", "ceb", "jv", "kk", "mai", "my", "ps", "sd", "su", "yo", "mi",
    "ht", "hy", "rw",
];

fn graph(query: &str) -> String {
    let today = NaiveDate::from_ymd_opt(2026, 11, 13).unwrap();
    let calendar = ContributionCalendar {
        login: "octocat".into(),
        name: Some("A<B".into()),
        days: (0..365)
            .map(|back| (today - Duration::days(back), 4))
            .collect(),
    };
    let options = GraphOptions::from_query(query).unwrap();
    render_graph(&calendar, today, CardOptions::default(), &options)
        .unwrap()
        .replace('\n', "")
}

fn languages(languages: &[(String, u64)], query: &str) -> String {
    let repository: RepositoryName = "acme/widgets".parse().unwrap();
    let options = LanguagesOptions::from_query(query).unwrap();
    render_languages(&repository, languages, CardOptions::default(), &options)
}

#[test]
fn english_is_the_default() {
    assert_eq!(graph(""), graph("locale=en"));
    assert_eq!(languages(&[], ""), languages(&[], "locale=EN"));
}

#[test]
fn every_locale_draws_both_cards() {
    let langs = [("Rust".to_owned(), 10)];
    for id in IDS {
        let query = format!("locale={id}&days=365");
        let svg = graph(&query);

        for placeholder in ["{name}", "{n}", "{d}", "{m}", "{mon}", "{y}", "{yy}"] {
            assert!(!svg.contains(placeholder), "{id}: {placeholder}");
        }
        assert!(svg.contains("A&lt;B") && !svg.contains("A<B"), "{id}");
        assert!(languages(&langs, &format!("locale={id}")).contains(">Rust<"));
    }
}

#[test]
fn the_graph_is_translated() {
    let svg = graph("locale=de&days=31");
    for text in ["Beitragsdiagramm von", "Tage", "124 Beiträge", "14. Okt."] {
        assert!(svg.contains(text), "missing {text}");
    }
    assert!(graph("locale=es&days=365").contains("1.460 contribuciones"));
    assert!(graph("locale=ja&days=1").contains("4件のコントリビューション · 11月13日"));
    assert!(graph("locale=de&custom_title=Hi").contains("Hi"));
    assert!(!graph("locale=de&custom_title=Hi").contains("Beitragsdiagramm"));
}

#[test]
fn the_languages_card_is_translated() {
    let svg = languages(&[], "locale=PT-BR");
    assert!(svg.contains(">Linguagens mais usadas<"));
    assert!(svg.contains(">Sem dados de linguagens.<"));
    assert!(svg.contains("Linguagens usadas em acme/widgets"));
    assert!(svg.contains("xml:lang=\"pt-BR\""));
    let user = render_languages(
        LanguagesSubject::User {
            login: "octocat",
            repositories: 3,
        },
        &[],
        CardOptions::default(),
        &LanguagesOptions::from_query("locale=fr").unwrap(),
    );
    assert!(user.contains("Langages utilisés par octocat dans 3 dépôts"));
}

#[test]
fn a_long_title_is_narrowed_only_when_translated() {
    assert!(languages(&[], "locale=ru").contains("textLength=\"250\""));
    assert!(!languages(&[], "locale=ru&card_width=500").contains("textLength"));
    assert!(!languages(&[], "").contains("textLength"));
}

#[test]
fn an_unknown_locale_is_an_error() {
    assert!(GraphOptions::from_query("locale=xx").is_err());
    assert!(LanguagesOptions::from_query("locale=xx").is_err());
}

#[test]
fn codes_with_underscores_aliases_and_regions_work() {
    for (given, same_as) in [
        ("pt_BR", "pt-br"),
        ("zh_Hans", "cn"),
        ("zh_Hant", "zh-tw"),
        ("ko", "kr"),
        ("ms_ID", "ms"),
        ("ur_PK", "ur"),
        ("fil_PH", "fil"),
        ("sr_Cyrl", "sr"),
        ("sr_Latn", "sr-latn"),
        ("mal", "ml"),
        ("de-AT", "de"),
    ] {
        assert_eq!(
            graph(&format!("locale={given}")),
            graph(&format!("locale={same_as}"))
        );
    }
}

#[test]
fn a_language_without_a_translation_is_drawn_in_english() {
    for id in ["tcy", "sa", "af"] {
        assert_eq!(graph(&format!("locale={id}")), graph(""), "{id}");
        assert_eq!(languages(&[], &format!("locale={id}")), languages(&[], ""));
    }
}

#[test]
fn the_listed_locales_are_the_ones_that_can_be_asked_for() {
    let graph: Vec<_> = GRAPH_LOCALES.iter().map(|l| (l.id, l.name)).collect();
    let languages: Vec<_> = LANGUAGE_LOCALES.iter().map(|l| (l.id, l.name)).collect();
    // Both pages offer the same languages.
    assert_eq!(graph, languages);
    assert_eq!(graph.iter().map(|(id, _)| *id).collect::<Vec<_>>(), IDS);
    assert!(graph.iter().all(|(_, name)| !name.is_empty()));
}

#[test]
fn activity_and_overview_list_every_language() {
    let activity: Vec<_> = ACTIVITY_LOCALES.iter().map(|l| (l.id, l.name)).collect();
    let overview: Vec<_> = OVERVIEW_LOCALES.iter().map(|l| (l.id, l.name)).collect();
    assert_eq!(activity, overview);
    assert_eq!(activity.iter().map(|(id, _)| *id).collect::<Vec<_>>(), IDS);
    assert_eq!(parse_activity_locale("pt_BR"), Some("pt-br"));
    assert_eq!(parse_overview_locale("de-AT"), Some("de"));
    assert_eq!(parse_overview_locale("xx"), None);
}

#[test]
fn contributors_and_streak_list_every_language() {
    let contributors: Vec<_> = CONTRIBUTORS_LOCALES.iter().map(|l| l.id).collect();
    let streak: Vec<_> = STREAK_LOCALES.iter().map(|l| l.id).collect();
    assert_eq!(contributors, IDS);
    assert_eq!(streak, IDS);
    assert_eq!(parse_contributors_locale("pt_BR"), Some("pt-br"));
    assert_eq!(parse_streak_locale("af"), Some("en"));
    assert_eq!(
        StreakOptions::from_query("locale=de-AT").unwrap().locale,
        "de"
    );
    assert!(StreakOptions::from_query("locale=xx").is_err());
}

#[test]
fn stats_and_trophy_list_every_language() {
    let stats: Vec<_> = STATS_LOCALES.iter().map(|l| l.id).collect();
    let trophy: Vec<_> = TROPHY_LOCALES.iter().map(|l| l.id).collect();
    assert_eq!(stats, IDS);
    assert_eq!(trophy, IDS);
    assert_eq!(
        StatsOptions::from_query("locale=pt_BR").unwrap().locale,
        "pt-br"
    );
    assert_eq!(TrophyOptions::from_query("locale=af").unwrap().locale, "en");
    assert!(StatsOptions::from_query("locale=xx").is_err());
    assert!(TrophyOptions::from_query("locale=xx").is_err());
}

#[test]
fn pin_and_gist_list_every_language() {
    let pin: Vec<_> = PIN_LOCALES.iter().map(|l| l.id).collect();
    let gist: Vec<_> = GIST_LOCALES.iter().map(|l| l.id).collect();
    assert_eq!(pin, IDS);
    assert_eq!(gist, IDS);
    // The codes of github-readme-stats still work.
    for (old, new) in [("np", "ne"), ("se", "sv"), ("uk-ua", "uk"), ("pt-pt", "pt")] {
        assert_eq!(parse_pin_locale(old), Some(new), "{old}");
        assert_eq!(parse_gist_locale(old), Some(new), "{old}");
    }
    assert_eq!(parse_pin_locale("cs"), Some("cs"));
    assert_eq!(parse_gist_locale("cs"), Some("en"));
    assert_eq!(parse_pin_locale("xx"), None);
    assert_eq!(
        PinOptions::from_query("locale=PT-BR").unwrap().locale,
        "pt-br"
    );
    assert!(GistOptions::from_query("locale=xx").is_err());
}
