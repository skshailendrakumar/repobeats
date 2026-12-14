//! The words and date formats of the graph card (`locale=`).
//!
//! Everything the card writes by itself is here: the title, the two axis
//! titles, the summary row and the dates. A `custom_title` is drawn as given.
//! To add a language, add one entry to `LOCALES`.

use chrono::{Datelike, NaiveDate};

/// One language of the graph card. Ids are the ones github-readme-stats uses
/// (`cn`, `kr`, `pt-br`, `zh-tw`), as on the pin card.
#[derive(Debug, Eq, PartialEq)]
pub struct GraphLocale {
    pub id: &'static str,
    /// The language tag written on the SVG, so fonts pick the right glyphs.
    pub(super) tag: &'static str,
    title: &'static str,
    pub(super) days: &'static str,
    pub(super) contributions: &'static str,
    one: &'static str,
    many: &'static str,
    months: [&'static str; 12],
    date: &'static str,
    date_with_year: &'static str,
    thousands: char,
}

/// The first entry is the default.
pub(super) const LOCALES: &[GraphLocale] = &[
    GraphLocale {
        id: "en",
        tag: "en",
        title: "{name}'s Contribution Graph",
        days: "Days",
        contributions: "Contributions",
        one: "{n} contribution",
        many: "{n} contributions",
        months: [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ],
        date: "{mon} {d}",
        date_with_year: "{mon} {d} '{yy}",
        thousands: ',',
    },
    GraphLocale {
        id: "hi",
        tag: "hi",
        title: "{name} का योगदान ग्राफ़",
        days: "दिन",
        contributions: "योगदान",
        one: "{n} योगदान",
        many: "{n} योगदान",
        months: [
            "जन॰",
            "फ़र॰",
            "मार्च",
            "अप्रैल",
            "मई",
            "जून",
            "जुल॰",
            "अग॰",
            "सित॰",
            "अक्तू॰",
            "नव॰",
            "दिस॰",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: ',',
    },
    GraphLocale {
        id: "es",
        tag: "es",
        title: "Gráfico de contribuciones de {name}",
        days: "Días",
        contributions: "Contribuciones",
        one: "{n} contribución",
        many: "{n} contribuciones",
        months: [
            "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sept", "oct", "nov", "dic",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: '.',
    },
    GraphLocale {
        id: "fr",
        tag: "fr",
        title: "Graphique des contributions de {name}",
        days: "Jours",
        contributions: "Contributions",
        one: "{n} contribution",
        many: "{n} contributions",
        months: [
            "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.",
            "nov.", "déc.",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: '\u{202f}',
    },
    GraphLocale {
        id: "de",
        tag: "de",
        title: "Beitragsdiagramm von {name}",
        days: "Tage",
        contributions: "Beiträge",
        one: "{n} Beitrag",
        many: "{n} Beiträge",
        months: [
            "Jan.", "Feb.", "März", "Apr.", "Mai", "Juni", "Juli", "Aug.", "Sept.", "Okt.", "Nov.",
            "Dez.",
        ],
        date: "{d}. {mon}",
        date_with_year: "{d}. {mon} '{yy}",
        thousands: '.',
    },
    GraphLocale {
        id: "pt-br",
        tag: "pt-BR",
        title: "Gráfico de contribuições de {name}",
        days: "Dias",
        contributions: "Contribuições",
        one: "{n} contribuição",
        many: "{n} contribuições",
        months: [
            "jan.", "fev.", "mar.", "abr.", "mai.", "jun.", "jul.", "ago.", "set.", "out.", "nov.",
            "dez.",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: '.',
    },
    GraphLocale {
        id: "it",
        tag: "it",
        title: "Grafico dei contributi di {name}",
        days: "Giorni",
        contributions: "Contributi",
        one: "{n} contributo",
        many: "{n} contributi",
        months: [
            "gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: '.',
    },
    GraphLocale {
        id: "ru",
        tag: "ru",
        title: "График вкладов: {name}",
        days: "Дни",
        contributions: "Вклады",
        one: "Вклады: {n}",
        many: "Вклады: {n}",
        months: [
            "янв.",
            "февр.",
            "мар.",
            "апр.",
            "мая",
            "июн.",
            "июл.",
            "авг.",
            "сент.",
            "окт.",
            "нояб.",
            "дек.",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: '\u{a0}',
    },
    GraphLocale {
        id: "ja",
        tag: "ja",
        title: "{name}のコントリビューショングラフ",
        days: "日付",
        contributions: "コントリビューション",
        one: "{n}件のコントリビューション",
        many: "{n}件のコントリビューション",
        months: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        ],
        date: "{m}月{d}日",
        date_with_year: "{y}年{m}月{d}日",
        thousands: ',',
    },
    GraphLocale {
        id: "kr",
        tag: "ko",
        title: "{name}의 기여 그래프",
        days: "날짜",
        contributions: "기여",
        one: "기여 {n}건",
        many: "기여 {n}건",
        months: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        ],
        date: "{m}월 {d}일",
        date_with_year: "{y}년 {m}월 {d}일",
        thousands: ',',
    },
    GraphLocale {
        id: "cn",
        tag: "zh-CN",
        title: "{name}的贡献图",
        days: "日期",
        contributions: "贡献",
        one: "{n} 次贡献",
        many: "{n} 次贡献",
        months: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        ],
        date: "{m}月{d}日",
        date_with_year: "{y}年{m}月{d}日",
        thousands: ',',
    },
    GraphLocale {
        id: "zh-tw",
        tag: "zh-TW",
        title: "{name}的貢獻圖",
        days: "日期",
        contributions: "貢獻",
        one: "{n} 次貢獻",
        many: "{n} 次貢獻",
        months: [
            "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
        ],
        date: "{m}月{d}日",
        date_with_year: "{y}年{m}月{d}日",
        thousands: ',',
    },
    GraphLocale {
        id: "ar",
        tag: "ar",
        title: "مخطط مساهمات {name}",
        days: "الأيام",
        contributions: "المساهمات",
        one: "المساهمات: {n}",
        many: "المساهمات: {n}",
        months: [
            "يناير",
            "فبراير",
            "مارس",
            "أبريل",
            "مايو",
            "يونيو",
            "يوليو",
            "أغسطس",
            "سبتمبر",
            "أكتوبر",
            "نوفمبر",
            "ديسمبر",
        ],
        date: "{d} {mon}",
        date_with_year: "{d} {mon} '{yy}",
        thousands: ',',
    },
];

impl GraphLocale {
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
    pub(super) fn isolate(&self, text: String) -> String {
        if self.id == "ar" {
            format!("\u{2067}{text}\u{2069}")
        } else {
            text
        }
    }

    pub(super) fn title(&self, name: &str) -> String {
        let name = if self.id == "ar" {
            format!("\u{2068}{name}\u{2069}")
        } else {
            name.to_owned()
        };
        self.isolate(self.title.replace("{name}", &name))
    }

    /// `520 contributions`, with the thousands grouped.
    pub(super) fn count(&self, total: u64) -> String {
        let digits = total.to_string();
        let mut grouped = String::new();
        for (index, digit) in digits.chars().enumerate() {
            if index > 0 && (digits.len() - index).is_multiple_of(3) {
                grouped.push(self.thousands);
            }
            grouped.push(digit);
        }
        // French also uses the singular for zero.
        let singular = total == 1 || (total == 0 && self.id == "fr");
        let pattern = if singular { self.one } else { self.many };
        pattern.replace("{n}", &grouped)
    }

    pub(super) fn date(&self, date: NaiveDate, with_year: bool) -> String {
        let pattern = if with_year {
            self.date_with_year
        } else {
            self.date
        };
        pattern
            .replace("{mon}", self.months[date.month0() as usize])
            .replace("{m}", &date.month().to_string())
            .replace("{d}", &date.day().to_string())
            .replace("{yy}", &format!("{:02}", date.year() % 100))
            .replace("{y}", &date.year().to_string())
    }
}
