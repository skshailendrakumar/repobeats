//! Reading a `locale=` value: aliases, region codes and languages that have no
//! translation yet.

/// The id to look up for `value`: lowercase, `_` read as `-`, aliases
/// resolved.
fn canonical(value: &str) -> String {
    let id = value.trim().to_lowercase().replace('_', "-");
    match id.as_str() {
        "zh" | "zh-cn" | "zh-hans" => "cn",
        "zh-hant" | "zh-hk" => "zh-tw",
        "ko" => "kr",
        "nb" => "no",
        "mal" => "ml",
        "sr-cyrl" => "sr",
        "tl" => "fil",
        _ => return id,
    }
    .to_owned()
}

/// ISO 639 language codes accepted even without a translation.
const ISO_CODES: &str = "aa ab ae af ak am an ar as av ay az ba be bg bi bm bn bo br bs ca ce ch co cr cs cu cv cy da de dv dz ee el en eo es et eu fa ff fi fj fo fr fy ga gd gl gn gu gv ha he hi ho hr ht hu hy hz ia id ie ig ii ik io is it iu ja jv ka kg ki kj kk kl km kn ko kr ks ku kv kw ky la lb lg li ln lo lt lu lv mg mh mi mk ml mn mr ms mt my na nb nd ne ng nl nn no nr nv ny oc oj om or os pa pi pl ps pt qu rm rn ro ru rw sa sc sd se sg si sk sl sm sn so sq sr ss st su sv sw ta te tg th ti tk tl tn to tr ts tt tw ty ug uk ur uz ve vi vo wa wo xh yi yo za zh zu bho ceb fil mai mal tcy";

/// Finds the id of a translation for `value` with `has`. A region variant
/// such as `de-AT` uses its language, and a known language with no
/// translation uses English. `None` when `value` is not a language code.
pub(super) fn resolve(value: &str, has: impl Fn(&str) -> bool) -> Option<String> {
    let id = canonical(value);
    if has(&id) {
        return Some(id);
    }
    let (language, region) = match id.split_once('-') {
        Some((language, region)) => (language, Some(region)),
        None => (id.as_str(), None),
    };
    let region_ok = region.is_none_or(|region| {
        (2..=4).contains(&region.len()) && region.bytes().all(|b| b.is_ascii_alphanumeric())
    });
    if !region_ok {
        return None;
    }
    let language = canonical(language);
    if has(&language) {
        Some(language)
    } else {
        ISO_CODES
            .split(' ')
            .any(|code| code == language)
            .then(|| "en".to_owned())
    }
}

/// `np` and `se` as github-readme-stats reads them (Nepali and Swedish), for
/// the pin and gist cards.
pub(super) fn readme_stats_alias(value: &str) -> String {
    match value.trim().to_lowercase().as_str() {
        "np" => "ne".to_owned(),
        "se" => "sv".to_owned(),
        _ => value.to_owned(),
    }
}

/// Right-to-left text is wrapped in a Unicode isolate, so it keeps its order
/// without moving.
pub(super) fn isolate(id: &str, text: &str) -> String {
    if matches!(id, "ar" | "fa" | "he" | "ps" | "sd" | "ur") {
        format!("\u{2067}{text}\u{2069}")
    } else {
        text.to_owned()
    }
}

/// The attributes that narrow `text` into `room` pixels when it is likely
/// wider, for letters `size` pixels high. Empty when it fits.
pub(super) fn fit(text: &str, room: f64, size: f64) -> String {
    if text_width(text, size) > room {
        format!(" textLength=\"{room}\" lengthAdjust=\"spacingAndGlyphs\"")
    } else {
        String::new()
    }
}

/// The likely width of `text` in pixels, for letters `size` pixels high.
pub(super) fn text_width(text: &str, size: f64) -> f64 {
    text.chars()
        .map(|c| match u32::from(c) {
            // Marks that sit on a letter, and the isolates.
            0x0300..=0x036f | 0x0591..=0x05c7 | 0x064b..=0x065f | 0x2066..=0x2069 => 0.0,
            0x093a..=0x094f | 0x09c1..=0x09cd | 0x0a3c..=0x0a51 | 0x0abc..=0x0acd => 0.0,
            0x0bcd | 0x0c3e..=0x0c56 | 0x0ccc..=0x0ccd | 0x0d4d => 0.0,
            0x0e31 | 0x0e34..=0x0e3a | 0x0e47..=0x0e4e => 0.0,
            0x1100..=0x11ff | 0x2e80..=0x9fff | 0xac00..=0xd7a3 => 1.0,
            0x0b80..=0x0bff | 0x0d00..=0x0d7f => 0.9,
            0x102b..=0x103e => 0.3,
            0x1000..=0x109f | 0x1200..=0x137f => 0.9,
            0x0530..=0x058f => 0.65,
            _ => 0.6,
        })
        .sum::<f64>()
        * size
}
