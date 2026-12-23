//! What the chat card knows: the GitHub profile ([`ChatData`]) and the
//! conversation ([`ChatMessage`]).
//!
//! The profile comes from `GET /users/{login}` and, to fill the default
//! conversation, `GET /users/{login}/repos`. Neither needs a token.

use std::collections::HashMap;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use super::locale::ChatLocale;

/// Most messages per side, so a card stays a card.
pub const MAX_PER_SIDE: usize = 5;
/// Longest message, in characters. A longer one ends in `…`.
pub const MAX_TEXT: usize = 220;

/// One message. `from_me` is the owner of the profile (the sender, the colored
/// bubbles). The other side is the visitor who asks.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatMessage {
    pub from_me: bool,
    pub text: String,
}

impl ChatMessage {
    pub fn new(from_me: bool, text: &str) -> Option<Self> {
        let text = collapse(text);
        if text.is_empty() {
            return None;
        }
        Some(Self {
            from_me,
            text: shorten(&text, MAX_TEXT),
        })
    }
}

/// An avatar picture, ready to go into an SVG `href`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatAvatar {
    pub mime: &'static str,
    pub base64: String,
}

impl ChatAvatar {
    /// `None` unless `bytes` is a PNG, JPEG, GIF or WebP picture.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mime = if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
            "image/png"
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            "image/jpeg"
        } else if bytes.starts_with(b"GIF8") {
            "image/gif"
        } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
            "image/webp"
        } else {
            return None;
        };
        Some(Self {
            mime,
            base64: STANDARD.encode(bytes),
        })
    }

    pub fn href(&self) -> String {
        format!("data:{};base64,{}", self.mime, self.base64)
    }
}

/// A repository, for the "right now" answer.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub struct ChatRepo {
    pub name: String,
    pub description: Option<String>,
}

/// What GitHub says about the person.
#[derive(Clone, Debug, Default, Eq, PartialEq, serde::Serialize)]
pub struct ChatData {
    pub login: String,
    /// The display name, or the login when there is none.
    pub name: String,
    pub bio: Option<String>,
    pub location: Option<String>,
    pub company: Option<String>,
    pub blog: Option<String>,
    pub public_repos: u64,
    pub followers: u64,
    pub stars: u64,
    /// Most used languages of the owned repositories, most used first.
    pub languages: Vec<String>,
    pub latest: Option<ChatRepo>,
    pub avatar_url: Option<String>,
    #[serde(skip)]
    pub avatar: Option<ChatAvatar>,
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn shorten(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(limit.saturating_sub(1)).collect();
    short.truncate(short.trim_end().len());
    short.push('…');
    short
}

fn text_field(value: &Value, key: &str) -> Option<String> {
    value[key]
        .as_str()
        .map(collapse)
        .filter(|text| !text.is_empty())
}

impl ChatData {
    /// Reads `GET /users/{login}`. `None` when it has no login.
    pub fn from_json(user: &Value) -> Option<Self> {
        let login = user["login"].as_str().filter(|login| !login.is_empty())?;
        let blog = text_field(user, "blog").map(|blog| {
            blog.trim_start_matches("https://")
                .trim_start_matches("http://")
                .trim_end_matches('/')
                .to_owned()
        });
        Some(Self {
            login: login.to_owned(),
            name: text_field(user, "name").unwrap_or_else(|| login.to_owned()),
            bio: text_field(user, "bio").map(|bio| shorten(&bio, 150)),
            location: text_field(user, "location"),
            company: text_field(user, "company").map(|c| c.trim_start_matches('@').to_owned()),
            blog: blog.filter(|blog| !blog.is_empty()),
            public_repos: user["public_repos"].as_u64().unwrap_or(0),
            followers: user["followers"].as_u64().unwrap_or(0),
            avatar_url: text_field(user, "avatar_url"),
            ..Self::default()
        })
    }

