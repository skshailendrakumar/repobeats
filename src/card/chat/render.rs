//! The SVG of the chat card.
//!
//! An SVG has no text layout, so the card measures text itself: widths come
//! from Helvetica's metrics (the system fonts it uses are close to them), with
//! a small safety margin, and a bubble is as wide as its longest line.

use std::fmt::Write as _;

use super::{
    data::{ChatData, ChatMessage, default_messages},
    layout::{ChatLayout, HeaderKind, LayoutSpec, Tail},
    options::{AvatarSource, ChatOptions},
    theme::Palette,
};
use crate::card::CardOptions;

const SANS: &str = "-apple-system,BlinkMacSystemFont,'Segoe UI',Roboto,Helvetica,Arial,sans-serif,'Apple Color Emoji','Segoe UI Emoji'";
const MONO: &str =
    "ui-monospace,SFMono-Regular,'SF Mono',Menlo,Consolas,'Liberation Mono',monospace";
/// Texts are measured this much wider than the metrics say.
const SAFETY: f64 = 1.05;
const INPUT_HEIGHT: f64 = 60.0;
const SMALL_AVATAR: f64 = 30.0;
const META_SIZE: f64 = 11.0;
const META_ROW: f64 = 15.0;

/// Helvetica advance widths of ASCII 32 to 126, in thousandths of an em.
const HELVETICA: [u16; 95] = [
    278, 278, 355, 556, 556, 889, 667, 191, 333, 333, 389, 584, 278, 333, 278,
    278, // ␠ to /
    556, 556, 556, 556, 556, 556, 556, 556, 556, 556, // 0-9
    278, 278, 584, 584, 584, 556, 1015, // : to @
    667, 667, 722, 722, 667, 611, 778, 722, 278, 500, 667, 556, 833, 722, 778, 667, 778, 722, 667,
    611, 722, 667, 944, 667, 667, 611, // A-Z
    278, 278, 278, 469, 556, 333, // [ to `
    556, 556, 500, 556, 556, 278, 556, 556, 222, 222, 500, 222, 833, 556, 556, 556, 556, 333, 500,
    278, 556, 500, 722, 500, 500, 500, // a-z
    334, 260, 334, 584, // { to ~
];

fn is_wide(c: char) -> bool {
    matches!(c as u32,
        0x1100..=0x11FF | 0x2E80..=0x303E | 0x3041..=0x33FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF
        | 0xA960..=0xA97F | 0xAC00..=0xD7FF | 0xF900..=0xFAFF | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6 | 0x1F300..=0x1FAFF | 0x20000..=0x3FFFF)
}

/// The advance of `c` in ems.
fn em(c: char) -> f64 {
    match c {
        ' '..='~' => f64::from(HELVETICA[c as usize - 32]) / 1000.0,
        '\u{a0}' => 0.278,
        '·' | '•' => 0.35,
        '—' => 1.0,
        '–' => 0.556,
        '…' => 1.0,
        '‘' | '’' => 0.222,
        '“' | '”' => 0.333,
        '\u{200b}'..='\u{200f}' | '\u{2066}'..='\u{2069}' | '\u{fe0f}' => 0.0,
        '\u{300}'..='\u{36f}' => 0.0,
        c if is_wide(c) => 1.0,
        '\u{c0}'..='\u{24f}' => 0.57,
        '\u{400}'..='\u{4ff}' => 0.62,
        '\u{600}'..='\u{6ff}' => 0.55,
        '\u{900}'..='\u{dff}' => 0.6,
        _ => 0.6,
    }
}

fn text_width(text: &str, size: f64, weight: u16) -> f64 {
    let bold = if weight >= 600 { 1.07 } else { 1.0 };
    text.chars().map(em).sum::<f64>() * size * bold * SAFETY
}

