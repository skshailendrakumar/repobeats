//! The words of the chat card: the status line, the label, the input
//! placeholder and the questions and answers of the conversation drawn when
//! the user gives none. Messages the user writes are never translated.

use crate::card::locale_code;

/// One language. `{name}`, `{bio}`, `{repos}`, `{stars}`, `{followers}`,
/// `{place}` and `{repo}` in an answer are filled from the GitHub profile.
#[derive(Debug)]
pub struct ChatLocale {
    pub id: &'static str,
    /// The language as the page lists it.
    pub name: &'static str,
    /// Right-to-left: the conversation is mirrored, as chat apps do.
    pub rtl: bool,
    pub online: &'static str,
    pub label: &'static str,
    pub placeholder: &'static str,
    pub q_intro: &'static str,
    pub a_intro: &'static str,
    pub a_intro_plain: &'static str,
    pub q_build: &'static str,
    pub a_build: &'static str,
    pub q_stack: &'static str,
    pub q_where: &'static str,
    pub a_where: &'static str,
    pub q_now: &'static str,
    pub a_now: &'static str,
    pub q_more: &'static str,
}

macro_rules! locale {
    ($id:literal, $name:literal, $rtl:literal, [$($field:literal),* $(,)?]) => {
        locale!(@build $id, $name, $rtl, [$($field),*])
    };
    (@build $id:literal, $name:literal, $rtl:literal, [
        $online:literal, $label:literal, $placeholder:literal,
        $q_intro:literal, $a_intro:literal, $a_intro_plain:literal,
        $q_build:literal, $a_build:literal, $q_stack:literal,
        $q_where:literal, $a_where:literal, $q_now:literal, $a_now:literal, $q_more:literal
    ]) => {
        ChatLocale {
            id: $id, name: $name, rtl: $rtl, online: $online, label: $label, placeholder: $placeholder,
            q_intro: $q_intro, a_intro: $a_intro, a_intro_plain: $a_intro_plain,
            q_build: $q_build, a_build: $a_build, q_stack: $q_stack,
            q_where: $q_where, a_where: $a_where, q_now: $q_now, a_now: $a_now, q_more: $q_more,
        }
    };
}