    /// Adds what the owned repositories say: stars, languages, the latest push.
    /// `repos` is the answer of `GET /users/{login}/repos?sort=pushed`.
    pub fn with_repos(mut self, repos: &Value) -> Self {
        let Some(repos) = repos.as_array() else {
            return self;
        };
        let mut counts: HashMap<String, (u32, u64)> = HashMap::new();
        for repo in repos
            .iter()
            .filter(|repo| repo["fork"] != Value::Bool(true))
        {
            let stars = repo["stargazers_count"].as_u64().unwrap_or(0);
            self.stars += stars;
            if let Some(language) = repo["language"].as_str() {
                let entry = counts.entry(language.to_owned()).or_default();
                entry.0 += 1;
                entry.1 += stars;
            }
            let own_profile = repo["name"]
                .as_str()
                .is_some_and(|name| name.eq_ignore_ascii_case(&self.login) || name == ".github");
            if self.latest.is_none()
                && !own_profile
                && repo["archived"] != Value::Bool(true)
                && let Some(name) = repo["name"].as_str()
            {
                self.latest = Some(ChatRepo {
                    name: name.to_owned(),
                    description: text_field(repo, "description"),
                });
            }
        }
        let mut ranked: Vec<(String, (u32, u64))> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        self.languages = ranked.into_iter().take(6).map(|(name, _)| name).collect();
        self
    }

    /// Made-up data for the sample card of the web page and the docs.
    pub fn sample() -> Self {
        Self {
            login: "octocat".to_owned(),
            name: "Mona Octocat".to_owned(),
            bio: Some("a full-stack & backend engineer.".to_owned()),
            location: Some("San Francisco".to_owned()),
            company: Some("GitHub".to_owned()),
            blog: Some("github.blog".to_owned()),
            public_repos: 42,
            followers: 1_280,
            stars: 3_400,
            languages: ["Java", "TypeScript", "Python", "Go", "Rust"]
                .map(str::to_owned)
                .to_vec(),
            latest: Some(ChatRepo {
                name: "hello-world".to_owned(),
                description: None,
            }),
            avatar_url: None,
            avatar: None,
        }
    }
}

/// Reads a conversation written as lines: `< what the visitor says` and
/// `> what you answer`. A line with neither sign continues the message above.
pub fn parse_messages(text: &str) -> Vec<ChatMessage> {
    let mut raw: Vec<(bool, String)> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('>') {
            raw.push((true, rest.to_owned()));
        } else if let Some(rest) = line.strip_prefix('<') {
            raw.push((false, rest.to_owned()));
        } else if let Some((_, last)) = raw.last_mut() {
            last.push(' ');
            last.push_str(line);
        }
    }
    limit(
        raw.iter()
            .filter_map(|(from_me, text)| ChatMessage::new(*from_me, text))
            .collect(),
    )
}

/// Keeps the first [`MAX_PER_SIDE`] messages of each side, in order.
pub fn limit(messages: Vec<ChatMessage>) -> Vec<ChatMessage> {
    let (mut mine, mut theirs) = (0, 0);
    messages
        .into_iter()
        .filter(|message| {
            let count = if message.from_me {
                &mut mine
            } else {
                &mut theirs
            };
            *count += 1;
            *count <= MAX_PER_SIDE
        })
        .collect()
}

/// A message of a content file: `"> text"`, `"< text"` or
/// `{"from": "me"|"them", "text": "..."}`.
fn message_from_json(value: &Value) -> Option<ChatMessage> {
    if let Some(line) = value.as_str() {
        return parse_messages(line).into_iter().next();
    }
    let from = value["from"].as_str()?.to_ascii_lowercase();
    let from_me = matches!(
        from.as_str(),
        "me" | "sender" | "owner" | "self" | "sent" | "right"
    );
    let other = matches!(
        from.as_str(),
        "them" | "receiver" | "visitor" | "other" | "received" | "left"
    );
    if !from_me && !other {
        return None;
    }
    ChatMessage::new(from_me, value["text"].as_str()?)
}

/// The parts of a content file that may be set. See `docs/cards/chat.md`.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ChatContent {
    pub name: Option<String>,
    pub status: Option<String>,
    pub label: Option<String>,
    pub avatar: Option<String>,
    pub messages: Vec<ChatMessage>,
}