/// Breaks `text` into lines no wider than `max`. Words break at spaces, CJK
/// text between any two characters, and a word longer than a line anywhere.
fn wrap(text: &str, max: f64, size: f64, weight: u16) -> Vec<String> {
    let width = |s: &str| text_width(s, size, weight);
    let space = width(" ");
    // (atom, a space goes before it)
    let mut atoms: Vec<(String, bool)> = Vec::new();
    for word in text.split_whitespace() {
        let mut first = true;
        let mut current = String::new();
        for c in word.chars() {
            if is_wide(c) {
                if !current.is_empty() {
                    atoms.push((std::mem::take(&mut current), first));
                    first = false;
                }
                atoms.push((c.to_string(), first));
                first = false;
            } else {
                current.push(c);
            }
        }
        if !current.is_empty() {
            atoms.push((current, first));
        }
    }
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut line_width = 0.0;
    for (atom, spaced) in atoms {
        let mut atom = atom;
        loop {
            let atom_width = width(&atom);
            if atom_width > max {
                // One atom wider than a whole line: cut it where it fits.
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    line_width = 0.0;
                }
                let mut head = String::new();
                let mut rest = atom.chars().peekable();
                while let Some(&c) = rest.peek() {
                    if !head.is_empty()
                        && width(&head) + text_width(&c.to_string(), size, weight) > max
                    {
                        break;
                    }
                    head.push(c);
                    rest.next();
                }
                lines.push(head);
                atom = rest.collect();
                if atom.is_empty() {
                    break;
                }
                continue;
            }
            let gap = if line.is_empty() || !spaced {
                0.0
            } else {
                space
            };
            if line.is_empty() || line_width + gap + atom_width <= max {
                if gap > 0.0 {
                    line.push(' ');
                }
                line.push_str(&atom);
                line_width += gap + atom_width;
                break;
            }
            lines.push(std::mem::take(&mut line));
            line_width = 0.0;
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn n(value: f64) -> String {
    let text = format!("{value:.2}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" {
        "0".to_owned()
    } else {
        text.to_owned()
    }
}

fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// The palette with the colors of `options.colors` laid over it.
struct Colors {
    bg: String,
    header_bg: String,
    header_text: String,
    header_sub: String,
    label: String,
    border: String,
    recv_bg: String,
    recv_text: String,
    sent_bg: String,
    sent_bg2: Option<String>,
    sent_text: String,
    accent: String,
    meta_recv: String,
    meta_sent: String,
    input_bg: String,
    wallpaper: String,
}

impl Colors {
    fn new(palette: &Palette, options: &ChatOptions) -> Self {
        let over = &options.colors;
        let pick = |custom: &Option<String>, theme: &str| {
            custom.clone().unwrap_or_else(|| theme.to_owned())
        };
        Self {
            bg: pick(&over.bg, palette.bg),
            header_bg: pick(&over.header, palette.header_bg),
            header_text: pick(&over.text, palette.header_text),
            header_sub: pick(&over.accent, palette.header_sub),
            label: palette.label.to_owned(),
            border: palette.border.to_owned(),
            recv_bg: pick(&over.recv, palette.recv_bg),
            recv_text: pick(&over.text, palette.recv_text),
            sent_bg: pick(&over.sent, palette.sent_bg),
            sent_bg2: if over.sent.is_some() {
                None
            } else {
                palette.sent_bg2.map(str::to_owned)
            },
            sent_text: pick(&over.sent_text, palette.sent_text),
            accent: pick(&over.accent, palette.accent),
            meta_recv: palette.meta_recv.to_owned(),
            meta_sent: palette.meta_sent.to_owned(),
            input_bg: pick(&over.recv, palette.input_bg),
            wallpaper: palette.wallpaper.to_owned(),
        }
    }
}

/// Mirrors x for right-to-left languages.
struct Ctx {
    width: f64,
    rtl: bool,
}

impl Ctx {
    /// A point on the reading-start side (left in English), mirrored for RTL.
    fn x(&self, x: f64) -> f64 {
        if self.rtl { self.width - x } else { x }
    }
    /// The left edge of an item `w` wide whose start-side edge is at `x`.
    fn left(&self, x: f64, w: f64) -> f64 {
        if self.rtl { self.width - x - w } else { x }
    }
    /// `text-anchor` for text at the reading-start side. In SVG `start` and
    /// `end` follow `direction`, so with `direction="rtl"` (see [`Ctx::dir`])
    /// `start` is already the right edge: no flip is needed.
    fn anchor(&self) -> &'static str {
        "start"
    }
    fn anchor_end(&self) -> &'static str {
        "end"
    }
    fn dir(&self) -> &'static str {
        if self.rtl { " direction=\"rtl\"" } else { "" }
    }
}

struct Placed {
    from_me: bool,
    lines: Vec<String>,
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    meta_row: bool,
    tail: bool,
    time: String,
}

fn initials(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    if letters.is_empty() {
        "?".to_owned()
    } else {
        letters
    }
}

/// A bubble outline with its own radius for each corner (top-left, top-right,
/// bottom-right, bottom-left).
fn bubble_path(x: f64, y: f64, w: f64, h: f64, r: [f64; 4]) -> String {
    let [tl, tr, br, bl] = r;
    format!(
        "M{},{}H{}A{},{} 0 0 1 {},{}V{}A{},{} 0 0 1 {},{}H{}A{},{} 0 0 1 {},{}V{}A{},{} 0 0 1 {},{}Z",
        n(x + tl),
        n(y),
        n(x + w - tr),
        n(tr),
        n(tr),
        n(x + w),
        n(y + tr),
        n(y + h - br),
        n(br),
        n(br),
        n(x + w - br),
        n(y + h),
        n(x + bl),
        n(bl),
        n(bl),
        n(x),
        n(y + h - bl),
        n(y + tl),
        n(tl),
        n(tl),
        n(x + tl),
        n(y),
    )
}

/// The little flick of a bubble at its corner `(cx, cy)`. `dx` is +1 for a
/// right-hand corner and -1 for a left-hand one, `dy` +1 at the bottom and -1
/// at the top.
fn tail_path(cx: f64, cy: f64, dx: f64, dy: f64) -> String {
    let p = |ax: f64, ay: f64| format!("{},{}", n(cx + ax * dx), n(cy + ay * dy));
    format!(
        "M{} C{} {} {} C{} {} {}Z",
        p(-12.0, -12.0),
        p(-2.0, -4.0),
        p(1.0, -1.0),
        p(6.0, 0.5),
        p(-4.0, 1.5),
        p(-9.0, 0.0),
        p(-14.0, 0.0),
    )
}

