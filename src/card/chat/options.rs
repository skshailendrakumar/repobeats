//! Options of the chat card, read from a URL query or the `chat_options` action
//! input.
//!
//! | Name | Meaning | Default |
//! |------|---------|---------|
//! | `layout` | The chat app to imitate: `default`, `whatsapp`, `imessage`, `instagram`, `telegram`, `messenger` | `default` |
//! | `theme` | `dark`, `light` (each layout's own colors) or a named theme such as `dracula` | `dark` |
//! | `locale` | Language of the card's words and of the generated conversation | `en` |
//! | `name` | The name in the header | the GitHub name |
//! | `status` | The line under the name | `online` in the locale |
//! | `label` | A word at the right of the header | `ABOUT ME` on the default layout |
//! | `avatar` | `none`, or an `https://` picture to use instead of the GitHub one | the GitHub avatar |
//! | `messages` | The conversation: lines starting with `<` (visitor) or `>` (you) | built from the profile |
//! | `show_time`, `show_input` | Timestamps, the input bar | by layout |
//! | `time` | The time of the first message, `HH:MM` | `09:41` |
//! | `width` | Card width in pixels, 320 to 1400 | `size` of the action |
//! | `hide_border`, `border_radius` | The border and the corner radius | border on, 14 |
//! | `bg_color`, `header_color`, `text_color`, `sent_color`, `sent_text_color`, `recv_color`, `accent_color` | One color of the theme | theme |

use serde_json::Value;

use super::{
    data::{ChatContent, ChatMessage, limit, parse_messages},
    layout::ChatLayout,
    locale::{ChatLocale, locale_list, parse_locale},
    theme::ChatTheme,
};
use crate::params::{ParamError, invalid, parse_bool};

pub const MIN_WIDTH: u32 = 320;
pub const MAX_WIDTH: u32 = 1_400;

/// Colors given one by one. Each replaces that color of the theme.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ChatColors {
    pub bg: Option<String>,
    pub header: Option<String>,
    pub text: Option<String>,
    pub sent: Option<String>,
    pub sent_text: Option<String>,
    pub recv: Option<String>,
    pub accent: Option<String>,
}

/// Where the avatar comes from.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum AvatarSource {
    #[default]
    GitHub,
    Hidden,
    Url(String),
}

#[derive(Clone, Debug)]
pub struct ChatOptions {
    pub layout: ChatLayout,
    pub theme: &'static ChatTheme,
    pub locale: &'static ChatLocale,
    pub name: Option<String>,
    pub status: Option<String>,
    pub label: Option<String>,
    pub avatar: AvatarSource,
    /// Empty: the conversation is built from the profile.
    pub messages: Vec<ChatMessage>,
    pub show_time: Option<bool>,
    pub show_input: Option<bool>,
    pub time: (u32, u32),
    pub width: Option<u32>,
    pub hide_border: bool,
    pub border_radius: f64,
    pub colors: ChatColors,
}

impl Default for ChatOptions {
    fn default() -> Self {
        Self {
            layout: ChatLayout::Default,
            theme: ChatTheme::default_theme(),
            locale: parse_locale("en").expect("en is a locale"),
            name: None,
            status: None,
            label: None,
            avatar: AvatarSource::GitHub,
            messages: Vec::new(),
            show_time: None,
            show_input: None,
            time: (9, 41),
            width: None,
            hide_border: false,
            border_radius: 14.0,
            colors: ChatColors::default(),
        }
    }
}