pub static CHAT_LOCALES: &[ChatLocale] = &[
    locale!(
        "en",
        "English",
        false,
        [
            "online",
            "ABOUT ME",
            "Message",
            "Hey! Quick intro?",
            "Hi, I'm {name} — {bio}",
            "Hi, I'm {name}.",
            "What do you build?",
            "{repos} public repos · {stars} stars · {followers} followers.",
            "Tech you reach for?",
            "Where are you based?",
            "Based in {place}.",
            "And right now?",
            "Working on {repo}.",
            "Where can I find more?"
        ]
    ),
    locale!(
        "hi",
        "हिन्दी (Hindi)",
        false,
        [
            "ऑनलाइन",
            "मेरे बारे में",
            "संदेश",
            "नमस्ते! छोटा-सा परिचय?",
            "नमस्ते, मैं {name} हूँ — {bio}",
            "नमस्ते, मैं {name} हूँ।",
            "आप क्या बनाते हैं?",
            "{repos} पब्लिक रेपो · {stars} स्टार · {followers} फ़ॉलोअर।",
            "कौन-सी टेक्नोलॉजी इस्तेमाल करते हैं?",
            "आप कहाँ रहते हैं?",
            "{place} में।",
            "और अभी क्या चल रहा है?",
            "अभी {repo} पर काम चल रहा है।",
            "और जानकारी कहाँ मिलेगी?"
        ]
    ),
    locale!(
        "te",
        "తెలుగు (Telugu)",
        false,
        [
            "ఆన్‌లైన్",
            "నా గురించి",
            "సందేశం",
            "హాయ్! చిన్న పరిచయం?",
            "హాయ్, నేను {name} — {bio}",
            "హాయ్, నేను {name}.",
            "మీరు ఏం తయారు చేస్తారు?",
            "{repos} పబ్లిక్ రెపోలు · {stars} స్టార్లు · {followers} ఫాలోవర్లు.",
            "ఏ టెక్నాలజీలు వాడతారు?",
            "మీరు ఎక్కడ ఉంటారు?",
            "{place} లో ఉంటాను.",
            "ఇప్పుడు ఏం చేస్తున్నారు?",
            "ఇప్పుడు {repo} మీద పని చేస్తున్నాను.",
            "మరిన్ని వివరాలు ఎక్కడ?"
        ]
    ),
    locale!(
        "es",
        "Español",
        false,
        [
            "en línea",
            "SOBRE MÍ",
            "Mensaje",
            "¡Hola! ¿Una breve presentación?",
            "Hola, soy {name} — {bio}",
            "Hola, soy {name}.",
            "¿Qué construyes?",
            "{repos} repos públicos · {stars} estrellas · {followers} seguidores.",
            "¿Qué tecnologías usas?",
            "¿Dónde vives?",
            "Vivo en {place}.",
            "¿Y ahora mismo?",
            "Trabajando en {repo}.",
            "¿Dónde puedo ver más?"
        ]
    ),
    locale!(
        "fr",
        "Français",
        false,
        [
            "en ligne",
            "À PROPOS",
            "Message",
            "Salut ! Une petite présentation ?",
            "Salut, je suis {name} — {bio}",
            "Salut, je suis {name}.",
            "Tu construis quoi ?",
            "{repos} dépôts publics · {stars} étoiles · {followers} abonnés.",
            "Quelles technos utilises-tu ?",
            "Tu es basé où ?",
            "Basé à {place}.",
            "Et en ce moment ?",
            "Je travaille sur {repo}.",
            "Où en voir plus ?"
        ]
    ),
    locale!(
        "de",
        "Deutsch",
        false,
        [
            "online",
            "ÜBER MICH",
            "Nachricht",
            "Hey! Kurze Vorstellung?",
            "Hi, ich bin {name} — {bio}",
            "Hi, ich bin {name}.",
            "Was baust du?",
            "{repos} öffentliche Repos · {stars} Sterne · {followers} Follower.",
            "Welche Technik nutzt du?",
            "Wo bist du zu Hause?",
            "Ich bin in {place}.",
            "Und gerade?",
            "Ich arbeite an {repo}.",
            "Wo gibt es mehr?"
        ]
    ),
    locale!(
        "pt-br",
        "Português (Brasil)",
        false,
        [
            "online",
            "SOBRE MIM",
            "Mensagem",
            "Oi! Uma breve apresentação?",
            "Oi, eu sou {name} — {bio}",
            "Oi, eu sou {name}.",
            "O que você constrói?",
            "{repos} repositórios públicos · {stars} estrelas · {followers} seguidores.",
            "Quais tecnologias você usa?",
            "Onde você mora?",
            "Moro em {place}.",
            "E agora?",
            "Trabalhando em {repo}.",
            "Onde vejo mais?"
        ]
    ),
    locale!(
        "it",
        "Italiano",
        false,
        [
            "online",
            "CHI SONO",
            "Messaggio",
            "Ciao! Una breve presentazione?",
            "Ciao, sono {name} — {bio}",
            "Ciao, sono {name}.",
            "Cosa costruisci?",
            "{repos} repository pubblici · {stars} stelle · {followers} follower.",
            "Quali tecnologie usi?",
            "Dove vivi?",
            "Vivo a {place}.",
            "E adesso?",
            "Sto lavorando a {repo}.",
            "Dove trovo di più?"
        ]
    ),
    locale!(
        "nl",
        "Nederlands",
        false,
        [
            "online",
            "OVER MIJ",
            "Bericht",
            "Hoi! Even kort kennismaken?",
            "Hoi, ik ben {name} — {bio}",
            "Hoi, ik ben {name}.",
            "Wat bouw je?",
            "{repos} openbare repo's · {stars} sterren · {followers} volgers.",
            "Welke tech gebruik je?",
            "Waar woon je?",
            "Ik woon in {place}.",
            "En nu?",
            "Bezig met {repo}.",
            "Waar vind ik meer?"
        ]
    ),
    locale!(
        "id",
        "Bahasa Indonesia",
        false,
        [
            "online",
            "TENTANG SAYA",
            "Pesan",
            "Hai! Perkenalan singkat?",
            "Hai, saya {name} — {bio}",
            "Hai, saya {name}.",
            "Apa yang kamu bangun?",
            "{repos} repo publik · {stars} bintang · {followers} pengikut.",
            "Teknologi apa yang kamu pakai?",
            "Kamu tinggal di mana?",
            "Tinggal di {place}.",
            "Dan sekarang?",
            "Sedang mengerjakan {repo}.",
            "Di mana lihat lebih banyak?"
        ]
    ),
    locale!(
        "tr",
        "Türkçe",
        false,
        [
            "çevrimiçi",
            "HAKKIMDA",
            "Mesaj",
            "Selam! Kısa bir tanıtım?",
            "Selam, ben {name} — {bio}",
            "Selam, ben {name}.",
            "Ne geliştiriyorsun?",
            "{repos} herkese açık depo · {stars} yıldız · {followers} takipçi.",
            "Hangi teknolojileri kullanıyorsun?",
            "Nerede yaşıyorsun?",
            "{place} şehrinde yaşıyorum.",
            "Peki şu an?",
            "Şu an {repo} üzerinde çalışıyorum.",
            "Daha fazlası nerede?"
        ]
    ),
    locale!(
        "ru",
        "Русский",
        false,
        [
            "в сети",
            "ОБО МНЕ",
            "Сообщение",
            "Привет! Коротко о себе?",
            "Привет, я {name} — {bio}",
            "Привет, я {name}.",
            "Что ты создаёшь?",
            "{repos} публичных репозиториев · {stars} звёзд · {followers} подписчиков.",
            "Какие технологии используешь?",
            "Где ты живёшь?",
            "Живу в {place}.",
            "А сейчас?",
            "Работаю над {repo}.",
            "Где узнать больше?"
        ]
    ),
    locale!(
        "ar",
        "العربية (Arabic)",
        true,
        [
            "متصل",
            "نبذة عني",
            "رسالة",
            "مرحباً! نبذة سريعة؟",
            "مرحباً، أنا {name} — {bio}",
            "مرحباً، أنا {name}.",
            "ماذا تبني؟",
            "{repos} مستودعاً عاماً · {stars} نجمة · {followers} متابعاً.",
            "ما التقنيات التي تستخدمها؟",
            "أين تقيم؟",
            "أقيم في {place}.",
            "وماذا الآن؟",
            "أعمل حالياً على {repo}.",
            "أين أجد المزيد؟"
        ]
    ),
    locale!(
        "ja",
        "日本語",
        false,
        [
            "オンライン",
            "自己紹介",
            "メッセージ",
            "はじめまして！簡単に自己紹介を？",
            "こんにちは、{name}です — {bio}",
            "こんにちは、{name}です。",
            "何を作っていますか？",
            "公開リポジトリ{repos}件 · スター{stars} · フォロワー{followers}人。",
            "よく使う技術は？",
            "どこに住んでいますか？",
            "{place}に住んでいます。",
            "今は何を？",
            "今は{repo}に取り組んでいます。",
            "もっと知るには？"
        ]
    ),
    locale!(
        "cn",
        "中文",
        false,
        [
            "在线",
            "关于我",
            "消息",
            "嗨！简单介绍一下？",
            "你好，我是{name} — {bio}",
            "你好，我是{name}。",
            "你在做什么？",
            "{repos} 个公开仓库 · {stars} 个星标 · {followers} 位关注者。",
            "常用什么技术？",
            "你在哪里？",
            "我在{place}。",
            "现在呢？",
            "正在做 {repo}。",
            "哪里能了解更多？"
        ]
    ),
    locale!(
        "kr",
        "한국어",
        false,
        [
            "온라인",
            "소개",
            "메시지",
            "안녕하세요! 간단히 소개해 주세요.",
            "안녕하세요, {name}입니다 — {bio}",
            "안녕하세요, {name}입니다.",
            "무엇을 만드나요?",
            "공개 저장소 {repos}개 · 스타 {stars}개 · 팔로워 {followers}명.",
            "주로 쓰는 기술은?",
            "어디에 계세요?",
            "{place}에 있어요.",
            "지금은요?",
            "지금은 {repo}를 작업 중이에요.",
            "더 보려면 어디로?"
        ]
    ),
];

