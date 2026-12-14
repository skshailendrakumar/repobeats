//! `locale=` on the graph and languages cards.

use chrono::{Duration, NaiveDate};
use repobeats::{
    card::{
        CardOptions, GraphOptions, LanguagesOptions, LanguagesSubject, render_graph,
        render_languages,
    },
    domain::RepositoryName,
    model::ContributionCalendar,
};

const IDS: [&str; 13] = [
    "en", "hi", "es", "fr", "de", "pt-br", "it", "ru", "ja", "kr", "cn", "zh-tw", "ar",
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