/// `#rgb`, `#rrggbb` or `#rrggbbaa` (the `#` is optional), or `transparent`.
fn color(value: &str) -> Option<String> {
    let value = value.trim().to_ascii_lowercase();
    if value == "transparent" {
        return Some(value);
    }
    let hex = value.strip_prefix('#').unwrap_or(&value);
    (matches!(hex.len(), 3 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{hex}"))
}

fn parse_time(value: &str) -> Option<(u32, u32)> {
    let (hours, minutes) = value.split_once(':')?;
    let (hours, minutes) = (hours.trim().parse().ok()?, minutes.trim().parse().ok()?);
    (hours < 24 && minutes < 60).then_some((hours, minutes))
}

impl ChatOptions {
    /// Reads a URL query string such as `layout=whatsapp&theme=dark&locale=hi`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        Self::from_pairs(form_urlencoded::parse(query.as_bytes()))
    }

    /// Reads the parameters. Names are case-insensitive, empty values count as
    /// unset and names this card does not know are ignored, so `user` and
    /// cache-busting parameters can sit in the same query. A wrong number or
    /// color is left out, as on the other cards. A wrong `layout`, `theme`,
    /// `locale` or flag is an error.
    pub fn from_pairs<I, K, V>(pairs: I) -> Result<Self, ParamError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: AsRef<str>,
        V: AsRef<str>,
    {
        let mut options = Self::default();
        for (key, value) in pairs {
            let value = value.as_ref().trim();
            if value.is_empty() {
                continue;
            }
            let name = key.as_ref().to_ascii_lowercase();
            match name.as_str() {
                "layout" => {
                    options.layout = ChatLayout::parse(value).ok_or_else(|| {
                        invalid("layout", value, &format!("use {}", ChatLayout::id_list()))
                    })?;
                }
                "theme" => {
                    options.theme = ChatTheme::parse(value).ok_or_else(|| {
                        invalid("theme", value, &format!("use {}", ChatTheme::id_list()))
                    })?;
                }
                "locale" => {
                    options.locale = parse_locale(value).ok_or_else(|| {
                        invalid("locale", value, &format!("use {}", locale_list()))
                    })?;
                }
                "name" => options.name = Some(value.to_owned()),
                "status" => options.status = Some(value.to_owned()),
                "label" => options.label = Some(value.to_owned()),
                "avatar" => {
                    options.avatar = if matches!(
                        value.to_ascii_lowercase().as_str(),
                        "none" | "off" | "false" | "hide"
                    ) {
                        AvatarSource::Hidden
                    } else if value.starts_with("https://") {
                        AvatarSource::Url(value.to_owned())
                    } else if matches!(value.to_ascii_lowercase().as_str(), "github" | "auto") {
                        AvatarSource::GitHub
                    } else {
                        return Err(invalid("avatar", value, "use none or an https:// address"));
                    };
                }
                "messages" => options.messages = parse_messages(value),
                "show_time" => options.show_time = Some(parse_bool("show_time", value)?),
                "show_input" => options.show_input = Some(parse_bool("show_input", value)?),
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                "time" => {
                    if let Some(time) = parse_time(value) {
                        options.time = time;
                    }
                }
                "width" => {
                    if let Ok(width) = value.parse::<u32>() {
                        options.width = Some(width.clamp(MIN_WIDTH, MAX_WIDTH));
                    }
                }
                "border_radius" => {
                    if let Some(radius) = value
                        .parse::<f64>()
                        .ok()
                        .filter(|r| r.is_finite() && (0.0..=60.0).contains(r))
                    {
                        options.border_radius = radius;
                    }
                }
                other => {
                    let colors = &mut options.colors;
                    let slot = match other {
                        "bg_color" => &mut colors.bg,
                        "header_color" => &mut colors.header,
                        "text_color" => &mut colors.text,
                        "sent_color" => &mut colors.sent,
                        "sent_text_color" => &mut colors.sent_text,
                        "recv_color" => &mut colors.recv,
                        "accent_color" => &mut colors.accent,
                        _ => continue,
                    };
                    if let Some(color) = color(value) {
                        *slot = Some(color);
                    }
                }
            }
        }
        Ok(options)
    }

    /// Sets the conversation from the `chat_messages` input, unless the query
    /// already gave one. A text with no `<` or `>` line changes nothing.
    pub fn set_messages(&mut self, text: &str) {
        if self.messages.is_empty() {
            self.messages = parse_messages(text);
        }
    }

    /// Fills what is still empty from a content file (JSON). `chat_options`
    /// and `chat_messages` win over the file, and the file over the profile.
    pub fn apply_file(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let file: Value = serde_json::from_str(json)?;
        let content = ChatContent::from_json(&file, self.locale.id);
        fn fill(slot: &mut Option<String>, value: Option<String>) {
            if slot.is_none() {
                *slot = value;
            }
        }
        fill(&mut self.name, content.name);
        fill(&mut self.status, content.status);
        fill(&mut self.label, content.label);
        if self.messages.is_empty() {
            self.messages = limit(content.messages);
        }
        if let Some(avatar) = content.avatar
            && self.avatar == AvatarSource::GitHub
        {
            if avatar.eq_ignore_ascii_case("none") {
                self.avatar = AvatarSource::Hidden;
            } else if avatar.starts_with("https://") {
                self.avatar = AvatarSource::Url(avatar);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(query: &str) -> ChatOptions {
        ChatOptions::from_query(query).unwrap()
    }

    #[test]
    fn nothing_given_is_the_default() {
        let options = parse("user=x&animate=false&v=2&theme=");
        assert_eq!(options.layout, ChatLayout::Default);
        assert_eq!(options.theme.id, "dark");
        assert_eq!(options.locale.id, "en");
        assert!(options.messages.is_empty() && options.name.is_none());
    }

    #[test]
    fn layout_theme_and_locale_are_checked() {
        let options = parse("layout=WhatsApp&theme=Tokyo_Night&locale=hi");
        assert_eq!(options.layout, ChatLayout::Whatsapp);
        assert_eq!(options.theme.id, "tokyo-night");
        assert_eq!(options.locale.id, "hi");
        assert_eq!(parse("layout=ios").layout, ChatLayout::Imessage);
        let error = ChatOptions::from_query("layout=slack")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("slack") && error.contains("whatsapp"),
            "{error}"
        );
        assert!(ChatOptions::from_query("theme=nope").is_err());
        assert!(ChatOptions::from_query("locale=!!").is_err());
        assert!(ChatOptions::from_query("show_time=maybe").is_err());
    }

    #[test]
    fn typos_in_numbers_and_colors_do_not_stop_the_card() {
        let options =
            parse("width=99999&border_radius=abc&bg_color=zzz&sent_color=ff8a3d&time=25:00");
        assert_eq!(options.width, Some(MAX_WIDTH));
        assert_eq!(options.border_radius, 14.0);
        assert_eq!(options.colors.bg, None);
        assert_eq!(options.colors.sent.as_deref(), Some("#ff8a3d"));
        assert_eq!(options.time, (9, 41));
        assert_eq!(parse("time=18:05").time, (18, 5));
    }

    #[test]
    fn avatar_is_none_or_https() {
        assert_eq!(parse("avatar=none").avatar, AvatarSource::Hidden);
        assert_eq!(
            parse("avatar=https://x.dev/a.png").avatar,
            AvatarSource::Url("https://x.dev/a.png".into())
        );
        assert!(ChatOptions::from_query("avatar=http://x.dev/a.png").is_err());
    }

    #[test]
    fn the_query_beats_the_file_and_the_file_fills_the_rest() {
        let mut options = parse("locale=hi&name=Query");
        options.set_messages("< a\n> b");
        options
            .apply_file(
                r#"{"name":"File","status":"base","messages":["< x"],
                    "locales":{"hi":{"status":"नमस्ते"}}}"#,
            )
            .unwrap();
        assert_eq!(options.name.as_deref(), Some("Query"));
        assert_eq!(options.status.as_deref(), Some("नमस्ते"));
        assert_eq!(options.messages.len(), 2);
        assert!(options.apply_file("not json").is_err());
    }
}
