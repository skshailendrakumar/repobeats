//! Colors of the chat card. `dark` and `light` are the native colors of each
//! layout (WhatsApp green, iMessage blue, ...). The other themes bring their
//! own colors and work on every layout.

use super::layout::ChatLayout;

/// Every color the card draws with. Colors are CSS text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Palette {
    pub bg: &'static str,
    pub header_bg: &'static str,
    pub header_text: &'static str,
    pub header_sub: &'static str,
    pub label: &'static str,
    pub border: &'static str,
    pub recv_bg: &'static str,
    pub recv_text: &'static str,
    pub sent_bg: &'static str,
    /// The end of a gradient on the sent bubble.
    pub sent_bg2: Option<&'static str>,
    pub sent_text: &'static str,
    pub accent: &'static str,
    pub meta_recv: &'static str,
    pub meta_sent: &'static str,
    pub input_bg: &'static str,
    /// Dots of the wallpaper, when the layout has one.
    pub wallpaper: &'static str,
}

/// The colors a named theme gives. The rest is derived.
#[derive(Debug)]
struct Basic {
    bg: &'static str,
    header: &'static str,
    text: &'static str,
    muted: &'static str,
    recv: &'static str,
    sent: &'static str,
    sent2: Option<&'static str>,
    sent_text: &'static str,
    accent: &'static str,
}

impl Basic {
    fn palette(&self) -> Palette {
        Palette {
            bg: self.bg,
            header_bg: self.header,
            header_text: self.text,
            header_sub: self.accent,
            label: self.muted,
            border: self.muted,
            recv_bg: self.recv,
            recv_text: self.text,
            sent_bg: self.sent,
            sent_bg2: self.sent2,
            sent_text: self.sent_text,
            accent: self.accent,
            meta_recv: self.muted,
            meta_sent: self.sent_text,
            input_bg: self.recv,
            wallpaper: self.muted,
        }
    }
}

#[derive(Debug)]
pub struct ChatTheme {
    pub id: &'static str,
    pub name: &'static str,
    basic: Option<Basic>,
    pub dark: bool,
}

macro_rules! theme {
    ($id:literal, $name:literal, $dark:literal, $bg:literal, $header:literal, $text:literal,
     $muted:literal, $recv:literal, $sent:literal, $sent2:expr, $sent_text:literal, $accent:literal) => {
        ChatTheme {
            id: $id,
            name: $name,
            dark: $dark,
            basic: Some(Basic {
                bg: $bg,
                header: $header,
                text: $text,
                muted: $muted,
                recv: $recv,
                sent: $sent,
                sent2: $sent2,
                sent_text: $sent_text,
                accent: $accent,
            }),
        }
    };
}

pub static CHAT_THEMES: &[ChatTheme] = &[
    ChatTheme {
        id: "dark",
        name: "Dark (the layout's own)",
        basic: None,
        dark: true,
    },
    ChatTheme {
        id: "light",
        name: "Light (the layout's own)",
        basic: None,
        dark: false,
    },
    theme!(
        "dracula", "Dracula", true, "#282a36", "#21222c", "#f8f8f2", "#6272a4", "#44475a",
        "#bd93f9", None, "#282a36", "#50fa7b"
    ),
    theme!(
        "nord", "Nord", true, "#2e3440", "#3b4252", "#eceff4", "#81a1c1", "#434c5e", "#88c0d0",
        None, "#2e3440", "#a3be8c"
    ),
    theme!(
        "tokyo-night",
        "Tokyo Night",
        true,
        "#1a1b26",
        "#16161e",
        "#c0caf5",
        "#565f89",
        "#24283b",
        "#7aa2f7",
        None,
        "#1a1b26",
        "#9ece6a"
    ),
    theme!(
        "github-dimmed",
        "GitHub dimmed",
        true,
        "#22272e",
        "#2d333b",
        "#adbac7",
        "#768390",
        "#2d333b",
        "#316dca",
        None,
        "#ffffff",
        "#57ab5a"
    ),
    theme!(
        "solarized-light",
        "Solarized light",
        false,
        "#fdf6e3",
        "#eee8d5",
        "#586e75",
        "#93a1a1",
        "#eee8d5",
        "#268bd2",
        None,
        "#fdf6e3",
        "#859900"
    ),
    theme!(
        "sunset",
        "Sunset",
        true,
        "#1f1020",
        "#2a1530",
        "#ffe8d6",
        "#b08a9a",
        "#3a1f3d",
        "#ff6b35",
        Some("#f7418f"),
        "#1f1020",
        "#ffd166"
    ),
    theme!(
        "emerald", "Emerald", true, "#06140f", "#0b2118", "#d1fae5", "#5b9c85", "#12332a",
        "#10b981", None, "#03130d", "#34d399"
    ),
    theme!(
        "ultraviolet",
        "Ultraviolet",
        true,
        "#120b22",
        "#1b1033",
        "#ede9fe",
        "#8b7bb5",
        "#2a1a4d",
        "#8b5cf6",
        None,
        "#ffffff",
        "#c4b5fd"
    ),
    theme!(
        "neon-nights",
        "Neon nights",
        true,
        "#0a0a14",
        "#11111f",
        "#e8e8ff",
        "#6a6a9a",
        "#1a1a33",
        "#ff2e97",
        Some("#7c3aed"),
        "#ffffff",
        "#00f5d4"
    ),
    theme!(
        "aurora",
        "Aurora",
        true,
        "#0b1620",
        "#10202e",
        "#e0f2f1",
        "#6b9aa6",
        "#17303f",
        "#2dd4bf",
        Some("#38bdf8"),
        "#04222b",
        "#a7f3d0"
    ),
    theme!(
        "radical", "Radical", true, "#141321", "#1b1a2e", "#a9fef7", "#7a7aa8", "#232141",
        "#fe428e", None, "#ffffff", "#f8d847"
    ),
    theme!(
        "mono", "Mono", false, "#ffffff", "#fafafa", "#111111", "#888888", "#f0f0f0", "#111111",
        None, "#ffffff", "#22c55e"
    ),
    theme!(
        "rose", "Rose", false, "#fff1f2", "#ffe4e6", "#4c0519", "#be7e8a", "#fecdd3", "#e11d48",
        None, "#ffffff", "#16a34a"
    ),
];