fn clock(time: (u32, u32), minutes: usize) -> String {
    let total = (time.0 * 60 + time.1 + u32::try_from(minutes).unwrap_or(0)) % (24 * 60);
    format!("{:02}:{:02}", total / 60, total % 60)
}

/// Seconds one pass of the looping conversation takes: every message gets a
/// typing bubble and then pops in, all of them stay, then the card fades and
/// starts again.
const TYPING: f64 = 1.0;
const STEP: f64 = 1.9;
const LEAD: f64 = 0.4;
const HOLD: f64 = 3.5;
const FADE: f64 = 0.6;

fn loop_seconds(count: usize) -> f64 {
    LEAD + count as f64 * STEP + HOLD + FADE
}

/// Keyframes `rbc-t{i}` (typing bubble) and `rbc-m{i}` (message) for the
/// looping conversation.
fn loop_keyframes(count: usize) -> String {
    let total = loop_seconds(count);
    let pct = |t: f64| format!("{:.2}", t / total * 100.0);
    let hold_end = total - FADE;
    let mut css = String::new();
    for i in 0..count {
        let start = LEAD + i as f64 * STEP;
        let shown = start + TYPING;
        let _ = write!(
            css,
            "@keyframes rbc-t{i}{{0%,{a}%{{opacity:0}}{b}%,{c}%{{opacity:1}}{d}%,100%{{opacity:0}}}}\
             @keyframes rbc-m{i}{{0%,{d}%{{opacity:0;transform:scale(.6) translateY(10px);animation-timing-function:cubic-bezier(.34,1.56,.64,1)}}\
             {e}%,{f}%{{opacity:1;transform:none}}{g}%,100%{{opacity:0;transform:none}}}}",
            a = pct(start),
            b = pct(start + 0.2),
            c = pct(shown - 0.1),
            d = pct(shown),
            e = pct(shown + 0.5),
            f = pct(hold_end),
            g = pct(total - 0.05),
        );
    }
    css
}