impl ChatContent {
    /// Reads the content file for `locale`: the top-level fields, with those
    /// of `locales.<id>` laid over them.
    pub fn from_json(file: &Value, locale: &str) -> Self {
        let mut content = Self::default();
        let layers = [Some(file), file["locales"].get(locale)];
        for layer in layers.into_iter().flatten() {
            for (slot, key) in [
                (&mut content.name, "name"),
                (&mut content.status, "status"),
                (&mut content.label, "label"),
                (&mut content.avatar, "avatar"),
            ] {
                if let Some(text) = text_field(layer, key) {
                    *slot = Some(text);
                }
            }
            match &layer["messages"] {
                Value::String(lines) => content.messages = parse_messages(lines),
                Value::Array(items) => {
                    content.messages = limit(items.iter().filter_map(message_from_json).collect());
                }
                _ => {}
            }
        }
        content
    }
}

/// `950`, `1.2k`, `21.7k`, `3.4M`: a count short enough for a bubble.
pub(super) fn compact(count: u64) -> String {
    fn scaled(count: u64, unit: u64, suffix: &str) -> String {
        let tenths = (count * 10 + unit / 2) / unit;
        if tenths.is_multiple_of(10) {
            format!("{}{suffix}", tenths / 10)
        } else {
            format!("{}.{}{suffix}", tenths / 10, tenths % 10)
        }
    }
    match count {
        0..=999 => count.to_string(),
        1_000..=999_499 => scaled(count, 1_000, "k"),
        _ => scaled(count, 1_000_000, "M"),
    }
}

fn fill(template: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(template.to_owned(), |text, (key, value)| {
            text.replace(&format!("{{{key}}}"), value)
        })
}