impl ChatTheme {
    pub fn default_theme() -> &'static Self {
        &CHAT_THEMES[0]
    }

    /// Reads `theme=`: case, `_` and `github_dark` style spellings are forgiven.
    pub fn parse(value: &str) -> Option<&'static Self> {
        let id = value.trim().to_ascii_lowercase().replace('_', "-");
        CHAT_THEMES.iter().find(|theme| theme.id == id)
    }

    pub fn id_list() -> String {
        CHAT_THEMES
            .iter()
            .map(|theme| theme.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The colors of this theme on `layout`.
    pub fn palette(&self, layout: ChatLayout) -> Palette {
        match &self.basic {
            Some(basic) => basic.palette(),
            None => native(layout, self.dark),
        }
    }
}

/// The colors a layout's own app uses, in dark and light.
fn native(layout: ChatLayout, dark: bool) -> Palette {
    use ChatLayout::*;
    match (layout, dark) {
        (Default, true) => Palette {
            bg: "#0d0e10",
            header_bg: "#141518",
            header_text: "#f2f2f2",
            header_sub: "#7ed98f",
            label: "#5c5f66",
            border: "#26282c",
            recv_bg: "#1a1b1e",
            recv_text: "#f2f2f2",
            sent_bg: "#ff8a3d",
            sent_bg2: None,
            sent_text: "#231610",
            accent: "#5fd36f",
            meta_recv: "#7a7d85",
            meta_sent: "#5a3419",
            input_bg: "#1a1b1e",
            wallpaper: "#1a1b1e",
        },
        (Default, false) => Palette {
            bg: "#f4f1ec",
            header_bg: "#ffffff",
            header_text: "#1d1d1f",
            header_sub: "#2f9e44",
            label: "#9a9791",
            border: "#e0dcd4",
            recv_bg: "#e6e2db",
            recv_text: "#1d1d1f",
            sent_bg: "#ff8a3d",
            sent_bg2: None,
            sent_text: "#231610",
            accent: "#2f9e44",
            meta_recv: "#8c8982",
            meta_sent: "#7a4018",
            input_bg: "#e6e2db",
            wallpaper: "#e6e2db",
        },
        (Whatsapp, true) => Palette {
            bg: "#0b141a",
            header_bg: "#202c33",
            header_text: "#e9edef",
            header_sub: "#8696a0",
            label: "#8696a0",
            border: "#222d34",
            recv_bg: "#202c33",
            recv_text: "#e9edef",
            sent_bg: "#005c4b",
            sent_bg2: None,
            sent_text: "#e9edef",
            accent: "#00a884",
            meta_recv: "#8696a0",
            meta_sent: "#99beb7",
            input_bg: "#2a3942",
            wallpaper: "#111c23",
        },
        (Whatsapp, false) => Palette {
            bg: "#efeae2",
            header_bg: "#008069",
            header_text: "#ffffff",
            header_sub: "#d9fdd3",
            label: "#d9fdd3",
            border: "#d1d7db",
            recv_bg: "#ffffff",
            recv_text: "#111b21",
            sent_bg: "#d9fdd3",
            sent_bg2: None,
            sent_text: "#111b21",
            accent: "#25d366",
            meta_recv: "#667781",
            meta_sent: "#667781",
            input_bg: "#ffffff",
            wallpaper: "#e4ddd1",
        },
        (Imessage, true) => Palette {
            bg: "#000000",
            header_bg: "#1c1c1e",
            header_text: "#ffffff",
            header_sub: "#8e8e93",
            label: "#8e8e93",
            border: "#2c2c2e",
            recv_bg: "#26262a",
            recv_text: "#ffffff",
            sent_bg: "#0a84ff",
            sent_bg2: None,
            sent_text: "#ffffff",
            accent: "#30d158",
            meta_recv: "#8e8e93",
            meta_sent: "#cfe5ff",
            input_bg: "#1c1c1e",
            wallpaper: "#111111",
        },
        (Imessage, false) => Palette {
            bg: "#ffffff",
            header_bg: "#f6f6f6",
            header_text: "#000000",
            header_sub: "#8e8e93",
            label: "#8e8e93",
            border: "#d8d8dc",
            recv_bg: "#e9e9eb",
            recv_text: "#000000",
            sent_bg: "#007aff",
            sent_bg2: None,
            sent_text: "#ffffff",
            accent: "#34c759",
            meta_recv: "#8e8e93",
            meta_sent: "#d6e8ff",
            input_bg: "#ffffff",
            wallpaper: "#f2f2f2",
        },
        (Instagram, true) => Palette {
            bg: "#000000",
            header_bg: "#000000",
            header_text: "#f5f5f5",
            header_sub: "#a8a8a8",
            label: "#a8a8a8",
            border: "#262626",
            recv_bg: "#262626",
            recv_text: "#f5f5f5",
            sent_bg: "#7638fa",
            sent_bg2: Some("#ff0069"),
            sent_text: "#ffffff",
            accent: "#00c853",
            meta_recv: "#a8a8a8",
            meta_sent: "#ffe0ee",
            input_bg: "#000000",
            wallpaper: "#111111",
        },
        (Instagram, false) => Palette {
            bg: "#ffffff",
            header_bg: "#ffffff",
            header_text: "#000000",
            header_sub: "#737373",
            label: "#737373",
            border: "#dbdbdb",
            recv_bg: "#efefef",
            recv_text: "#000000",
            sent_bg: "#7638fa",
            sent_bg2: Some("#ff0069"),
            sent_text: "#ffffff",
            accent: "#00c853",
            meta_recv: "#737373",
            meta_sent: "#ffe0ee",
            input_bg: "#ffffff",
            wallpaper: "#f5f5f5",
        },
        (Telegram, true) => Palette {
            bg: "#0e1621",
            header_bg: "#17212b",
            header_text: "#ffffff",
            header_sub: "#6ab3f3",
            label: "#6d7f8f",
            border: "#101921",
            recv_bg: "#182533",
            recv_text: "#ffffff",
            sent_bg: "#2b5278",
            sent_bg2: None,
            sent_text: "#ffffff",
            accent: "#6ab3f3",
            meta_recv: "#6d7f8f",
            meta_sent: "#7da8d3",
            input_bg: "#17212b",
            wallpaper: "#121d29",
        },
        (Telegram, false) => Palette {
            bg: "#dfe9f0",
            header_bg: "#ffffff",
            header_text: "#000000",
            header_sub: "#8a8a8a",
            label: "#8a8a8a",
            border: "#d3dbe0",
            recv_bg: "#ffffff",
            recv_text: "#000000",
            sent_bg: "#effdde",
            sent_bg2: None,
            sent_text: "#000000",
            accent: "#3390ec",
            meta_recv: "#8a8a8a",
            meta_sent: "#5da25a",
            input_bg: "#ffffff",
            wallpaper: "#d2dee8",
        },
        (Messenger, true) => Palette {
            bg: "#18191a",
            header_bg: "#242526",
            header_text: "#e4e6eb",
            header_sub: "#b0b3b8",
            label: "#b0b3b8",
            border: "#3e4042",
            recv_bg: "#3a3b3c",
            recv_text: "#e4e6eb",
            sent_bg: "#0084ff",
            sent_bg2: Some("#a033ff"),
            sent_text: "#ffffff",
            accent: "#31a24c",
            meta_recv: "#b0b3b8",
            meta_sent: "#dbe9ff",
            input_bg: "#3a3b3c",
            wallpaper: "#202122",
        },
        (Messenger, false) => Palette {
            bg: "#ffffff",
            header_bg: "#ffffff",
            header_text: "#050505",
            header_sub: "#65676b",
            label: "#65676b",
            border: "#ced0d4",
            recv_bg: "#e4e6eb",
            recv_text: "#050505",
            sent_bg: "#0084ff",
            sent_bg2: Some("#a033ff"),
            sent_text: "#ffffff",
            accent: "#31a24c",
            meta_recv: "#65676b",
            meta_sent: "#dbe9ff",
            input_bg: "#f0f2f5",
            wallpaper: "#f5f6f7",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_are_found_and_every_layout_has_both_native_looks() {
        assert_eq!(ChatTheme::parse("Tokyo_Night").unwrap().id, "tokyo-night");
        assert!(ChatTheme::parse("nope").is_none());
        for layout in ChatLayout::ALL {
            for id in ["dark", "light"] {
                let palette = ChatTheme::parse(id).unwrap().palette(layout);
                assert!(palette.bg.starts_with('#'));
            }
        }
    }
}