/// The ids of the translations, for error messages.
pub fn locale_list() -> String {
    CHAT_LOCALES
        .iter()
        .map(|locale| locale.id)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The translation for `id`, English when there is none.
pub fn locale_of(id: &str) -> &'static ChatLocale {
    CHAT_LOCALES
        .iter()
        .find(|locale| locale.id == id)
        .unwrap_or(&CHAT_LOCALES[0])
}

/// Reads `locale=`: aliases (`zh`, `ko`), region variants (`de-AT`) and
/// languages with no translation yet (these use English). `None` when the
/// value is not a language code at all.
pub fn parse_locale(value: &str) -> Option<&'static ChatLocale> {
    let id = locale_code::resolve(value, |id| CHAT_LOCALES.iter().any(|l| l.id == id))?;
    Some(locale_of(&id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aliases_and_regions_are_read() {
        assert_eq!(parse_locale("DE-at").unwrap().id, "de");
        assert_eq!(parse_locale("zh").unwrap().id, "cn");
        assert_eq!(parse_locale("ko").unwrap().id, "kr");
        assert_eq!(parse_locale("pt_BR").unwrap().id, "pt-br");
        // A language with no translation falls back to English.
        assert_eq!(parse_locale("sv").unwrap().id, "en");
        assert!(parse_locale("not a locale").is_none());
        assert!(parse_locale("ar").unwrap().rtl);
    }

    #[test]
    fn every_answer_keeps_its_placeholders() {
        for locale in CHAT_LOCALES {
            assert!(locale.a_intro.contains("{name}") && locale.a_intro.contains("{bio}"));
            assert!(locale.a_intro_plain.contains("{name}"));
            for key in ["{repos}", "{stars}", "{followers}"] {
                assert!(locale.a_build.contains(key), "{} {key}", locale.id);
            }
            assert!(locale.a_where.contains("{place}"), "{}", locale.id);
            assert!(locale.a_now.contains("{repo}"), "{}", locale.id);
        }
    }
}