/// The conversation drawn when the user writes none: up to five questions and
/// answers built from the profile, in the language of `locale`.
pub fn default_messages(data: &ChatData, locale: &ChatLocale) -> Vec<ChatMessage> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    let name = data.name.as_str();
    let intro = match &data.bio {
        Some(bio) => fill(locale.a_intro, &[("name", name), ("bio", bio)]),
        None => fill(locale.a_intro_plain, &[("name", name)]),
    };
    pairs.push((locale.q_intro.to_owned(), intro));
    pairs.push((
        locale.q_build.to_owned(),
        fill(
            locale.a_build,
            &[
                ("repos", &compact(data.public_repos)),
                ("stars", &compact(data.stars)),
                ("followers", &compact(data.followers)),
            ],
        ),
    ));
    if !data.languages.is_empty() {
        pairs.push((locale.q_stack.to_owned(), data.languages.join(" · ")));
    }
    let place = match (&data.location, &data.company) {
        (Some(location), Some(company)) => Some(format!("{location} · {company}")),
        (Some(place), None) | (None, Some(place)) => Some(place.clone()),
        (None, None) => None,
    };
    if let Some(place) = place {
        pairs.push((
            locale.q_where.to_owned(),
            fill(locale.a_where, &[("place", &place)]),
        ));
    }
    if let Some(repo) = &data.latest {
        let mut answer = fill(locale.a_now, &[("repo", &repo.name)]);
        if let Some(description) = &repo.description {
            answer = format!("{answer} {}", shorten(description, 90));
        }
        pairs.push((locale.q_now.to_owned(), answer));
    }
    if let Some(blog) = &data.blog {
        pairs.push((locale.q_more.to_owned(), blog.clone()));
    }
    pairs
        .into_iter()
        .take(MAX_PER_SIDE)
        .flat_map(|(question, answer)| {
            [
                ChatMessage::new(false, &question),
                ChatMessage::new(true, &answer),
            ]
        })
        .flatten()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lines_make_messages_and_each_side_is_capped() {
        let text = "< hi\n> hello\n  there\n< a\n< b\n< c\n< d\n< e\n> x";
        let messages = parse_messages(text);
        assert_eq!(messages[1].text, "hello there");
        assert!(messages[1].from_me && !messages[0].from_me);
        assert_eq!(messages.iter().filter(|m| !m.from_me).count(), 5);
        assert_eq!(messages.iter().filter(|m| m.from_me).count(), 2);
        assert!(parse_messages("no sign at all").is_empty());
    }

    #[test]
    fn counts_are_shortened() {
        assert_eq!(compact(0), "0");
        assert_eq!(compact(999), "999");
        assert_eq!(compact(1_000), "1k");
        assert_eq!(compact(1_280), "1.3k");
        assert_eq!(compact(21_682), "21.7k");
        assert_eq!(compact(999_499), "999.5k");
        assert_eq!(compact(1_000_000), "1M");
        assert_eq!(compact(3_450_000), "3.5M");
    }

    #[test]
    fn long_messages_are_cut() {
        let message = ChatMessage::new(true, &"word ".repeat(100)).unwrap();
        assert!(message.text.ends_with('…'));
        assert_eq!(message.text.chars().count(), MAX_TEXT);
    }

    #[test]
    fn a_profile_is_read_and_repos_add_stars_and_languages() {
        let user = json!({
            "login": "octocat", "name": null, "bio": "Hi\nthere", "blog": "https://octo.dev/",
            "company": "@github", "public_repos": 8, "followers": 3,
            "avatar_url": "https://avatars.githubusercontent.com/u/1?v=4"
        });
        let repos = json!([
            {"name": "octocat", "language": "Shell", "stargazers_count": 1},
            {"name": "api", "language": "Go", "stargazers_count": 10, "description": "An API"},
            {"name": "web", "language": "Go", "stargazers_count": 5},
            {"name": "fork", "language": "C", "stargazers_count": 999, "fork": true},
            {"name": "ui", "language": "CSS", "stargazers_count": 0}
        ]);
        let data = ChatData::from_json(&user).unwrap().with_repos(&repos);
        assert_eq!(data.name, "octocat");
        assert_eq!(data.bio.as_deref(), Some("Hi there"));
        assert_eq!(data.blog.as_deref(), Some("octo.dev"));
        assert_eq!(data.company.as_deref(), Some("github"));
        assert_eq!(data.stars, 16);
        assert_eq!(data.languages, ["Go", "Shell", "CSS"]);
        assert_eq!(data.latest.unwrap().name, "api");
        assert!(ChatData::from_json(&json!({})).is_none());
    }

    #[test]
    fn the_default_conversation_has_up_to_five_pairs() {
        let locale = super::super::locale::locale_of("en");
        let messages = default_messages(&ChatData::sample(), locale);
        assert_eq!(messages.len(), 10);
        assert!(!messages[0].from_me && messages[1].from_me);
        assert!(
            messages[1]
                .text
                .starts_with("Hi, I'm Mona Octocat — a full-stack")
        );
        let bare = ChatData {
            login: "x".into(),
            name: "x".into(),
            ..ChatData::default()
        };
        assert_eq!(default_messages(&bare, locale).len(), 4);
    }

    #[test]
    fn a_content_file_layers_the_locale_over_the_base() {
        let file = json!({
            "name": "Mona", "status": "online",
            "messages": ["< Hi", "> Hello"],
            "locales": {"hi": {"status": "ऑनलाइन", "messages": [
                {"from": "them", "text": "नमस्ते"}, {"from": "me", "text": "जी"}
            ]}}
        });
        let en = ChatContent::from_json(&file, "en");
        assert_eq!(en.status.as_deref(), Some("online"));
        assert_eq!(en.messages.len(), 2);
        let hi = ChatContent::from_json(&file, "hi");
        assert_eq!(hi.name.as_deref(), Some("Mona"));
        assert_eq!(hi.status.as_deref(), Some("ऑनलाइन"));
        assert_eq!(hi.messages[1].text, "जी");
    }

    #[test]
    fn avatars_are_recognised_by_their_bytes() {
        assert_eq!(
            ChatAvatar::from_bytes(&[0x89, b'P', b'N', b'G', 1, 2])
                .unwrap()
                .mime,
            "image/png"
        );
        assert!(ChatAvatar::from_bytes(b"<html>").is_none());
    }
}
