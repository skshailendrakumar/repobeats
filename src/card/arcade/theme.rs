//! Themes of the arcade card.
//!
//! The arcade card has its own list, so changing a theme here touches no other
//! card. The first entry is the default. `auto` is `light`, switching to `dark`
//! when the viewer's system asks for it.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Palette {
    pub bg: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    /// The empty cell, then five activity levels.
    pub levels: [&'static str; 6],
    /// Paddle, snake head, trolley.
    pub accent: &'static str,
    /// Ball, snake body, gantry.
    pub hero: &'static str,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArcadeTheme {
    /// Value of the `theme` parameter.
    pub id: &'static str,
    /// Name shown in a theme picker.
    pub name: &'static str,
    pub palette: Palette,
    /// Used instead of `palette` on a dark system (only `auto` has it).
    pub dark: Option<Palette>,
}

const fn palette(c: [&'static str; 11]) -> Palette {
    Palette {
        bg: c[0],
        text: c[1],
        muted: c[2],
        levels: [c[3], c[4], c[5], c[6], c[7], c[8]],
        accent: c[9],
        hero: c[10],
    }
}

const fn theme(id: &'static str, name: &'static str, palette: Palette) -> ArcadeTheme {
    ArcadeTheme {
        id,
        name,
        palette,
        dark: None,
    }
}

// bg, text, muted, empty, five levels, accent, hero
const DARK: Palette = palette([
    "#0f1012", "#f2efe8", "#77746d", "#1d1e21", "#2f4429", "#4b7a38", "#8fd694", "#ffd45c",
    "#ff8a3d", "#ff8a3d", "#ffd45c",
]);
const LIGHT: Palette = palette([
    "#ffffff", "#1f2328", "#6e7781", "#ebedf0", "#c6efc0", "#82d481", "#3fa955", "#f2b705",
    "#f26b1d", "#d9480f", "#8250df",
]);

pub static ARCADE_THEMES: [ArcadeTheme; 7] = [
    theme("dark", "Dark", DARK),
    theme("light", "Light", LIGHT),
    ArcadeTheme {
        id: "auto",
        name: "Auto",
        palette: LIGHT,
        dark: Some(DARK),
    },
    theme(
        "halloween",
        "Halloween",
        palette([
            "#14101a", "#fbeedb", "#8d7f99", "#241d2e", "#4a2a12", "#8a4b0f", "#d9730d", "#ff9f1c",
            "#ffe066", "#b76cfd", "#7ae582",
        ]),
    ),
    theme(
        "ocean",
        "Ocean",
        palette([
            "#08141f", "#e3f4ff", "#6d8ba3", "#112436", "#0f3d5c", "#146c94", "#19a7ce", "#6fe0e6",
            "#e8fbff", "#ffb454", "#ff6b81",
        ]),
    ),
    theme(
        "neon",
        "Neon",
        palette([
            "#0b0715", "#f5eeff", "#7d6f99", "#1a1229", "#3b1d6e", "#7b2ff7", "#c21dd9", "#ff3caa",
            "#2ef2ff", "#2ef2ff", "#f9f871",
        ]),
    ),
    theme(
        "dracula",
        "Dracula",
        palette([
            "#282a36", "#f8f8f2", "#8b92b5", "#343746", "#44475a", "#6272a4", "#bd93f9", "#ff79c6",
            "#f1fa8c", "#50fa7b", "#ffb86c",
        ]),
    ),
];

impl ArcadeTheme {
    pub fn default_theme() -> &'static Self {
        &ARCADE_THEMES[0]
    }

    /// The swatch colors of a theme picker, named like the other cards.
    pub fn colors(&self) -> [(&'static str, &'static str); 4] {
        [
            ("bg", self.palette.bg),
            ("title", self.palette.text),
            ("accent", self.palette.accent),
            ("text", self.palette.muted),
        ]
    }

    pub(super) fn css(&self) -> String {
        let vars = |p: &Palette| {
            let mut s = format!(
                "--bg:{};--text:{};--muted:{};--accent:{};--hero:{};",
                p.bg, p.text, p.muted, p.accent, p.hero
            );
            for (i, color) in p.levels.iter().enumerate() {
                s.push_str(&format!("--l{i}:{color};"));
            }
            s
        };
        let mut s = format!("svg{{{}}}", vars(&self.palette));
        if let Some(dark) = &self.dark {
            s.push_str(&format!(
                "@media (prefers-color-scheme:dark){{svg{{{}}}}}",
                vars(dark)
            ));
        }
        for i in 0..6 {
            s.push_str(&format!(".l{i}{{fill:var(--l{i})}}"));
        }
        s.push_str(".bg{fill:var(--bg)}.t{fill:var(--text)}.m{fill:var(--muted)}.a{fill:var(--accent)}.h{fill:var(--hero)}");
        s.push_str(".rail{stroke:var(--muted);fill:none}text{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:13px}");
        s.push_str(".title{font-family:system-ui,-apple-system,'Segoe UI',sans-serif;font-size:22px;font-weight:700}");
        // SMIL ignores the motion setting, CSS overrides it: show the finished calendar.
        s.push_str(
            "@media (prefers-reduced-motion:reduce){.blk{opacity:1!important}.actor{display:none}}",
        );
        s
    }
}

pub fn find_theme(id: &str) -> Option<&'static ArcadeTheme> {
    ARCADE_THEMES
        .iter()
        .find(|theme| theme.id.eq_ignore_ascii_case(id.trim()))
}

pub(super) fn theme_ids() -> String {
    ARCADE_THEMES.map(|theme| theme.id).join(", ")
}
