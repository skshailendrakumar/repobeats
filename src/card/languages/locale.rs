//! The words of the languages card (`locale=`).
//!
//! The title, the "no data" line and the description read by screen readers.
//! Language names (Rust, HTML, ...) stay as GitHub writes them, and a
//! `custom_title` is drawn as given. To add a language, add one entry to
//! `LANGUAGE_LOCALES`.
//!
//! Most titles and "no data" lines are from github-readme-stats (MIT, see
//! `THIRD_PARTY_NOTICES.md`).

use crate::card::locale_code::resolve;

/// One language of the card. Ids are the ones github-readme-stats uses
/// (`cn`, `kr`, `pt-br`, `zh-tw`), as on the pin card.
#[derive(Debug, Eq, PartialEq)]
pub struct LanguagesLocale {
    pub id: &'static str,
    /// The language's own name, shown in the dropdown of the web page.
    pub name: &'static str,
    /// The language tag written on the SVG, so fonts pick the right glyphs.
    pub(super) tag: &'static str,
    title: &'static str,
    no_data: &'static str,
    repository: &'static str,
    user_one: &'static str,
    user_many: &'static str,
}

/// Every translation, in the order of the dropdown. The first is the default.
pub const LANGUAGE_LOCALES: &[LanguagesLocale] = &[
    LanguagesLocale {
        id: "en",
        name: "English",
        tag: "en",
        title: "Most Used Languages",
        no_data: "No languages data.",
        repository: "Languages used in {repo}",
        user_one: "Languages used by {login} across {n} repository",
        user_many: "Languages used by {login} across {n} repositories",
    },
    LanguagesLocale {
        id: "hi",
        name: "हिन्दी",
        tag: "hi",
        title: "सर्वाधिक प्रयुक्त भाषा",
        no_data: "कोई भाषा डेटा नहीं",
        repository: "{repo} में प्रयुक्त भाषाएँ",
        user_one: "{login} द्वारा {n} रिपॉज़िटरी में प्रयुक्त भाषाएँ",
        user_many: "{login} द्वारा {n} रिपॉज़िटरी में प्रयुक्त भाषाएँ",
    },
    LanguagesLocale {
        id: "es",
        name: "Español",
        tag: "es",
        title: "Lenguajes más usados",
        no_data: "Sin datos de lenguajes.",
        repository: "Lenguajes usados en {repo}",
        user_one: "Lenguajes usados por {login} en {n} repositorio",
        user_many: "Lenguajes usados por {login} en {n} repositorios",
    },
    LanguagesLocale {
        id: "fr",
        name: "Français",
        tag: "fr",
        title: "Langages les plus utilisés",
        no_data: "Aucune donnée sur les langages.",
        repository: "Langages utilisés dans {repo}",
        user_one: "Langages utilisés par {login} dans {n} dépôt",
        user_many: "Langages utilisés par {login} dans {n} dépôts",
    },
    LanguagesLocale {
        id: "de",
        name: "Deutsch",
        tag: "de",
        title: "Meist verwendete Sprachen",
        no_data: "Keine Sprachdaten.",
        repository: "In {repo} verwendete Sprachen",
        user_one: "Von {login} in {n} Repository verwendete Sprachen",
        user_many: "Von {login} in {n} Repositorys verwendete Sprachen",
    },
    LanguagesLocale {
        id: "pt-br",
        name: "Português (Brasil)",
        tag: "pt-BR",
        title: "Linguagens mais usadas",
        no_data: "Sem dados de linguagens.",
        repository: "Linguagens usadas em {repo}",
        user_one: "Linguagens usadas por {login} em {n} repositório",
        user_many: "Linguagens usadas por {login} em {n} repositórios",
    },
    LanguagesLocale {
        id: "it",
        name: "Italiano",
        tag: "it",
        title: "Linguaggi più utilizzati",
        no_data: "Nessun dato sui linguaggi.",
        repository: "Linguaggi usati in {repo}",
        user_one: "Linguaggi usati da {login} in {n} repository",
        user_many: "Linguaggi usati da {login} in {n} repository",
    },
    LanguagesLocale {
        id: "ru",
        name: "Русский",
        tag: "ru",
        title: "Наиболее используемые языки",
        no_data: "Нет данных о языках.",
        repository: "Языки в {repo}",
        user_one: "Языки {login}, репозиториев: {n}",
        user_many: "Языки {login}, репозиториев: {n}",
    },
    LanguagesLocale {
        id: "ja",
        name: "日本語",
        tag: "ja",
        title: "最もよく使っている言語",
        no_data: "言語データがありません。",
        repository: "{repo} で使われている言語",
        user_one: "{login} が {n} 件のリポジトリで使っている言語",
        user_many: "{login} が {n} 件のリポジトリで使っている言語",
    },
    LanguagesLocale {
        id: "kr",
        name: "한국어",
        tag: "ko",
        title: "가장 많이 사용된 언어",
        no_data: "언어 데이터가 없습니다.",
        repository: "{repo}에서 사용된 언어",
        user_one: "{login}님이 저장소 {n}개에서 사용한 언어",
        user_many: "{login}님이 저장소 {n}개에서 사용한 언어",
    },
    LanguagesLocale {
        id: "cn",
        name: "简体中文",
        tag: "zh-CN",
        title: "最常用的语言",
        no_data: "没有语言数据。",
        repository: "{repo} 使用的语言",
        user_one: "{login} 在 {n} 个仓库中使用的语言",
        user_many: "{login} 在 {n} 个仓库中使用的语言",
    },
    LanguagesLocale {
        id: "zh-tw",
        name: "繁體中文",
        tag: "zh-TW",
        title: "最常用的語言",
        no_data: "沒有語言資料。",
        repository: "{repo} 使用的語言",
        user_one: "{login} 在 {n} 個儲存庫中使用的語言",
        user_many: "{login} 在 {n} 個儲存庫中使用的語言",
    },
    LanguagesLocale {
        id: "ar",
        name: "العربية",
        tag: "ar",
        title: "أكثر اللغات استخدامًا",
        no_data: "لا توجد بيانات للغات.",
        repository: "اللغات المستخدمة في {repo}",
        user_one: "اللغات التي استخدمها {login}، عدد المستودعات: {n}",
        user_many: "اللغات التي استخدمها {login}، عدد المستودعات: {n}",
    },
    LanguagesLocale {
        id: "nl",
        name: "Nederlands",
        tag: "nl",
        title: "Meest gebruikte talen",
        no_data: "Geen taalgegevens.",
        repository: "Meest gebruikte talen: {repo}",
        user_one: "Meest gebruikte talen: {login} ({n})",
        user_many: "Meest gebruikte talen: {login} ({n})",
    },
    LanguagesLocale {
        id: "sv",
        name: "Svenska",
        tag: "sv",
        title: "Mest använda språk",
        no_data: "Inga språkdata.",
        repository: "Mest använda språk: {repo}",
        user_one: "Mest använda språk: {login} ({n})",
        user_many: "Mest använda språk: {login} ({n})",
    },
    LanguagesLocale {
        id: "no",
        name: "Norsk",
        tag: "nb",
        title: "Mest brukte språk",
        no_data: "Ingen språkdata.",
        repository: "Mest brukte språk: {repo}",
        user_one: "Mest brukte språk: {login} ({n})",
        user_many: "Mest brukte språk: {login} ({n})",
    },
    LanguagesLocale {
        id: "da",
        name: "Dansk",
        tag: "da",
        title: "Mest brugte sprog",
        no_data: "Ingen sprogdata.",
        repository: "Mest brugte sprog: {repo}",
        user_one: "Mest brugte sprog: {login} ({n})",
        user_many: "Mest brugte sprog: {login} ({n})",
    },
    LanguagesLocale {
        id: "fi",
        name: "Suomi",
        tag: "fi",
        title: "Käytetyimmät kielet",
        no_data: "Ei kielitietoja.",
        repository: "Käytetyimmät kielet: {repo}",
        user_one: "Käytetyimmät kielet: {login} ({n})",
        user_many: "Käytetyimmät kielet: {login} ({n})",
    },
    LanguagesLocale {
        id: "pl",
        name: "Polski",
        tag: "pl",
        title: "Najczęściej używane języki",
        no_data: "Brak danych o językach.",
        repository: "Najczęściej używane języki: {repo}",
        user_one: "Najczęściej używane języki: {login} ({n})",
        user_many: "Najczęściej używane języki: {login} ({n})",
    },
    LanguagesLocale {
        id: "ro",
        name: "Română",
        tag: "ro",
        title: "Cele mai folosite limbaje",
        no_data: "Nu există date despre limbaje.",
        repository: "Cele mai folosite limbaje: {repo}",
        user_one: "Cele mai folosite limbaje: {login} ({n})",
        user_many: "Cele mai folosite limbaje: {login} ({n})",
    },
    LanguagesLocale {
        id: "el",
        name: "Ελληνικά",
        tag: "el",
        title: "Πιο χρησιμοποιούμενες γλώσσες",
        no_data: "Δεν υπάρχουν δεδομένα γλωσσών.",
        repository: "Πιο χρησιμοποιούμενες γλώσσες: {repo}",
        user_one: "Πιο χρησιμοποιούμενες γλώσσες: {login} ({n})",
        user_many: "Πιο χρησιμοποιούμενες γλώσσες: {login} ({n})",
    },
    LanguagesLocale {
        id: "tr",
        name: "Türkçe",
        tag: "tr",
        title: "En çok kullanılan diller",
        no_data: "Dil verisi yok.",
        repository: "En çok kullanılan diller: {repo}",
        user_one: "En çok kullanılan diller: {login} ({n})",
        user_many: "En çok kullanılan diller: {login} ({n})",
    },
    LanguagesLocale {
        id: "uk",
        name: "Українська",
        tag: "uk",
        title: "Найуживаніші мови",
        no_data: "Немає даних про мови.",
        repository: "Найуживаніші мови: {repo}",
        user_one: "Найуживаніші мови: {login} ({n})",
        user_many: "Найуживаніші мови: {login} ({n})",
    },
    LanguagesLocale {
        id: "vi",
        name: "Tiếng Việt",
        tag: "vi",
        title: "Ngôn ngữ được dùng nhiều nhất",
        no_data: "Không có dữ liệu ngôn ngữ.",
        repository: "Ngôn ngữ được dùng nhiều nhất: {repo}",
        user_one: "Ngôn ngữ được dùng nhiều nhất: {login} ({n})",
        user_many: "Ngôn ngữ được dùng nhiều nhất: {login} ({n})",
    },
    LanguagesLocale {
        id: "th",
        name: "ไทย",
        tag: "th",
        title: "ภาษาที่ใช้บ่อยที่สุด",
        no_data: "ไม่มีข้อมูลภาษา",
        repository: "ภาษาที่ใช้บ่อยที่สุด: {repo}",
        user_one: "ภาษาที่ใช้บ่อยที่สุด: {login} ({n})",
        user_many: "ภาษาที่ใช้บ่อยที่สุด: {login} ({n})",
    },
    LanguagesLocale {
        id: "he",
        name: "עברית",
        tag: "he",
        title: "השפות הנפוצות ביותר",
        no_data: "אין נתוני שפות.",
        repository: "השפות הנפוצות ביותר: {repo}",
        user_one: "השפות הנפוצות ביותר: {login} ({n})",
        user_many: "השפות הנפוצות ביותר: {login} ({n})",
    },
    LanguagesLocale {
        id: "fa",
        name: "فارسی",
        tag: "fa",
        title: "پرکاربردترین زبان‌ها",
        no_data: "داده‌ای برای زبان‌ها نیست.",
        repository: "پرکاربردترین زبان‌ها: {repo}",
        user_one: "پرکاربردترین زبان‌ها: {login} ({n})",
        user_many: "پرکاربردترین زبان‌ها: {login} ({n})",
    },
    LanguagesLocale {
        id: "hu",
        name: "Magyar",
        tag: "hu",
        title: "Leggyakrabban használt nyelvek",
        no_data: "Nincsenek nyelvi adatok.",
        repository: "Leggyakrabban használt nyelvek: {repo}",
        user_one: "Leggyakrabban használt nyelvek: {login} ({n})",
        user_many: "Leggyakrabban használt nyelvek: {login} ({n})",
    },
    LanguagesLocale {
        id: "ca",
        name: "Català",
        tag: "ca",
        title: "Llenguatges més utilitzats",
        no_data: "No hi ha dades de llenguatges.",
        repository: "Llenguatges més utilitzats: {repo}",
        user_one: "Llenguatges més utilitzats: {login} ({n})",
        user_many: "Llenguatges més utilitzats: {login} ({n})",
    },
    LanguagesLocale {
        id: "bg",
        name: "Български",
        tag: "bg",
        title: "Най-използвани езици",
        no_data: "Няма данни за езици.",
        repository: "Най-използвани езици: {repo}",
        user_one: "Най-използвани езици: {login} ({n})",
        user_many: "Най-използвани езици: {login} ({n})",
    },
    LanguagesLocale {
        id: "et",
        name: "Eesti",
        tag: "et",
        title: "Enim kasutatud keeled",
        no_data: "Keeleandmed puuduvad.",
        repository: "Enim kasutatud keeled: {repo}",
        user_one: "Enim kasutatud keeled: {login} ({n})",
        user_many: "Enim kasutatud keeled: {login} ({n})",
    },
    LanguagesLocale {
        id: "sw",
        name: "Kiswahili",
        tag: "sw",
        title: "Lugha zinazotumika zaidi",
        no_data: "Hakuna data ya lugha.",
        repository: "Lugha zinazotumika zaidi: {repo}",
        user_one: "Lugha zinazotumika zaidi: {login} ({n})",
        user_many: "Lugha zinazotumika zaidi: {login} ({n})",
    },
    LanguagesLocale {
        id: "sr",
        name: "Српски",
        tag: "sr",
        title: "Најчешће коришћени језици",
        no_data: "Нема података о језицима.",
        repository: "Најчешће коришћени језици: {repo}",
        user_one: "Најчешће коришћени језици: {login} ({n})",
        user_many: "Најчешће коришћени језици: {login} ({n})",
    },
    LanguagesLocale {
        id: "sr-latn",
        name: "Srpski",
        tag: "sr-Latn",
        title: "Najčešće korišćeni jezici",
        no_data: "Nema podataka o jezicima.",
        repository: "Najčešće korišćeni jezici: {repo}",
        user_one: "Najčešće korišćeni jezici: {login} ({n})",
        user_many: "Najčešće korišćeni jezici: {login} ({n})",
    },
    LanguagesLocale {
        id: "id",
        name: "Bahasa Indonesia",
        tag: "id",
        title: "Bahasa yang paling sering digunakan",
        no_data: "Tidak ada data bahasa.",
        repository: "Bahasa yang paling sering digunakan: {repo}",
        user_one: "Bahasa yang paling sering digunakan: {login} ({n})",
        user_many: "Bahasa yang paling sering digunakan: {login} ({n})",
    },
    LanguagesLocale {
        id: "ms",
        name: "Bahasa Melayu",
        tag: "ms",
        title: "Bahasa paling banyak digunakan",
        no_data: "Tiada data bahasa.",
        repository: "Bahasa paling banyak digunakan: {repo}",
        user_one: "Bahasa paling banyak digunakan: {login} ({n})",
        user_many: "Bahasa paling banyak digunakan: {login} ({n})",
    },
    LanguagesLocale {
        id: "fil",
        name: "Filipino",
        tag: "fil",
        title: "Mga pinakagamit na wika",
        no_data: "Walang data ng wika.",
        repository: "Mga pinakagamit na wika: {repo}",
        user_one: "Mga pinakagamit na wika: {login} ({n})",
        user_many: "Mga pinakagamit na wika: {login} ({n})",
    },
    LanguagesLocale {
        id: "pt",
        name: "Português",
        tag: "pt-PT",
        title: "Linguagens mais usadas",
        no_data: "Sem dados de linguagens.",
        repository: "Linguagens mais usadas: {repo}",
        user_one: "Linguagens mais usadas: {login} ({n})",
        user_many: "Linguagens mais usadas: {login} ({n})",
    },
    LanguagesLocale {
        id: "bn",
        name: "বাংলা",
        tag: "bn",
        title: "সর্বাধিক ব্যবহৃত ভাষা",
        no_data: "ভাষার কোনো তথ্য নেই।",
        repository: "সর্বাধিক ব্যবহৃত ভাষা: {repo}",
        user_one: "সর্বাধিক ব্যবহৃত ভাষা: {login} ({n})",
        user_many: "সর্বাধিক ব্যবহৃত ভাষা: {login} ({n})",
    },
    LanguagesLocale {
        id: "gu",
        name: "ગુજરાતી",
        tag: "gu",
        title: "સૌથી વધુ વપરાતી ભાષાઓ",
        no_data: "ભાષાનો કોઈ ડેટા નથી.",
        repository: "સૌથી વધુ વપરાતી ભાષાઓ: {repo}",
        user_one: "સૌથી વધુ વપરાતી ભાષાઓ: {login} ({n})",
        user_many: "સૌથી વધુ વપરાતી ભાષાઓ: {login} ({n})",
    },
    LanguagesLocale {
        id: "mr",
        name: "मराठी",
        tag: "mr",
        title: "सर्वाधिक वापरलेल्या भाषा",
        no_data: "भाषेचा कोणताही डेटा नाही.",
        repository: "सर्वाधिक वापरलेल्या भाषा: {repo}",
        user_one: "सर्वाधिक वापरलेल्या भाषा: {login} ({n})",
        user_many: "सर्वाधिक वापरलेल्या भाषा: {login} ({n})",
    },
    LanguagesLocale {
        id: "pa",
        name: "ਪੰਜਾਬੀ",
        tag: "pa",
        title: "ਸਭ ਤੋਂ ਵੱਧ ਵਰਤੀਆਂ ਭਾਸ਼ਾਵਾਂ",
        no_data: "ਭਾਸ਼ਾ ਦਾ ਕੋਈ ਡਾਟਾ ਨਹੀਂ।",
        repository: "ਸਭ ਤੋਂ ਵੱਧ ਵਰਤੀਆਂ ਭਾਸ਼ਾਵਾਂ: {repo}",
        user_one: "ਸਭ ਤੋਂ ਵੱਧ ਵਰਤੀਆਂ ਭਾਸ਼ਾਵਾਂ: {login} ({n})",
        user_many: "ਸਭ ਤੋਂ ਵੱਧ ਵਰਤੀਆਂ ਭਾਸ਼ਾਵਾਂ: {login} ({n})",
    },
    LanguagesLocale {
        id: "ta",
        name: "தமிழ்",
        tag: "ta",
        title: "அதிகம் பயன்படுத்தப்பட்ட மொழிகள்",
        no_data: "மொழித் தரவு இல்லை.",
        repository: "அதிகம் பயன்படுத்தப்பட்ட மொழிகள்: {repo}",
        user_one: "அதிகம் பயன்படுத்தப்பட்ட மொழிகள்: {login} ({n})",
        user_many: "அதிகம் பயன்படுத்தப்பட்ட மொழிகள்: {login} ({n})",
    },
    LanguagesLocale {
        id: "te",
        name: "తెలుగు",
        tag: "te",
        title: "ఎక్కువగా ఉపయోగించిన భాషలు",
        no_data: "భాషల డేటా లేదు.",
        repository: "ఎక్కువగా ఉపయోగించిన భాషలు: {repo}",
        user_one: "ఎక్కువగా ఉపయోగించిన భాషలు: {login} ({n})",
        user_many: "ఎక్కువగా ఉపయోగించిన భాషలు: {login} ({n})",
    },
    LanguagesLocale {
        id: "kn",
        name: "ಕನ್ನಡ",
        tag: "kn",
        title: "ಹೆಚ್ಚು ಬಳಸಿದ ಭಾಷೆಗಳು",
        no_data: "ಭಾಷೆಯ ಡೇಟಾ ಇಲ್ಲ.",
        repository: "ಹೆಚ್ಚು ಬಳಸಿದ ಭಾಷೆಗಳು: {repo}",
        user_one: "ಹೆಚ್ಚು ಬಳಸಿದ ಭಾಷೆಗಳು: {login} ({n})",
        user_many: "ಹೆಚ್ಚು ಬಳಸಿದ ಭಾಷೆಗಳು: {login} ({n})",
    },
    LanguagesLocale {
        id: "ml",
        name: "മലയാളം",
        tag: "ml",
        title: "ഏറ്റവും കൂടുതൽ ഉപയോഗിച്ച ഭാഷകൾ",
        no_data: "ഭാഷാ ഡാറ്റയില്ല.",
        repository: "ഏറ്റവും കൂടുതൽ ഉപയോഗിച്ച ഭാഷകൾ: {repo}",
        user_one: "ഏറ്റവും കൂടുതൽ ഉപയോഗിച്ച ഭാഷകൾ: {login} ({n})",
        user_many: "ഏറ്റവും കൂടുതൽ ഉപയോഗിച്ച ഭാഷകൾ: {login} ({n})",
    },
    LanguagesLocale {
        id: "ne",
        name: "नेपाली",
        tag: "ne",
        title: "सबैभन्दा धेरै प्रयोग गरिएका भाषाहरू",
        no_data: "भाषाको कुनै डेटा छैन।",
        repository: "सबैभन्दा धेरै प्रयोग गरिएका भाषाहरू: {repo}",
        user_one: "सबैभन्दा धेरै प्रयोग गरिएका भाषाहरू: {login} ({n})",
        user_many: "सबैभन्दा धेरै प्रयोग गरिएका भाषाहरू: {login} ({n})",
    },
    LanguagesLocale {
        id: "ur",
        name: "اردو",
        tag: "ur",
        title: "سب سے زیادہ استعمال ہونے والی زبانیں",
        no_data: "زبانوں کا کوئی ڈیٹا نہیں۔",
        repository: "سب سے زیادہ استعمال ہونے والی زبانیں: {repo}",
        user_one: "سب سے زیادہ استعمال ہونے والی زبانیں: {login} ({n})",
        user_many: "سب سے زیادہ استعمال ہونے والی زبانیں: {login} ({n})",
    },
    LanguagesLocale {
        id: "am",
        name: "አማርኛ",
        tag: "am",
        title: "በብዛት ጥቅም ላይ የዋሉ ቋንቋዎች",
        no_data: "የቋንቋ መረጃ የለም።",
        repository: "በብዛት ጥቅም ላይ የዋሉ ቋንቋዎች: {repo}",
        user_one: "በብዛት ጥቅም ላይ የዋሉ ቋንቋዎች: {login} ({n})",
        user_many: "በብዛት ጥቅም ላይ የዋሉ ቋንቋዎች: {login} ({n})",
    },
    LanguagesLocale {
        id: "as",
        name: "অসমীয়া",
        tag: "as",
        title: "সৰ্বাধিক ব্যৱহৃত ভাষা",
        no_data: "ভাষাৰ কোনো তথ্য নাই।",
        repository: "সৰ্বাধিক ব্যৱহৃত ভাষা: {repo}",
        user_one: "সৰ্বাধিক ব্যৱহৃত ভাষা: {login} ({n})",
        user_many: "সৰ্বাধিক ব্যৱহৃত ভাষা: {login} ({n})",
    },
    LanguagesLocale {
        id: "bho",
        name: "भोजपुरी",
        tag: "bho",
        title: "सबसे जादे इस्तेमाल होखे वाला भाषा",
        no_data: "भाषा के कवनो डेटा नइखे।",
        repository: "सबसे जादे इस्तेमाल होखे वाला भाषा: {repo}",
        user_one: "सबसे जादे इस्तेमाल होखे वाला भाषा: {login} ({n})",
        user_many: "सबसे जादे इस्तेमाल होखे वाला भाषा: {login} ({n})",
    },
    LanguagesLocale {
        id: "ceb",
        name: "Cebuano",
        tag: "ceb",
        title: "Labing gigamit nga mga pinulongan",
        no_data: "Walay datos sa pinulongan.",
        repository: "Labing gigamit nga mga pinulongan: {repo}",
        user_one: "Labing gigamit nga mga pinulongan: {login} ({n})",
        user_many: "Labing gigamit nga mga pinulongan: {login} ({n})",
    },
    LanguagesLocale {
        id: "jv",
        name: "Basa Jawa",
        tag: "jv",
        title: "Basa sing paling akeh digunakake",
        no_data: "Ora ana data basa.",
        repository: "Basa sing paling akeh digunakake: {repo}",
        user_one: "Basa sing paling akeh digunakake: {login} ({n})",
        user_many: "Basa sing paling akeh digunakake: {login} ({n})",
    },
    LanguagesLocale {
        id: "kk",
        name: "Қазақ тілі",
        tag: "kk",
        title: "Ең көп қолданылатын тілдер",
        no_data: "Тіл деректері жоқ.",
        repository: "Ең көп қолданылатын тілдер: {repo}",
        user_one: "Ең көп қолданылатын тілдер: {login} ({n})",
        user_many: "Ең көп қолданылатын тілдер: {login} ({n})",
    },
    LanguagesLocale {
        id: "mai",
        name: "मैथिली",
        tag: "mai",
        title: "सभसँ बेसी प्रयुक्त भाषा",
        no_data: "भाषाक कोनो डेटा नहि अछि।",
        repository: "सभसँ बेसी प्रयुक्त भाषा: {repo}",
        user_one: "सभसँ बेसी प्रयुक्त भाषा: {login} ({n})",
        user_many: "सभसँ बेसी प्रयुक्त भाषा: {login} ({n})",
    },
    LanguagesLocale {
        id: "my",
        name: "မြန်မာ",
        tag: "my",
        title: "အသုံးအများဆုံး ဘာသာစကားများ",
        no_data: "ဘာသာစကား ဒေတာ မရှိပါ။",
        repository: "အသုံးအများဆုံး ဘာသာစကားများ: {repo}",
        user_one: "အသုံးအများဆုံး ဘာသာစကားများ: {login} ({n})",
        user_many: "အသုံးအများဆုံး ဘာသာစကားများ: {login} ({n})",
    },
    LanguagesLocale {
        id: "ps",
        name: "پښتو",
        tag: "ps",
        title: "تر ټولو ډېرې کارول شوې ژبې",
        no_data: "د ژبو معلومات نشته.",
        repository: "تر ټولو ډېرې کارول شوې ژبې: {repo}",
        user_one: "تر ټولو ډېرې کارول شوې ژبې: {login} ({n})",
        user_many: "تر ټولو ډېرې کارول شوې ژبې: {login} ({n})",
    },
    LanguagesLocale {
        id: "sd",
        name: "سنڌي",
        tag: "sd",
        title: "سڀ کان وڌيڪ استعمال ٿيندڙ ٻوليون",
        no_data: "ٻولين جو ڪو به ڊيٽا ناهي.",
        repository: "سڀ کان وڌيڪ استعمال ٿيندڙ ٻوليون: {repo}",
        user_one: "سڀ کان وڌيڪ استعمال ٿيندڙ ٻوليون: {login} ({n})",
        user_many: "سڀ کان وڌيڪ استعمال ٿيندڙ ٻوليون: {login} ({n})",
    },
    LanguagesLocale {
        id: "su",
        name: "Basa Sunda",
        tag: "su",
        title: "Basa anu paling sering dipaké",
        no_data: "Teu aya data basa.",
        repository: "Basa anu paling sering dipaké: {repo}",
        user_one: "Basa anu paling sering dipaké: {login} ({n})",
        user_many: "Basa anu paling sering dipaké: {login} ({n})",
    },
    LanguagesLocale {
        id: "yo",
        name: "Èdè Yorùbá",
        tag: "yo",
        title: "Àwọn èdè tí a lò jùlọ",
        no_data: "Kò sí dátà èdè.",
        repository: "Àwọn èdè tí a lò jùlọ: {repo}",
        user_one: "Àwọn èdè tí a lò jùlọ: {login} ({n})",
        user_many: "Àwọn èdè tí a lò jùlọ: {login} ({n})",
    },
    LanguagesLocale {
        id: "mi",
        name: "Māori",
        tag: "mi",
        title: "Ngā reo e tino whakamahia ana",
        no_data: "Kāore he raraunga reo.",
        repository: "Ngā reo e tino whakamahia ana: {repo}",
        user_one: "Ngā reo e tino whakamahia ana: {login} ({n})",
        user_many: "Ngā reo e tino whakamahia ana: {login} ({n})",
    },
    LanguagesLocale {
        id: "ht",
        name: "Kreyòl ayisyen",
        tag: "ht",
        title: "Lang yo itilize plis",
        no_data: "Pa gen done sou lang.",
        repository: "Lang yo itilize plis: {repo}",
        user_one: "Lang yo itilize plis: {login} ({n})",
        user_many: "Lang yo itilize plis: {login} ({n})",
    },
    LanguagesLocale {
        id: "hy",
        name: "Հայերեն",
        tag: "hy",
        title: "Ամենաշատ օգտագործվող լեզուները",
        no_data: "Լեզուների տվյալներ չկան։",
        repository: "Ամենաշատ օգտագործվող լեզուները: {repo}",
        user_one: "Ամենաշատ օգտագործվող լեզուները: {login} ({n})",
        user_many: "Ամենաշատ օգտագործվող լեզուները: {login} ({n})",
    },
    LanguagesLocale {
        id: "rw",
        name: "Ikinyarwanda",
        tag: "rw",
        title: "Indimi zikoreshwa cyane",
        no_data: "Nta makuru y'indimi ahari.",
        repository: "Indimi zikoreshwa cyane: {repo}",
        user_one: "Indimi zikoreshwa cyane: {login} ({n})",
        user_many: "Indimi zikoreshwa cyane: {login} ({n})",
    },
];