/// Draws the chat card of `data`.
pub fn render_chat(data: &ChatData, card: CardOptions, options: &ChatOptions) -> String {
    let layout = options.layout;
    let spec: &LayoutSpec = layout.spec();
    let colors = Colors::new(&options.theme.palette(layout), options);
    let width = f64::from(options.width.unwrap_or_else(|| card.size.dimensions().0));
    let ctx = Ctx {
        width,
        rtl: options.locale.rtl,
    };
    let animate = card.animate;

    let messages: Vec<ChatMessage> = if options.messages.is_empty() {
        default_messages(data, options.locale)
    } else {
        options.messages.clone()
    };
    let name = options.name.clone().unwrap_or_else(|| data.name.clone());
    let status = options
        .status
        .clone()
        .unwrap_or_else(|| options.locale.online.to_owned());
    let label = options.label.clone().unwrap_or_else(|| {
        if layout == ChatLayout::Default {
            options.locale.label.to_owned()
        } else {
            String::new()
        }
    });
    let show_time = options.show_time.unwrap_or(spec.time_in_bubble);
    let show_input = options.show_input.unwrap_or(spec.input_default);
    let avatar_href = match (&options.avatar, &data.avatar) {
        (AvatarSource::Hidden, _) => None,
        (_, Some(avatar)) => Some(avatar.href()),
        _ => None,
    };

    let margin = (width * 0.03).clamp(14.0, 40.0);
    let side_avatar = if spec.avatar_in_chat {
        SMALL_AVATAR + 8.0
    } else {
        0.0
    };

    // Where every message goes.
    let room = width - 2.0 * margin - side_avatar;
    let max_bubble = (width * spec.max_share)
        .max(360.0_f64.min(width * 0.8))
        .min(room);
    let max_text = max_bubble - 2.0 * spec.pad_x;
    let mut placed: Vec<Placed> = Vec::new();
    let mut y = spec.header_height + spec.pad_top;
    for (index, message) in messages.iter().enumerate() {
        let weight = if message.from_me {
            spec.sent_weight
        } else {
            spec.recv_weight
        };
        let lines = wrap(&message.text, max_text, spec.font, weight);
        let text_w = lines
            .iter()
            .map(|l| text_width(l, spec.font, weight))
            .fold(0.0, f64::max);
        let time = clock(options.time, index);
        let mut inner_w = text_w;
        let mut meta_row = false;
        let mut extra_h = 0.0;
        if show_time {
            let ticks = if message.from_me && spec.ticks {
                20.0
            } else {
                0.0
            };
            let meta_w = text_width(&time, META_SIZE, 400) + ticks + 8.0;
            let last_w = lines
                .last()
                .map_or(0.0, |l| text_width(l, spec.font, weight));
            if last_w + meta_w + 6.0 > max_text {
                meta_row = true;
                extra_h = META_ROW - 2.0;
                inner_w = inner_w.max(meta_w);
            } else {
                inner_w = inner_w.max(last_w + meta_w + 6.0);
            }
        }
        let w = inner_w + 2.0 * spec.pad_x;
        let h = lines.len() as f64 * spec.line_height + 2.0 * spec.pad_y + extra_h;
        let x = match (message.from_me, ctx.rtl) {
            (true, false) => width - margin - w,
            (false, false) => margin + side_avatar,
            (true, true) => margin,
            (false, true) => width - margin - side_avatar - w,
        };
        let previous = index.checked_sub(1).map(|i| messages[i].from_me);
        let next = messages.get(index + 1).map(|m| m.from_me);
        if let Some(previous) = previous {
            y += if previous == message.from_me {
                spec.gap_same
            } else {
                spec.gap
            };
        }
        let tail = match spec.tail {
            Tail::None => false,
            Tail::Bottom => next != Some(message.from_me),
            Tail::Top => previous != Some(message.from_me),
        };
        placed.push(Placed {
            from_me: message.from_me,
            lines,
            x,
            y,
            w,
            h,
            meta_row,
            tail,
            time,
        });
        y += h;
    }
    let chat_bottom = y + spec.pad_bottom;
    let input_top = chat_bottom;
    let height = chat_bottom + if show_input { INPUT_HEIGHT } else { 0.0 };

    let mut svg = String::with_capacity(16 * 1024);
    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" fill=\"none\" role=\"img\" aria-labelledby=\"rbc-title rbc-desc\"{lang}>",
        w = n(width),
        h = n(height),
        lang = format_args!(" lang=\"{}\"", esc(options.locale.id)),
    );
    let _ = write!(
        svg,
        "<title id=\"rbc-title\">{}</title>",
        esc(&format!("{name} · chat"))
    );
    let desc: Vec<String> = messages
        .iter()
        .map(|m| {
            format!(
                "{}: {}",
                if m.from_me { name.as_str() } else { "…" },
                m.text
            )
        })
        .collect();
    let _ = write!(
        svg,
        "<desc id=\"rbc-desc\">{}</desc>",
        esc(&desc.join(" | "))
    );
    let _ = write!(
        svg,
        "<!-- repobeats chat card · layout: {} · theme: {} · locale: {} -->",
        layout.id(),
        options.theme.id,
        options.locale.id
    );

    // Styles.
    svg.push_str("<style>");
    if animate {
        svg.push_str(
            ".m{transform-box:fill-box}\
             .h{animation:rbc-fade .6s ease-out both}\
             @keyframes rbc-fade{from{opacity:0}}\
             .dot{transform-box:fill-box;transform-origin:center;animation:rbc-ping 2.8s ease-out 1.2s infinite}\
             @keyframes rbc-ping{0%{opacity:.6;transform:scale(1)}70%,100%{opacity:0;transform:scale(2.4)}}\
             .td{transform-box:fill-box;animation:rbc-jump .9s ease-in-out infinite}\
             @keyframes rbc-jump{50%{transform:translateY(-4px);opacity:.4}}\
             @media (prefers-reduced-motion:reduce){*{animation:none!important}.t{display:none}}",
        );
        svg.push_str(&loop_keyframes(placed.len()));
    }
    svg.push_str("</style>");

    // Definitions: card clip, avatar, wallpaper and the sent gradient.
    let radius = options.border_radius;
    svg.push_str("<defs>");
    let _ = write!(
        svg,
        "<clipPath id=\"rbc-card\"><rect width=\"{}\" height=\"{}\" rx=\"{}\"/></clipPath>",
        n(width),
        n(height),
        n(radius)
    );
    svg.push_str("<clipPath id=\"rbc-clip\" clipPathUnits=\"objectBoundingBox\"><circle cx=\".5\" cy=\".5\" r=\".5\"/></clipPath>");
    match &avatar_href {
        Some(href) => {
            let _ = write!(
                svg,
                "<g id=\"rbc-avatar\"><image href=\"{href}\" width=\"1\" height=\"1\" preserveAspectRatio=\"xMidYMid slice\" clip-path=\"url(#rbc-clip)\"/></g>"
            );
        }
        None => {
            let _ = write!(
                svg,
                "<g id=\"rbc-avatar\"><circle cx=\".5\" cy=\".5\" r=\".5\" fill=\"{}\"/><text x=\".5\" y=\".5\" dy=\".14\" text-anchor=\"middle\" font-family=\"{SANS}\" font-size=\".38\" font-weight=\"700\" fill=\"{}\">{}</text></g>",
                esc(&colors.sent_bg),
                esc(&colors.sent_text),
                esc(&initials(&name))
            );
        }
    }
    if let Some(end) = &colors.sent_bg2 {
        let _ = write!(
            svg,
            "<linearGradient id=\"rbc-sent\" gradientUnits=\"userSpaceOnUse\" x1=\"0\" y1=\"{}\" x2=\"0\" y2=\"{}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient>",
            n(spec.header_height),
            n(chat_bottom),
            esc(&colors.sent_bg),
            esc(end)
        );
    }
    if spec.wallpaper {
        let _ = write!(
            svg,
            "<pattern id=\"rbc-wall\" width=\"26\" height=\"26\" patternUnits=\"userSpaceOnUse\"><circle cx=\"4\" cy=\"4\" r=\"1.3\" fill=\"{0}\"/><circle cx=\"17\" cy=\"17\" r=\"1.3\" fill=\"{0}\"/></pattern>",
            esc(&colors.wallpaper)
        );
    }
    svg.push_str("</defs>");
    let sent_fill = if colors.sent_bg2.is_some() {
        "url(#rbc-sent)".to_owned()
    } else {
        esc(&colors.sent_bg)
    };

    let _ = write!(svg, "<g clip-path=\"url(#rbc-card)\">");
    let _ = write!(
        svg,
        "<rect width=\"{}\" height=\"{}\" fill=\"{}\"/>",
        n(width),
        n(height),
        esc(&colors.bg)
    );
    if spec.wallpaper {
        let _ = write!(
            svg,
            "<rect y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#rbc-wall)\"/>",
            n(spec.header_height),
            n(width),
            n(chat_bottom - spec.header_height)
        );
    }

    // Header.
    header(
        &mut svg, &ctx, spec, layout, &colors, &name, &status, &label, margin, animate,
    );

    // Messages.
    for (index, p) in placed.iter().enumerate() {
        let on_right = p.from_me != ctx.rtl;
        let (fill, text_color, meta_color, weight) = if p.from_me {
            (
                sent_fill.clone(),
                colors.sent_text.as_str(),
                colors.meta_sent.as_str(),
                spec.sent_weight,
            )
        } else {
            (
                esc(&colors.recv_bg),
                colors.recv_text.as_str(),
                colors.meta_recv.as_str(),
                spec.recv_weight,
            )
        };
        let mut radii = [spec.radius.min(p.h / 2.0); 4];
        if p.tail {
            let corner = match (spec.tail, on_right) {
                (Tail::Bottom, true) => Some(2),
                (Tail::Bottom, false) => Some(3),
                (Tail::Top, true) => Some(1),
                (Tail::Top, false) => Some(0),
                (Tail::None, _) => None,
            };
            if let Some(corner) = corner {
                radii[corner] = if spec.tail == Tail::Top { 0.0 } else { 4.0 };
            }
        }
        if animate {
            let origin = if on_right {
                "right bottom"
            } else {
                "left bottom"
            };
            let total = loop_seconds(placed.len());
            let typing_h = p.h.min(40.0);
            let typing_w = 72.0_f64.min(p.w.max(56.0));
            let typing_x = if on_right { p.x + p.w - typing_w } else { p.x };
            let typing_y = p.y + p.h - typing_h;
            let dot_fill = esc(if p.from_me {
                colors.sent_text.as_str()
            } else {
                colors.meta_recv.as_str()
            });
            let _ = write!(
                svg,
                "<g class=\"t\" style=\"opacity:0;animation:rbc-t{index} {total}s linear infinite\">\
                 <path d=\"{}\" fill=\"{fill}\"/>",
                bubble_path(typing_x, typing_y, typing_w, typing_h, [typing_h / 2.0; 4])
            );
            for k in 0..3 {
                let _ = write!(
                    svg,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"4\" fill=\"{dot_fill}\" class=\"td\" style=\"animation-delay:{}s\"/>",
                    n(typing_x + typing_w / 2.0 + (f64::from(k) - 1.0) * 14.0),
                    n(typing_y + typing_h / 2.0),
                    n(f64::from(k) * 0.15)
                );
            }
            svg.push_str("</g>");
            let _ = write!(
                svg,
                "<g class=\"m\" style=\"opacity:0;animation:rbc-m{index} {total}s infinite;transform-origin:{origin}\">"
            );
        } else {
            svg.push_str("<g>");
        }
        if spec.avatar_in_chat && !p.from_me {
            let ax = ctx.left(margin, SMALL_AVATAR);
            let ay = p.y + p.h - SMALL_AVATAR;
            let _ = write!(
                svg,
                "<use href=\"#rbc-avatar\" transform=\"translate({} {}) scale({})\"/>",
                n(ax),
                n(ay),
                n(SMALL_AVATAR)
            );
        }
        let _ = write!(
            svg,
            "<path d=\"{}\" fill=\"{fill}\"/>",
            bubble_path(p.x, p.y, p.w, p.h, radii)
        );
        if p.tail {
            let (cx, dx) = if on_right {
                (p.x + p.w, 1.0)
            } else {
                (p.x, -1.0)
            };
            match spec.tail {
                Tail::Bottom => {
                    let _ = write!(
                        svg,
                        "<path d=\"{}\" fill=\"{fill}\"/>",
                        tail_path(cx, p.y + p.h, dx, 1.0)
                    );
                }
                Tail::Top => {
                    let _ = write!(
                        svg,
                        "<path d=\"{}\" fill=\"{fill}\"/>",
                        tail_path(cx, p.y, dx, -1.0)
                    );
                }
                Tail::None => {}
            }
        }
        let text_x = if ctx.rtl {
            p.x + p.w - spec.pad_x
        } else {
            p.x + spec.pad_x
        };
        for (i, line) in p.lines.iter().enumerate() {
            let baseline = p.y
                + spec.pad_y
                + i as f64 * spec.line_height
                + spec.line_height / 2.0
                + spec.font * 0.35;
            let _ = write!(
                svg,
                "<text x=\"{}\" y=\"{}\" font-family=\"{SANS}\" font-size=\"{}\" font-weight=\"{weight}\" fill=\"{}\" text-anchor=\"{}\"{}>{}</text>",
                n(text_x),
                n(baseline),
                n(spec.font),
                esc(text_color),
                ctx.anchor(),
                ctx.dir(),
                esc(line)
            );
        }
        if show_time {
            let ticks = p.from_me && spec.ticks;
            let tick_w = if ticks { 20.0 } else { 0.0 };
            let meta_y = p.y + p.h - spec.pad_y + 2.0 - if p.meta_row { 1.0 } else { 0.0 };
            let (time_x, anchor, tick_x) = if ctx.rtl {
                (p.x + spec.pad_x + tick_w, "start", p.x + spec.pad_x)
            } else {
                (
                    p.x + p.w - spec.pad_x - tick_w,
                    "end",
                    p.x + p.w - spec.pad_x - 15.0,
                )
            };
            let _ = write!(
                svg,
                "<text x=\"{}\" y=\"{}\" font-family=\"{SANS}\" font-size=\"{}\" fill=\"{}\" text-anchor=\"{anchor}\">{}</text>",
                n(time_x),
                n(meta_y),
                n(META_SIZE),
                esc(meta_color),
                esc(&p.time)
            );
            if ticks {
                let read = if layout == ChatLayout::Whatsapp {
                    "#53bdeb"
                } else {
                    meta_color
                };
                let _ = write!(
                    svg,
                    "<path transform=\"translate({} {})\" d=\"M1,6L4,9L10,2M5,6.5L8,9L14,2\" stroke=\"{}\" stroke-width=\"1.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
                    n(tick_x),
                    n(meta_y - 9.5),
                    esc(read)
                );
            }
        }
        svg.push_str("</g>");
    }

    if show_input {
        input_bar(
            &mut svg,
            &ctx,
            layout,
            &colors,
            options.locale.placeholder,
            input_top,
            margin,
        );
    }
    svg.push_str("</g>");
    if !options.hide_border {
        let _ = write!(
            svg,
            "<rect x=\".5\" y=\".5\" width=\"{}\" height=\"{}\" rx=\"{}\" stroke=\"{}\" stroke-opacity=\".6\"/>",
            n(width - 1.0),
            n(height - 1.0),
            n((radius - 0.5).max(0.0)),
            esc(&colors.border)
        );
    }
    svg.push_str("</svg>");
    svg
}

