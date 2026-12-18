use repobeats::card::{
    CHAT_LOCALES, CHAT_THEMES, CardOptions, CardSize, ChatAvatar, ChatData, ChatLayout,
    ChatOptions, render_chat,
};
use serde_json::json;

fn avatar() -> ChatAvatar {
    ChatAvatar::from_bytes(include_bytes!("fixtures/chat-avatar.png")).unwrap()
}

fn profile() -> ChatData {
    let user = json!({
        "login": "monalisa", "name": "Mona Octocat",
        "bio": "full-stack & backend engineer", "location": "Hyderabad",
        "public_repos": 40, "followers": 120, "blog": "https://mona.dev/"
    });
    let repos = json!([
        {"name": "api-gateway", "language": "Java", "stargazers_count": 12, "description": "Edge routing"},
        {"name": "events", "language": "Java", "stargazers_count": 3},
        {"name": "etl", "language": "Python", "stargazers_count": 1}
    ]);
    ChatData::from_json(&user).unwrap().with_repos(&repos)
}

fn card(query: &str) -> String {
    let mut data = profile();
    data.avatar = Some(avatar());
    render_chat(
        &data,
        CardOptions::default(),
        &ChatOptions::from_query(query).unwrap(),
    )
}

const CONVERSATION: &str = "\
< Hey! Quick intro?
> Hi, I'm Mona — a full-stack & backend engineer.
< What do you build?
> Scalable APIs, distributed systems and AI-powered products.
< Tech you reach for?
> Java · Spring Boot · Node.js · Python · PostgreSQL · Kafka · Docker
< And right now?
> Learning system design, AWS, Kubernetes & LLM engineering. 40+ projects shipped this year.";

#[test]
fn the_card_shows_the_profile_the_avatar_and_the_messages() {
    let svg = card("");
    assert!(svg.starts_with("<svg") && svg.ends_with("</svg>"));
    assert!(svg.contains(">Mona Octocat<"));
    assert!(svg.contains("data:image/png;base64,"));
    assert!(svg.contains(">online<"));
    assert!(svg.contains("ABOUT ME"));
    // The default conversation is built from the profile.
    assert!(svg.contains("Hi, I&#39;m Mona Octocat — full-stack &amp; backend engineer"));
    assert!(svg.contains("Java · Python"));
    assert!(svg.contains("Based in Hyderabad."));
    assert!(svg.contains("Working on api-gateway."));
    // Five questions are the most there are: the sixth (the blog) is left out.
    assert_eq!(svg.matches("class=\"m\"").count(), 10);
    assert!(!svg.contains("mona.dev"));
    assert!(svg.contains("layout: default · theme: dark · locale: en"));
}

#[test]
fn every_layout_and_theme_draws_a_card_in_both_directions() {
    for layout in ChatLayout::ALL {
        for theme in CHAT_THEMES {
            for locale in ["en", "ar"] {
                let svg = card(&format!(
                    "layout={}&theme={}&locale={locale}&show_time=true&show_input=true",
                    layout.id(),
                    theme.id
                ));
                assert!(svg.starts_with("<svg"), "{} {}", layout.id(), theme.id);
                assert!(svg.ends_with("</svg>"));
                assert!(svg.contains(&format!("layout: {} · theme: {}", layout.id(), theme.id)));
                // Balanced tags: every `<g` is closed.
                assert_eq!(svg.matches("<g").count(), svg.matches("</g>").count());
            }
        }
    }
}

#[test]
fn a_user_written_conversation_is_kept_and_capped_at_five_a_side() {
    let mut options = ChatOptions::from_query("layout=whatsapp").unwrap();
    options.set_messages(&format!(
        "{CONVERSATION}\n< fifth?\n> fifth!\n< sixth?\n> sixth!"
    ));
    let svg = render_chat(&profile(), CardOptions::default(), &options);
    assert!(svg.contains("Scalable APIs, distributed systems and AI-powered products."));
    assert!(svg.contains("fifth!") && !svg.contains("sixth"));
    assert_eq!(svg.matches("class=\"m\"").count(), 10);
}

#[test]
fn a_thin_profile_still_gets_a_conversation_with_its_blog() {
    let data = ChatData::from_json(&json!({
        "login": "dev", "name": "Dev", "blog": "https://dev.example/"
    }))
    .unwrap();
    let svg = render_chat(
        &data,
        CardOptions::default(),
        &ChatOptions::from_query("").unwrap(),
    );
    assert!(svg.contains("dev.example") && svg.contains("Hi, I&#39;m Dev."));
    assert_eq!(svg.matches("class=\"m\"").count(), 6);
}

#[test]
fn the_locale_changes_the_words_and_arabic_mirrors_the_card() {
    let hi = card("locale=hi");
    assert!(hi.contains("ऑनलाइन") && hi.contains("मेरे बारे में"));
    let en = card("");
    let ar = card("locale=ar");
    assert!(ar.contains("متصل") && ar.contains("direction=\"rtl\""));
    assert!(!en.contains("direction=\"rtl\""));
    // A received bubble starts on the left in English and on the right in Arabic.
    let first_x = |svg: &str| -> f64 {
        let at = svg.find("<g class=\"m\"").unwrap();
        let path = &svg[at..][svg[at..].find("<path d=\"M").unwrap() + 10..];
        path[..path.find(',').unwrap()].parse().unwrap()
    };
    assert!(first_x(&en) < 400.0 && first_x(&ar) > 400.0);
    // An unknown language with a valid code falls back to English.
    assert!(card("locale=sv").contains("ABOUT ME"));
}