impl LanguagesLocale {
    /// The locale for this code, in any case, with `-` or `_`. A language
    /// with no translation gets English.
    pub fn parse(id: &str) -> Option<&'static Self> {
        let wanted = resolve(id, |id| {
            LANGUAGE_LOCALES.iter().any(|locale| locale.id == id)
        })?;
        LANGUAGE_LOCALES.iter().find(|locale| locale.id == wanted)
    }

    /// All the ids, for error messages.
    pub fn id_list() -> String {
        LANGUAGE_LOCALES
            .iter()
            .map(|locale| locale.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn is_rtl(&self) -> bool {
        matches!(self.id, "ar" | "fa" | "he" | "ps" | "sd" | "ur")
    }

    pub(super) fn is_english(&self) -> bool {
        self.id == "en"
    }

    /// Keeps right-to-left text in the right order without moving it: the
    /// text is wrapped in a Unicode isolate.
    fn isolate(&self, text: String) -> String {
        if self.is_rtl() {
            format!("\u{2067}{text}\u{2069}")
        } else {
            text
        }
    }

    /// A repository or user name inside a sentence.
    fn name(&self, name: &str) -> String {
        if self.is_rtl() {
            format!("\u{2068}{name}\u{2069}")
        } else {
            name.to_owned()
        }
    }

    pub(super) fn title(&self) -> String {
        self.isolate(self.title.to_owned())
    }

    pub(super) fn no_data(&self) -> String {
        self.isolate(self.no_data.to_owned())
    }

    pub(super) fn repository(&self, repository: &str) -> String {
        self.isolate(self.repository.replace("{repo}", &self.name(repository)))
    }

    pub(super) fn user(&self, login: &str, repositories: usize) -> String {
        let pattern = if repositories == 1 {
            self.user_one
        } else {
            self.user_many
        };
        self.isolate(
            pattern
                .replace("{n}", &repositories.to_string())
                .replace("{login}", &self.name(login)),
        )
    }
}