fn chevron(svg: &mut String, ctx: &Ctx, x: f64, cy: f64, color: &str) {
    let flip = if ctx.rtl { "-1" } else { "1" };
    let _ = write!(
        svg,
        "<path transform=\"translate({} {}) scale({flip} 1)\" d=\"M5,-9L-4,0L5,9\" stroke=\"{}\" stroke-width=\"2.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
        n(ctx.x(x)),
        n(cy),
        esc(color)
    );
}

fn video_icon(svg: &mut String, x: f64, cy: f64, color: &str) {
    let _ = write!(
        svg,
        "<path transform=\"translate({} {})\" d=\"M2,-6H13A2,2 0 0 1 15,-4V4A2,2 0 0 1 13,6H2A2,2 0 0 1 0,4V-4A2,2 0 0 1 2,-6ZM16.5,-1.5L22,-5V5L16.5,1.5Z\" fill=\"{}\"/>",
        n(x),
        n(cy),
        esc(color)
    );
}

fn dots_icon(svg: &mut String, x: f64, cy: f64, color: &str) {
    for offset in [-7.0, 0.0, 7.0] {
        let _ = write!(
            svg,
            "<circle cx=\"{}\" cy=\"{}\" r=\"2\" fill=\"{}\"/>",
            n(x),
            n(cy + offset),
            esc(color)
        );
    }
}

