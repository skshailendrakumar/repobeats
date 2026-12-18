//! The look of the chat app the card imitates: header, bubble shape, tails,
//! timestamps, input bar. A layout has colors of its own (`theme=dark` and
//! `theme=light` use them); the other themes recolor any layout.

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChatLayout {
    /// The repobeats look: orange sent bubbles, tails at the bottom, a mono status line.
    #[default]
    Default,
    Whatsapp,
    Imessage,
    Instagram,
    Telegram,
    Messenger,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeaderKind {
    /// Avatar and name on the left.
    Left,
    /// Avatar above the name, in the middle (iMessage).
    Centered,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Tail {
    None,
    Bottom,
    Top,
}

/// Measurements and switches of a layout. Sizes are in pixels.
#[derive(Debug)]
pub struct LayoutSpec {
    pub header: HeaderKind,
    pub header_height: f64,
    pub avatar: f64,
    pub font: f64,
    pub line_height: f64,
    pub recv_weight: u16,
    pub sent_weight: u16,
    pub radius: f64,
    pub pad_x: f64,
    pub pad_y: f64,
    /// Space above the first message and under the last one.
    pub pad_top: f64,
    pub pad_bottom: f64,
    /// Space between two messages of different senders, and of the same one.
    pub gap: f64,
    pub gap_same: f64,
    pub tail: Tail,
    /// Largest share of the card width a bubble may take.
    pub max_share: f64,
    /// A time (and for the sender, ticks) inside the bubble.
    pub time_in_bubble: bool,
    pub ticks: bool,
    /// A small avatar beside each received message.
    pub avatar_in_chat: bool,
    pub mono_status: bool,
    /// A dotted wallpaper behind the messages.
    pub wallpaper: bool,
    pub back_arrow: bool,
    pub input_default: bool,
}

const DEFAULT: LayoutSpec = LayoutSpec {
    header: HeaderKind::Left,
    header_height: 78.0,
    avatar: 44.0,
    font: 17.0,
    line_height: 22.0,
    recv_weight: 700,
    sent_weight: 700,
    radius: 20.0,
    pad_x: 18.0,
    pad_y: 11.0,
    pad_top: 34.0,
    pad_bottom: 16.0,
    gap: 14.0,
    gap_same: 8.0,
    tail: Tail::Bottom,
    max_share: 0.5,
    time_in_bubble: false,
    ticks: false,
    avatar_in_chat: false,
    mono_status: true,
    wallpaper: false,
    back_arrow: false,
    input_default: false,
};

const WHATSAPP: LayoutSpec = LayoutSpec {
    header: HeaderKind::Left,
    header_height: 70.0,
    avatar: 42.0,
    font: 16.0,
    line_height: 21.0,
    recv_weight: 400,
    sent_weight: 400,
    radius: 10.0,
    pad_x: 12.0,
    pad_y: 8.0,
    pad_top: 24.0,
    pad_bottom: 24.0,
    gap: 12.0,
    gap_same: 5.0,
    tail: Tail::Top,
    max_share: 0.68,
    time_in_bubble: true,
    ticks: true,
    avatar_in_chat: false,
    mono_status: false,
    wallpaper: true,
    back_arrow: true,
    input_default: true,
};

const IMESSAGE: LayoutSpec = LayoutSpec {
    header: HeaderKind::Centered,
    header_height: 104.0,
    avatar: 52.0,
    font: 17.0,
    line_height: 22.0,
    recv_weight: 400,
    sent_weight: 400,
    radius: 19.0,
    pad_x: 14.0,
    pad_y: 8.0,
    pad_top: 24.0,
    pad_bottom: 24.0,
    gap: 14.0,
    gap_same: 4.0,
    tail: Tail::Bottom,
    max_share: 0.70,
    time_in_bubble: false,
    ticks: false,
    avatar_in_chat: false,
    mono_status: false,
    wallpaper: false,
    back_arrow: true,
    input_default: true,
};

const INSTAGRAM: LayoutSpec = LayoutSpec {
    header: HeaderKind::Left,
    header_height: 72.0,
    avatar: 42.0,
    font: 16.0,
    line_height: 21.0,
    recv_weight: 400,
    sent_weight: 400,
    radius: 22.0,
    pad_x: 16.0,
    pad_y: 10.0,
    pad_top: 24.0,
    pad_bottom: 24.0,
    gap: 14.0,
    gap_same: 4.0,
    tail: Tail::None,
    max_share: 0.66,
    time_in_bubble: false,
    ticks: false,
    avatar_in_chat: true,
    mono_status: false,
    wallpaper: false,
    back_arrow: true,
    input_default: true,
};

const TELEGRAM: LayoutSpec = LayoutSpec {
    header: HeaderKind::Left,
    header_height: 68.0,
    avatar: 42.0,
    font: 16.0,
    line_height: 21.0,
    recv_weight: 400,
    sent_weight: 400,
    radius: 14.0,
    pad_x: 12.0,
    pad_y: 8.0,
    pad_top: 24.0,
    pad_bottom: 24.0,
    gap: 12.0,
    gap_same: 5.0,
    tail: Tail::Bottom,
    max_share: 0.68,
    time_in_bubble: true,
    ticks: true,
    avatar_in_chat: false,
    mono_status: false,
    wallpaper: false,
    back_arrow: true,
    input_default: true,
};

const MESSENGER: LayoutSpec = LayoutSpec {
    header: HeaderKind::Left,
    header_height: 72.0,
    avatar: 42.0,
    font: 16.0,
    line_height: 21.0,
    recv_weight: 400,
    sent_weight: 400,
    radius: 19.0,
    pad_x: 14.0,
    pad_y: 9.0,
    pad_top: 24.0,
    pad_bottom: 24.0,
    gap: 14.0,
    gap_same: 4.0,
    tail: Tail::None,
    max_share: 0.66,
    time_in_bubble: false,
    ticks: false,
    avatar_in_chat: true,
    mono_status: false,
    wallpaper: false,
    back_arrow: true,
    input_default: true,
};

impl ChatLayout {
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Whatsapp,
        Self::Imessage,
        Self::Instagram,
        Self::Telegram,
        Self::Messenger,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Whatsapp => "whatsapp",
            Self::Imessage => "imessage",
            Self::Instagram => "instagram",
            Self::Telegram => "telegram",
            Self::Messenger => "messenger",
        }
    }

    pub fn spec(self) -> &'static LayoutSpec {
        match self {
            Self::Default => &DEFAULT,
            Self::Whatsapp => &WHATSAPP,
            Self::Imessage => &IMESSAGE,
            Self::Instagram => &INSTAGRAM,
            Self::Telegram => &TELEGRAM,
            Self::Messenger => &MESSENGER,
        }
    }

    /// Reads `layout=`. Case, `_` and a few common names are forgiven.
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().replace('_', "-").as_str() {
            "default" | "repobeats" => Some(Self::Default),
            "whatsapp" | "wa" => Some(Self::Whatsapp),
            "imessage" | "ios" | "messages" | "sms" => Some(Self::Imessage),
            "instagram" | "ig" | "insta" => Some(Self::Instagram),
            "telegram" | "tg" => Some(Self::Telegram),
            "messenger" | "facebook" | "fb" => Some(Self::Messenger),
            _ => None,
        }
    }

    pub fn id_list() -> String {
        Self::ALL.map(Self::id).join(", ")
    }
}
