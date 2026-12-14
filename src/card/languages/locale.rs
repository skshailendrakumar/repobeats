//! The words of the languages card (`locale=`).
//!
//! The title, the "no data" line and the description read by screen readers.
//! Language names (Rust, HTML, ...) stay as GitHub writes them, and a
//! `custom_title` is drawn as given. To add a language, add one entry to
//! `LOCALES`.
//!
//! Most titles and "no data" lines are from github-readme-stats (MIT, see
//! `THIRD_PARTY_NOTICES.md`).

/// One language of the card. Ids are the ones github-readme-stats uses
/// (`cn`, `kr`, `pt-br`, `zh-tw`), as on the pin card.
#[derive(Debug, Eq, PartialEq)]
pub struct LanguagesLocale {
    pub id: &'static str,
    /// The language tag written on the SVG, so fonts pick the right glyphs.
    pub(super) tag: &'static str,
    title: &'static str,
    no_data: &'static str,
    repository: &'static str,
    user_one: &'static str,
    user_many: &'static str,
}

/// The first entry is the default.
pub(super) const LOCALES: &[LanguagesLocale] = &[
    LanguagesLocale {
        id: "en",
        tag: "en",
        title: "Most Used Languages",
        no_data: "No languages data.",
        repository: "Languages used in {repo}",
        user_one: "Languages used by {login} across {n} repository",
        user_many: "Languages used by {login} across {n} repositories",
    },
    LanguagesLocale {
        id: "hi",
        tag: "hi",
        title: "सर्वाधिक प्रयुक्त भाषा",
        no_data: "कोई भाषा डेटा नहीं",
        repository: "{repo} में प्रयुक्त भाषाएँ",
        user_one: "{login} द्वारा {n} रिपॉज़िटरी में प्रयुक्त भाषाएँ",
        user_many: "{login} द्वारा {n} रिपॉज़िटरी में प्रयुक्त भाषाएँ",
    },
    LanguagesLocale {
        id: "es",
        tag: "es",
        title: "Lenguajes más usados",
        no_data: "Sin datos de lenguajes.",
        repository: "Lenguajes usados en {repo}",
        user_one: "Lenguajes usados por {login} en {n} repositorio",
        user_many: "Lenguajes usados por {login} en {n} repositorios",
    },
    LanguagesLocale {
        id: "fr",
        tag: "fr",
        title: "Langages les plus utilisés",
        no_data: "Aucune donnée sur les langages.",
        repository: "Langages utilisés dans {repo}",
        user_one: "Langages utilisés par {login} dans {n} dépôt",
        user_many: "Langages utilisés par {login} dans {n} dépôts",
    },
    LanguagesLocale {
        id: "de",
        tag: "de",
        title: "Meist verwendete Sprachen",
        no_data: "Keine Sprachdaten.",
        repository: "In {repo} verwendete Sprachen",
        user_one: "Von {login} in {n} Repository verwendete Sprachen",
        user_many: "Von {login} in {n} Repositorys verwendete Sprachen",
    },
    LanguagesLocale {
        id: "pt-br",
        tag: "pt-BR",
        title: "Linguagens mais usadas",
        no_data: "Sem dados de linguagens.",
        repository: "Linguagens usadas em {repo}",
        user_one: "Linguagens usadas por {login} em {n} repositório",
        user_many: "Linguagens usadas por {login} em {n} repositórios",
    },
    LanguagesLocale {
        id: "it",
        tag: "it",
        title: "Linguaggi più utilizzati",
        no_data: "Nessun dato sui linguaggi.",
        repository: "Linguaggi usati in {repo}",
        user_one: "Linguaggi usati da {login} in {n} repository",
        user_many: "Linguaggi usati da {login} in {n} repository",
    },
    LanguagesLocale {
        id: "ru",
        tag: "ru",
        title: "Наиболее используемые языки",
        no_data: "Нет данных о языках.",
        repository: "Языки в {repo}",
        user_one: "Языки {login}, репозиториев: {n}",
        user_many: "Языки {login}, репозиториев: {n}",
    },
    LanguagesLocale {
        id: "ja",
        tag: "ja",
        title: "最もよく使っている言語",
        no_data: "言語データがありません。",
        repository: "{repo} で使われている言語",
        user_one: "{login} が {n} 件のリポジトリで使っている言語",
        user_many: "{login} が {n} 件のリポジトリで使っている言語",
    },
    LanguagesLocale {
        id: "kr",
        tag: "ko",
        title: "가장 많이 사용된 언어",
        no_data: "언어 데이터가 없습니다.",
        repository: "{repo}에서 사용된 언어",
        user_one: "{login}님이 저장소 {n}개에서 사용한 언어",
        user_many: "{login}님이 저장소 {n}개에서 사용한 언어",
    },
    LanguagesLocale {
        id: "cn",
        tag: "zh-CN",
        title: "最常用的语言",
        no_data: "没有语言数据。",
        repository: "{repo} 使用的语言",
        user_one: "{login} 在 {n} 个仓库中使用的语言",
        user_many: "{login} 在 {n} 个仓库中使用的语言",
    },
    LanguagesLocale {
        id: "zh-tw",
        tag: "zh-TW",
        title: "最常用的語言",
        no_data: "沒有語言資料。",
        repository: "{repo} 使用的語言",
        user_one: "{login} 在 {n} 個儲存庫中使用的語言",
        user_many: "{login} 在 {n} 個儲存庫中使用的語言",
    },
    LanguagesLocale {
        id: "ar",
        tag: "ar",
        title: "أكثر اللغات استخدامًا",
        no_data: "لا توجد بيانات للغات.",
        repository: "اللغات المستخدمة في {repo}",
        user_one: "اللغات التي استخدمها {login}، عدد المستودعات: {n}",
        user_many: "اللغات التي استخدمها {login}، عدد المستودعات: {n}",
    },
];

impl LanguagesLocale {
    /// The locale with this id, in any case.
    pub fn parse(id: &str) -> Option<&'static Self> {
        let wanted = id.trim().to_lowercase();
        LOCALES.iter().find(|locale| locale.id == wanted)
    }

    /// All the ids, for error messages.
    pub fn id_list() -> String {
        LOCALES
            .iter()
            .map(|locale| locale.id)
            .collect::<Vec<_>>()
            .join(", ")
    }

    pub(super) fn is_english(&self) -> bool {
        self.id == "en"
    }

    /// Keeps right-to-left text in the right order without moving it: the
    /// text is wrapped in a Unicode isolate.
    fn isolate(&self, text: String) -> String {
        if self.id == "ar" {
            format!("\u{2067}{text}\u{2069}")
        } else {
            text
        }
    }

    /// A repository or user name inside a sentence.
    fn name(&self, name: &str) -> String {
        if self.id == "ar" {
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