#[test]
fn a_content_file_names_the_messages_per_locale() {
    let mut options = ChatOptions::from_query("locale=hi").unwrap();
    options
        .apply_file(
            r#"{"status": "usually replies in a commit",
                "messages": ["< Hi", "> Hello"],
                "locales": {"hi": {"messages": ["< नमस्ते", "> जी, बताइए"]}}}"#,
        )
        .unwrap();
    let svg = render_chat(&profile(), CardOptions::default(), &options);
    assert!(svg.contains("जी, बताइए") && !svg.contains(">Hello<"));
    assert!(svg.contains("usually replies in a commit"));
}

#[test]
fn colors_and_overrides_reach_the_svg_and_text_is_escaped() {
    let svg =
        card("name=%3Cscript%3E&bg_color=123456&sent_color=ff00aa&status=a%26b&hide_border=true");
    assert!(svg.contains("&lt;script&gt;") && !svg.contains("<script>"));
    assert!(svg.contains("fill=\"#123456\"") && svg.contains("fill=\"#ff00aa\""));
    assert!(svg.contains("a&amp;b"));
    // The border is a rect with a stroke; none is drawn.
    assert!(!svg.contains("stroke-opacity=\".6\""));
}

#[test]
fn without_an_avatar_the_initials_are_drawn() {
    let data = profile();
    let svg = render_chat(
        &data,
        CardOptions::default(),
        &ChatOptions::from_query("").unwrap(),
    );
    assert!(!svg.contains("data:image") && svg.contains(">MO<"));
    // `avatar=none` hides the picture even when there is one.
    assert!(!card("avatar=none").contains("data:image"));
}

#[test]
fn animations_can_be_turned_off_and_size_sets_the_width() {
    let mut options = ChatOptions::from_query("").unwrap();
    let data = profile();
    let still = render_chat(
        &data,
        CardOptions {
            animate: false,
            ..CardOptions::default()
        },
        &options,
    );
    assert!(!still.contains("@keyframes") && !still.contains("class=\"m\""));
    assert!(card("").contains("@keyframes"));
    assert!(still.contains("width=\"814\""));
    let large = render_chat(
        &data,
        CardOptions {
            size: CardSize::Large,
            ..CardOptions::default()
        },
        &options,
    );
    assert!(large.contains("width=\"1221\""));
    options.width = Some(500);
    assert!(render_chat(&data, CardOptions::default(), &options).contains("width=\"500\""));
}

#[test]
fn every_locale_draws_the_default_conversation() {
    for locale in CHAT_LOCALES {
        let svg = card(&format!("locale={}", locale.id));
        assert!(svg.contains(&format!("lang=\"{}\"", locale.id)));
        assert!(svg.contains("Mona"), "{}", locale.id);
    }
}

/// Writes sample cards to `$CHAT_SAMPLES_DIR` (used for the docs and for a
/// look at every layout): `CHAT_SAMPLES_DIR=out cargo test --test chat_card
/// write_samples -- --ignored`.
#[test]
#[ignore = "writes files"]
fn write_samples() {
    let dir =
        std::path::PathBuf::from(std::env::var("CHAT_SAMPLES_DIR").expect("CHAT_SAMPLES_DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    let mut data = profile();
    data.avatar = Some(avatar());
    let write = |name: &str, query: &str, conversation: bool, animate: bool| {
        let mut options = ChatOptions::from_query(query).unwrap();
        if conversation {
            options.set_messages(CONVERSATION);
            options
                .status
                .get_or_insert("online · usually replies in a commit".to_owned());
        }
        let card = CardOptions {
            animate,
            ..CardOptions::default()
        };
        std::fs::write(
            dir.join(format!("{name}.svg")),
            render_chat(&data, card, &options),
        )
        .unwrap();
    };
    // The screenshot this card was made from.
    write("reference", "width=1280&theme=dark", true, false);
    write("reference-animated", "width=1280&theme=dark", true, true);
    for layout in ChatLayout::ALL {
        for mode in ["dark", "light"] {
            write(
                &format!("{}-{mode}", layout.id()),
                &format!("layout={}&theme={mode}", layout.id()),
                false,
                false,
            );
        }
    }
    for (theme, layout) in [
        ("dracula", "telegram"),
        ("sunset", "instagram"),
        ("nord", "messenger"),
        ("solarized-light", "imessage"),
        ("neon-nights", "whatsapp"),
    ] {
        write(
            &format!("theme-{theme}"),
            &format!("layout={layout}&theme={theme}"),
            true,
            false,
        );
    }
    for locale in ["hi", "te", "ja", "ar", "de", "ru"] {
        write(
            &format!("locale-{locale}"),
            &format!("layout=default&locale={locale}"),
            false,
            false,
        );
    }
    write(
        "rtl-whatsapp",
        "layout=whatsapp&locale=ar&show_input=true",
        false,
        false,
    );
    write(
        "rtl-instagram",
        "layout=instagram&locale=ar&theme=light",
        false,
        false,
    );
}