fn info_icon(svg: &mut String, x: f64, cy: f64, color: &str) {
    let _ = write!(
        svg,
        "<circle cx=\"{x}\" cy=\"{cy}\" r=\"9\" stroke=\"{c}\" stroke-width=\"2\"/><circle cx=\"{x}\" cy=\"{dot}\" r=\"1.2\" fill=\"{c}\"/><rect x=\"{rx}\" y=\"{ry}\" width=\"2\" height=\"6\" rx=\"1\" fill=\"{c}\"/>",
        x = n(x),
        cy = n(cy),
        c = esc(color),
        dot = n(cy - 4.0),
        rx = n(x - 1.0),
        ry = n(cy - 1.5)
    );
}

#[allow(clippy::too_many_arguments)]
fn header(
    svg: &mut String,
    ctx: &Ctx,
    spec: &LayoutSpec,
    layout: ChatLayout,
    colors: &Colors,
    name: &str,
    status: &str,
    label: &str,
    margin: f64,
    animate: bool,
) {
    let hh = spec.header_height;
    let width = ctx.width;
    let cy = hh / 2.0;
    let _ = write!(
        svg,
        "<rect width=\"{}\" height=\"{}\" fill=\"{}\"/>",
        n(width),
        n(hh),
        esc(&colors.header_bg)
    );
    let _ = write!(
        svg,
        "<path d=\"M0,{y}H{w}\" stroke=\"{}\" stroke-opacity=\".7\"/>",
        esc(&colors.border),
        y = n(hh - 0.5),
        w = n(width)
    );
    svg.push_str(if animate { "<g class=\"h\">" } else { "<g>" });
    let av = spec.avatar;
    let font_name = if spec.mono_status { 18.0 } else { 17.0 };
    let name_weight = if layout == ChatLayout::Default {
        700
    } else {
        600
    };
    match spec.header {
        HeaderKind::Centered => {
            let acx = width / 2.0;
            let top = 12.0;
            let _ = write!(
                svg,
                "<use href=\"#rbc-avatar\" transform=\"translate({} {}) scale({})\"/>",
                n(acx - av / 2.0),
                n(top),
                n(av)
            );
            let ny = top + av + 20.0;
            let _ = write!(
                svg,
                "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-family=\"{SANS}\" font-size=\"12.5\" font-weight=\"500\" fill=\"{}\">{}<tspan fill=\"{}\" dx=\"4\">›</tspan></text>",
                n(acx),
                n(ny),
                esc(&colors.header_text),
                esc(&isolate(ctx, name)),
                esc(&colors.label)
            );
            chevron(svg, ctx, margin + 6.0, cy, &colors.sent_bg);
            video_icon(svg, end_left(ctx, margin, 0.0, 22.0), cy, &colors.sent_bg);
        }
        HeaderKind::Left => {
            let arrow = if spec.back_arrow { 26.0 } else { 0.0 };
            if spec.back_arrow {
                chevron(svg, ctx, margin + 6.0, cy, &colors.header_text);
            }
            let ax = margin + arrow;
            let _ = write!(
                svg,
                "<use href=\"#rbc-avatar\" transform=\"translate({} {}) scale({})\"/>",
                n(ctx.left(ax, av)),
                n(cy - av / 2.0),
                n(av)
            );
            if matches!(
                layout,
                ChatLayout::Default | ChatLayout::Instagram | ChatLayout::Messenger
            ) {
                let dot_x = if ctx.rtl {
                    ctx.left(ax, av) + 7.0
                } else {
                    ax + av - 7.0
                };
                let dot_y = cy + av / 2.0 - 6.0;
                if animate {
                    let _ = write!(
                        svg,
                        "<circle class=\"dot\" cx=\"{}\" cy=\"{}\" r=\"5.5\" fill=\"{}\"/>",
                        n(dot_x),
                        n(dot_y),
                        esc(&colors.accent)
                    );
                }
                let _ = write!(
                    svg,
                    "<circle cx=\"{}\" cy=\"{}\" r=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2.5\"/>",
                    n(dot_x),
                    n(dot_y),
                    esc(&colors.accent),
                    esc(&colors.header_bg)
                );
            }
            let tx = ctx.x(ax + av + 14.0);
            let has_status = !status.is_empty();
            let name_y = if has_status { cy - 3.0 } else { cy + 6.0 };
            let _ = write!(
                svg,
                "<text x=\"{}\" y=\"{}\" text-anchor=\"{}\"{} font-family=\"{SANS}\" font-size=\"{}\" font-weight=\"{name_weight}\" fill=\"{}\">{}</text>",
                n(tx),
                n(name_y),
                ctx.anchor(),
                ctx.dir(),
                n(font_name),
                esc(&colors.header_text),
                esc(&isolate(ctx, name))
            );
            if has_status {
                let (family, size, spacing) = if spec.mono_status {
                    (MONO, 12.5, "0.3")
                } else {
                    (SANS, 13.0, "0")
                };
                let _ = write!(
                    svg,
                    "<text x=\"{}\" y=\"{}\" text-anchor=\"{}\"{} font-family=\"{family}\" font-size=\"{}\" letter-spacing=\"{spacing}\" fill=\"{}\">{}</text>",
                    n(tx),
                    n(cy + 17.0),
                    ctx.anchor(),
                    ctx.dir(),
                    n(size),
                    esc(&colors.header_sub),
                    esc(&isolate(ctx, status))
                );
            }
            if !label.is_empty() {
                let _ = write!(
                    svg,
                    "<text x=\"{}\" y=\"{}\" text-anchor=\"{}\"{} font-family=\"{MONO}\" font-size=\"11.5\" letter-spacing=\"1.2\" fill=\"{}\">{}</text>",
                    n(ctx.x(width - margin)),
                    n(cy + 4.0),
                    ctx.anchor_end(),
                    ctx.dir(),
                    esc(&colors.label),
                    esc(&isolate(ctx, label))
                );
            } else {
                // The icons of the app, from the end of the bar inwards.
                let c = &colors.header_text;
                match layout {
                    ChatLayout::Whatsapp | ChatLayout::Instagram => {
                        dots_icon(svg, end_left(ctx, margin, 0.0, 4.0) + 2.0, cy, c);
                        video_icon(svg, end_left(ctx, margin, 24.0, 22.0), cy, c);
                    }
                    ChatLayout::Telegram => {
                        dots_icon(svg, end_left(ctx, margin, 0.0, 4.0) + 2.0, cy, c);
                    }
                    ChatLayout::Messenger => {
                        info_icon(
                            svg,
                            end_left(ctx, margin, 0.0, 18.0) + 9.0,
                            cy,
                            &colors.sent_bg,
                        );
                        video_icon(svg, end_left(ctx, margin, 32.0, 22.0), cy, &colors.sent_bg);
                    }
                    _ => {}
                }
            }
        }
    }
    svg.push_str("</g>");
}

