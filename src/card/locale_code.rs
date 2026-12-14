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
