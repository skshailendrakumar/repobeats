//! The activity card: everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`ACTIVITY_THEMES`])
//! - `locale.rs`: the words of the card (`locale=`)
//! - `options.rs`: how `theme` is read ([`parse_theme`])
//! - `render.rs`: the SVG ([`render`], [`SvgCardRenderer`])
//!
//! The data comes from the collector in `src/collector.rs`. The card is drawn
//! by the CLI and the GitHub Action (`src/main.rs`), not by the server.
//! The panel, fonts and helpers it shares with the contributors and overview
//! cards are in `../render.rs`.

mod locale;
mod options;
mod render;
mod theme;

pub use locale::{ACTIVITY_LOCALES, ActivityLocale, parse_activity_locale};
pub use options::{parse_theme, theme_ids};
pub use render::{CardRenderError, CardRenderer, SvgCardRenderer, render};
pub use theme::{ACTIVITY_THEMES, ActivityTheme};
