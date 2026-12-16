# Locales

[← Back to README](../../README.md) · [All docs](../README.md)

`locale=` sets the language of the [graph](graph.md), [languages](languages.md), [activity](activity.md), [overview](overview.md), [contributors](contributors.md), [streak](streak.md), [stats](stats.md), [trophy](trophy.md), [pin](pin.md) and [gist](gist.md) cards. All ten support the same 64 languages. The default is `en`.

## Usage

On the server, add it to the card URL:

```text
/graph?username=octocat&locale=hi
/languages?repo=owner/name&locale=ja
```

In the GitHub Action, put it in the card's options:

```yaml
- uses: spatelpatidar/repobeats@main # needs a release that includes `locale`
  with:
    card: graph
    user: octocat
    graph_options: locale=de
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: graph.svg
```

For the languages card, use `card: languages` and `languages_options: locale=de`.

## What gets translated

| Card | Translated | Stays as it is |
| --- | --- | --- |
| Graph | Title, axis titles, summary row, dates | Your name, `custom_title`, error messages |
| Languages | Title, "no data" line, screen reader description | Programming language names, `custom_title`, error messages |
| Activity | Header, chart titles, legends, "last N days" | Contributor names, numbers, error messages |
| Overview | Tile labels, "none" | Repository name, description, language, license |
| Contributors | Title, summary line, "no activity" line | Contributor names, numbers |
| Streak | Labels, dates, excluded days note | User name |
| Stats | Title, row labels | User name, numbers |
| Trophy | Trophy names, a level word per rank | Scores, rank letters |
| Pin | Template and Archived badges, "no description", screen reader labels | Repository name, description, language name |
| Gist | "No description", screen reader labels | Gist name, description, language name |

Translated cards use the digits 0 to 9.

## Supported languages

| Code | Language | Own name | Also accepted |
| --- | --- | --- | --- |
| `en` | English | English |  |
| `hi` | Hindi | हिन्दी |  |
| `es` | Spanish | Español |  |
| `fr` | French | Français |  |
| `de` | German | Deutsch |  |
| `pt-br` | Portuguese (Brazil) | Português (Brasil) | `pt_BR` |
| `it` | Italian | Italiano |  |
| `ru` | Russian | Русский |  |
| `ja` | Japanese | 日本語 |  |
| `kr` | Korean | 한국어 | `ko` |
| `cn` | Chinese (Simplified) | 简体中文 | `zh`, `zh-cn`, `zh_Hans` |
| `zh-tw` | Chinese (Traditional) | 繁體中文 | `zh-hk`, `zh_Hant` |
| `ar` | Arabic | العربية |  |
| `nl` | Dutch | Nederlands |  |
| `sv` | Swedish | Svenska |  |
| `no` | Norwegian | Norsk | `nb` |
| `da` | Danish | Dansk |  |
| `fi` | Finnish | Suomi |  |
| `pl` | Polish | Polski |  |
| `ro` | Romanian | Română |  |
| `el` | Greek | Ελληνικά |  |
| `tr` | Turkish | Türkçe |  |
| `uk` | Ukrainian | Українська |  |
| `vi` | Vietnamese | Tiếng Việt |  |
| `th` | Thai | ไทย |  |
| `he` | Hebrew | עברית |  |
| `fa` | Persian | فارسی |  |
| `hu` | Hungarian | Magyar |  |
| `ca` | Catalan | Català |  |
| `bg` | Bulgarian | Български |  |
| `et` | Estonian | Eesti |  |
| `sw` | Swahili | Kiswahili |  |
| `sr` | Serbian (Cyrillic) | Српски | `sr_Cyrl` |
| `sr-latn` | Serbian (Latin) | Srpski | `sr_Latn` |
| `id` | Indonesian | Bahasa Indonesia |  |
| `ms` | Malay | Bahasa Melayu | `ms_ID` |
| `fil` | Filipino | Filipino | `tl`, `fil_PH` |
| `pt` | Portuguese | Português |  |
| `bn` | Bengali | বাংলা |  |
| `gu` | Gujarati | ગુજરાતી |  |
| `mr` | Marathi | मराठी |  |
| `pa` | Punjabi | ਪੰਜਾਬੀ |  |
| `ta` | Tamil | தமிழ் |  |
| `te` | Telugu | తెలుగు |  |
| `kn` | Kannada | ಕನ್ನಡ |  |
| `ml` | Malayalam | മലയാളം | `mal` |
| `ne` | Nepali | नेपाली |  |
| `ur` | Urdu | اردو | `ur_PK` |
| `am` | Amharic | አማርኛ |  |
| `as` | Assamese | অসমীয়া |  |
| `bho` | Bhojpuri | भोजपुरी |  |
| `ceb` | Cebuano | Cebuano |  |
| `jv` | Javanese | Basa Jawa |  |
| `kk` | Kazakh | Қазақ тілі |  |
| `mai` | Maithili | मैथिली |  |
| `my` | Burmese | မြန်မာ |  |
| `ps` | Pashto | پښتو |  |
| `sd` | Sindhi | سنڌي | `sd_PK` |
| `su` | Sundanese | Basa Sunda |  |
| `yo` | Yoruba | Èdè Yorùbá |  |
| `mi` | Maori | Māori |  |
| `ht` | Haitian Creole | Kreyòl ayisyen |  |
| `hy` | Armenian | Հայերեն |  |
| `rw` | Kinyarwanda | Ikinyarwanda |  |

## Codes

- Case does not matter, and `_` works like `-`.
- A region such as `de-AT` uses its language (`de`).
- Other ISO 639 codes, such as `af`, are accepted and drawn in English.
- A value that is not a language code returns an error.

## Right to left

`ar`, `fa`, `he`, `ps`, `sd` and `ur` text reads right to left. The card layout is not mirrored.

## API

`GET /locales?card=graph`, `languages`, `activity`, `overview`, `contributors`, `streak`, `stats`, `trophy`, `pin` or `gist` returns the list the web pages use for their Language dropdown. Without `card`, it returns the graph list.

```json
[
  { "id": "en", "name": "English" },
  { "id": "hi", "name": "हिन्दी" }
]
```

## Add or fix a translation

Each card keeps its own words:

- `src/card/graph/locale.rs`
- `src/card/languages/locale.rs`
- `src/card/activity/locale.rs`
- `src/card/overview/locale.rs`
- `src/card/contributors/locale.rs`
- `src/card/streak/locale.rs`
- `src/card/stats/locale.rs`
- `src/card/trophy/locale.rs`
- `src/card/pin/locale.rs`
- `src/card/gist/locale.rs`

Add or edit one entry in all ten files, then add the code to `IDS` in `tests/locale.rs` and to the table above. The web dropdowns and `/locales` pick it up without other changes.

Translations need checks by native speakers, especially `am`, `as`, `bho`, `ceb`, `jv`, `kk`, `mai`, `my`, `ps`, `sd`, `su`, `yo`, `mi`, `ht`, `hy` and `rw`.