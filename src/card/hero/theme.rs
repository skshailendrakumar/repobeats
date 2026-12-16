//! Themes of the hero card.
//!
//! The hero card has its own list. `theme=` on the card reads it, so adding,
//! changing or removing a theme here touches no other card. The first entry is
//! the default.
//!
//! The portrait is drawn with three colors derived from `accent`: a shadow
//! (the darkest cells), the accent itself and a highlight (the brightest
//! cells). The cells of the portrait follow the lightness of the real image
//! between them, so the face keeps its shape.

use crate::card::Rgb;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeroTheme {
    /// Value of the `theme` parameter.
    pub id: &'static str,
    /// Name shown in the theme picker.
    pub name: &'static str,
    /// Fill of the card.
    pub panel: Rgb,
    pub border: Rgb,
    /// Dots that are not lit, and the background of the portrait.
    pub dot_off: Rgb,
    /// Lit dots of the name, and the portrait's middle tone.
    pub accent: Rgb,
    /// Description.
    pub text: Rgb,
    /// City.
    pub muted: Rgb,
}

impl HeroTheme {
    pub fn default_theme() -> &'static Self {
        &HERO_THEMES[0]
    }

    /// The same theme with another accent color.
    pub fn with_accent(self, accent: Rgb) -> Self {
        Self { accent, ..self }
    }

    /// The darkest tone of the portrait.
    pub fn shadow(&self) -> Rgb {
        Rgb(0, 0, 0).mix(self.accent, 0.3)
    }

    /// The brightest tone of the portrait.
    pub fn highlight(&self) -> Rgb {
        self.accent.lighten(0.45)
    }

    /// The color of a portrait cell whose lightness in the image is `light`
    /// (0.0 darkest, 1.0 brightest): shadow, then accent, then highlight.
    pub fn tone(&self, light: f64) -> Rgb {
        let light = light.clamp(0.0, 1.0);
        if light < 0.55 {
            self.shadow().mix(self.accent, light / 0.55)
        } else {
            self.accent.mix(self.highlight(), (light - 0.55) / 0.45)
        }
    }

    /// The swatch colors of the theme picker, named like the other cards.
    pub fn colors(&self) -> [(&'static str, String); 7] {
        [
            ("bg_color", self.panel.to_string()),
            ("border_color", self.border.to_string()),
            ("title_color", self.accent.to_string()),
            ("color", self.text.to_string()),
            ("line", self.accent.to_string()),
            ("point", self.accent.to_string()),
            ("area_color", self.dot_off.to_string()),
        ]
    }
}

pub const HERO_THEMES: &[HeroTheme] = &[
    HeroTheme {
        id: "ember",
        name: "Ember",
        panel: Rgb(0x13, 0x08, 0x08),
        border: Rgb(0x3b, 0x15, 0x15),
        dot_off: Rgb(0x26, 0x0d, 0x0e),
        accent: Rgb(0xe5, 0x24, 0x2b),
        text: Rgb(0xf5, 0xea, 0xea),
        muted: Rgb(0x9c, 0x8a, 0x8a),
    },
    HeroTheme {
        id: "matrix",
        name: "Matrix",
        panel: Rgb(0x07, 0x10, 0x09),
        border: Rgb(0x14, 0x3a, 0x1d),
        dot_off: Rgb(0x0d, 0x24, 0x12),
        accent: Rgb(0x22, 0xc5, 0x5e),
        text: Rgb(0xe8, 0xf5, 0xec),
        muted: Rgb(0x86, 0x9c, 0x8e),
    },
    HeroTheme {
        id: "ice",
        name: "Ice",
        panel: Rgb(0x06, 0x0d, 0x14),
        border: Rgb(0x15, 0x2f, 0x45),
        dot_off: Rgb(0x0c, 0x1c, 0x2b),
        accent: Rgb(0x38, 0xbd, 0xf8),
        text: Rgb(0xea, 0xf4, 0xfb),
        muted: Rgb(0x88, 0x9b, 0xab),
    },
    HeroTheme {
        id: "violet",
        name: "Violet",
        panel: Rgb(0x0e, 0x08, 0x14),
        border: Rgb(0x2f, 0x1a, 0x45),
        dot_off: Rgb(0x1c, 0x0f, 0x2a),
        accent: Rgb(0xa8, 0x55, 0xf7),
        text: Rgb(0xf3, 0xec, 0xfb),
        muted: Rgb(0x9a, 0x8b, 0xab),
    },
    HeroTheme {
        id: "mono",
        name: "Mono",
        panel: Rgb(0x0d, 0x0d, 0x0d),
        border: Rgb(0x2e, 0x2e, 0x2e),
        dot_off: Rgb(0x1b, 0x1b, 0x1b),
        accent: Rgb(0xe6, 0xe6, 0xe6),
        text: Rgb(0xf5, 0xf5, 0xf5),
        muted: Rgb(0x8f, 0x8f, 0x8f),
    },
];

/// The theme with this id, with no case folding.
pub fn find_theme(id: &str) -> Option<&'static HeroTheme> {
    let id = id.trim();
    HERO_THEMES.iter().find(|theme| theme.id == id)
}

/// `ember, matrix, ...` for the error message of a bad `theme`.
pub fn theme_ids() -> String {
    HERO_THEMES
        .iter()
        .map(|theme| theme.id)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_theme_is_the_default() {
        assert_eq!(HeroTheme::default_theme().id, "ember");
        assert_eq!(find_theme(" matrix ").map(|theme| theme.id), Some("matrix"));
        assert_eq!(find_theme("Ember"), None);
        assert!(theme_ids().starts_with("ember, matrix"));
    }

    #[test]
    fn the_tone_grows_from_shadow_to_highlight() {
        let theme = HeroTheme::default_theme();
        assert_eq!(theme.tone(0.0), theme.shadow());
        assert_eq!(theme.tone(1.0), theme.highlight());
        assert_eq!(theme.tone(0.55), theme.accent);
        assert!(theme.tone(0.2).luminance() < theme.tone(0.8).luminance());
    }
}
