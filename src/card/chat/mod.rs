//! The chat card: a GitHub profile told as a conversation in the look of a
//! chat app. Everything it needs lives in this folder.
//!
//! - `layout.rs`: the chat apps ([`ChatLayout`]): default, WhatsApp, iMessage,
//!   Instagram, Telegram, Messenger
//! - `theme.rs`: the colors ([`CHAT_THEMES`])
//! - `locale.rs`: the words of the card, in 16 languages ([`CHAT_LOCALES`])
//! - `data.rs`: the profile ([`ChatData`]) and the messages ([`ChatMessage`])
//! - `options.rs`: the options read from a query ([`ChatOptions`])
//! - `render.rs`: the SVG ([`render_chat`])
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/chat`
//!
//! The profile is fetched by `Collector::chat` in `src/collector.rs`.

mod data;
mod layout;
mod locale;
mod options;
mod render;
mod theme;

pub use data::{
    ChatAvatar, ChatContent, ChatData, ChatMessage, ChatRepo, MAX_PER_SIDE, MAX_TEXT,
    default_messages, parse_messages,
};
pub use layout::{ChatLayout, LayoutSpec};
pub use locale::{CHAT_LOCALES, ChatLocale, locale_list, parse_locale as parse_chat_locale};
pub use options::{AvatarSource, ChatColors, ChatOptions};
pub use render::render_chat;
pub use theme::{CHAT_THEMES, ChatTheme, Palette};