/// The left edge of an icon `w` wide that sits `offset` pixels in from the end
/// of the bar (the right edge in English, the left one in right-to-left text).
fn end_left(ctx: &Ctx, margin: f64, offset: f64, w: f64) -> f64 {
    if ctx.rtl {
        margin + offset
    } else {
        ctx.width - margin - offset - w
    }
}

/// Wraps right-to-left text in an isolate so its order survives mixed names.
fn isolate(ctx: &Ctx, text: &str) -> String {
    if ctx.rtl {
        format!("\u{2067}{text}\u{2069}")
    } else {
        text.to_owned()
    }
}

fn input_bar(
    svg: &mut String,
    ctx: &Ctx,
    layout: ChatLayout,
    colors: &Colors,
    placeholder: &str,
    top: f64,
    margin: f64,
) {
    let width = ctx.width;
    let cy = top + INPUT_HEIGHT / 2.0;
    let bar = if layout == ChatLayout::Whatsapp {
        "transparent"
    } else {
        colors.header_bg.as_str()
    };
    let _ = write!(
        svg,
        "<rect y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"/>",
        n(top),
        n(width),
        n(INPUT_HEIGHT),
        esc(bar)
    );
    if layout != ChatLayout::Whatsapp {
        let _ = write!(
            svg,
            "<path d=\"M0,{}H{}\" stroke=\"{}\" stroke-opacity=\".7\"/>",
            n(top + 0.5),
            n(width),
            esc(&colors.border)
        );
    }
    let send = 36.0;
    let pill_h = 38.0;
    let pill_w = width - 2.0 * margin - send - 10.0;
    let pill_x = ctx.left(margin, pill_w);
    let outline = if layout == ChatLayout::Imessage {
        format!(" stroke=\"{}\" stroke-width=\"1\"", esc(&colors.border))
    } else {
        String::new()
    };
    let _ = write!(
        svg,
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\" fill=\"{}\"{outline}/>",
        n(pill_x),
        n(cy - pill_h / 2.0),
        n(pill_w),
        n(pill_h),
        n(pill_h / 2.0),
        if layout == ChatLayout::Imessage {
            "transparent".to_owned()
        } else {
            esc(&colors.input_bg)
        }
    );
    let _ = write!(
        svg,
        "<text x=\"{}\" y=\"{}\" text-anchor=\"{}\"{} font-family=\"{SANS}\" font-size=\"15\" fill=\"{}\">{}</text>",
        n(ctx.x(margin + 16.0)),
        n(cy + 5.0),
        ctx.anchor(),
        ctx.dir(),
        esc(&colors.label),
        esc(&isolate(ctx, placeholder))
    );
    // The send button: a circle with a paper plane.
    let sx = ctx.x(width - margin - send / 2.0);
    let fill = if layout == ChatLayout::Whatsapp {
        colors.accent.as_str()
    } else {
        colors.sent_bg.as_str()
    };
    let _ = write!(
        svg,
        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"{}\"/>",
        n(sx),
        n(cy),
        n(send / 2.0),
        esc(fill)
    );
    let mirror = if ctx.rtl { "-1" } else { "1" };
    let _ = write!(
        svg,
        "<path transform=\"translate({} {}) scale({mirror} 1)\" d=\"M-7,-7L8,0L-7,7L-5,1Z\" fill=\"{}\"/>",
        n(sx),
        n(cy),
        esc(&colors.sent_text)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_measured_with_helvetica_and_a_margin() {
        // "Hi" is H 722 + i 222 = 944 thousandths.
        let width = text_width("Hi", 10.0, 400);
        assert!((width - 9.44 * SAFETY).abs() < 1e-9, "{width}");
        assert!(text_width("Hi", 10.0, 700) > width);
        assert_eq!(text_width("日本", 10.0, 400), 20.0 * SAFETY);
    }

    #[test]
    fn long_text_wraps_and_never_exceeds_the_width() {
        let text = "Learning system design, AWS, Kubernetes & LLM engineering. 40+ projects shipped this year.";
        for max in [120.0, 200.0, 320.0] {
            let lines = wrap(text, max, 16.0, 400);
            assert!(lines.len() > 1, "{max}");
            for line in &lines {
                assert!(text_width(line, 16.0, 400) <= max + 1e-6, "{line}");
            }
            assert_eq!(lines.join(" "), text);
        }
        let url = wrap(&"a".repeat(200), 100.0, 16.0, 400);
        assert!(url.len() > 3 && url.iter().all(|l| text_width(l, 16.0, 400) <= 100.0 + 1e-6));
        assert_eq!(wrap("", 100.0, 16.0, 400), [""]);
        let cjk = wrap(
            "今は何を作っていますか？今は何を作っていますか？",
            120.0,
            16.0,
            400,
        );
        assert!(cjk.len() > 1);
    }

    #[test]
    fn times_count_up_and_wrap_at_midnight() {
        assert_eq!(clock((9, 41), 0), "09:41");
        assert_eq!(clock((9, 41), 19), "10:00");
        assert_eq!(clock((23, 59), 2), "00:01");
    }

    #[test]
    fn text_is_escaped() {
        assert_eq!(esc("a<b>&\"c'\u{7}"), "a&lt;b&gt;&amp;&quot;c&#39;");
    }

    #[test]
    fn initials_come_from_the_name() {
        assert_eq!(initials("Mona Octocat"), "MO");
        assert_eq!(initials("octocat"), "O");
        assert_eq!(initials("  "), "?");
    }
}
