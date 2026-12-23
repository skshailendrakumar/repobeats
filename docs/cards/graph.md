# Contribution graph card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: graph` draws the contribution graph of a **GitHub profile**, in the style of [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/graph-dracula.svg">
  <img alt="Contribution graph card" src="../assets/graph-light.svg">
</picture>

<sub>Illustrative sample drawn from made-up data, not a real profile.</sub>

One point is one day. Its value is the number on that day of the user's contribution calendar (commits, issues, pull requests and reviews, the same numbers as the green squares on the profile). It needs only a username, not a repository.

## Usage

A workflow with every option of this card, one step each, is in [examples/graph.yml](../../examples/graph.yml). Copy the steps you need.

Set `user` and put the options in `graph_options` as a query string. A token is required, see [Tokens](../tokens.md).

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: graph
    user: spatelpatidar
    theme: radical
    graph_options: days=31&area=true&line=ff79c6&point=ffb86c
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: graph.svg
```

If `user` is empty, the owner of the repository the workflow runs in is used. Only public contributions are counted, unless the token belongs to that user and they allow private ones on their profile.

To serve the graph over HTTP and embed a URL instead, see [Graph server](../graph-server.md).

## Parameters

| Parameter | Default | Notes |
| --- | --- | --- |
| `locale` | `en` | Language of the title, axis titles, summary row and dates. The server lists the translated ones at `/locales?card=graph`. Translated: `en`, `hi`, `es`, `fr`, `de`, `pt-br`, `it`, `ru`, `ja`, `kr`, `cn`, `zh-tw`, `ar`, `nl`, `sv`, `no`, `da`, `fi`, `pl`, `ro`, `el`, `tr`, `uk`, `vi`, `th`, `he`, `fa`, `hu`, `ca`, `bg`, `et`, `sw`, `sr`, `sr-latn`, `id`, `ms`, `fil`, `pt`, `bn`, `gu`, `mr`, `pa`, `ta`, `te`, `kn`, `ml`, `ne`, `ur`, `am`, `as`, `bho`, `ceb`, `jv`, `kk`, `mai`, `my`, `ps`, `sd`, `su`, `yo`, `mi`, `ht`, `hy`, `rw`. `_` works like `-` (`pt_BR`, `zh_Hans`), and a region such as `de-AT` uses its language. Other ISO 639 codes are accepted and drawn in English, dates and numbers included. Case does not matter. A `custom_title` is drawn as given. Error messages stay in English. |
| `days` | `31` | Whole number, 1 to 365, ending today (UTC). |
| `from`, `to` | | `YYYY-MM-DD`, inclusive, both required. Replace `days`. Must fall inside the last 365 days. |
| `area` | `false` | Fill under the line. |
| `grid` | `true` | Grid lines. The zero line stays. |
| `smooth` | `true` | Curved line. `false` gives straight segments. |
| `hide_title` | `false` | Remove the title row. |
| `custom_title` | `Name's Contribution Graph` | Up to 64 characters, longer is cut. The name is the profile name, else the username. |
| `labels` | `auto` | How days are written under the x axis: `auto` (the day of the month, like github-readme-activity-graph), `date` (`Nov 9`), `number` (`14`, `15`), `sideways` (dates written sideways) or `none`. Every style labels every day, so long ranges run together. |
| `hide_axis_titles` | `false` | Remove the "Days" and "Contributions" axis titles. |
| `hide_summary` | `false` | Remove the summary row at the top right, for example `520 contributions · Aug 23 – Nov 20` (the total and the date range of the plotted days). |
| `hide_border` | `false` | No border. |
| `radius` | `0` | Corner radius, 0 to 16 (larger values are set to 16). |
| `height` | `420` | 200 to 600 (out-of-range values are clamped). The width follows `size`. |
| `bg_color` | theme | Hex code with or without `#`, `transparent`, or a gradient `angle,hex,hex[,hex[,hex]]` such as `35,4158d0,c850c0`. |
| `border_color`, `color`, `title_color`, `line`, `point`, `area_color` | theme | Hex codes. `color` is the text color. |

## Rules

- Booleans accept `true`/`false`, `on`/`off`, `yes`/`no`, `1`/`0`. Invalid values are an error, not silently ignored.
- Parameters this card does not know are ignored, so `&v=2` works as a cache buster.
- The graph also takes the usual `size` and `animate` options (on the server they are query parameters too).
- `theme` is read from the graph's own theme list (`GRAPH_THEMES`). No other card reads this list, and a theme added to another card's list does not appear on the graph.
- The `colors` list is **not** used by this card. Use the per-part parameters above.
- Parameter names follow github-readme-activity-graph where they exist (`username`, `days`, `custom_title`, `hide_title`, `hide_axis_titles`, `hide_border`, `bg_color`, `color`, `line`, `point`, `area_color`, `area`, `radius`, `height`).
- Graph themes: the themes of [github-readme-activity-graph](https://github.com/Ashutosh00710/github-readme-activity-graph) (`github` is the default, then `github-light`, `github-compact`, `github-dark`, `github-dark-dimmed`, `gruvbox`, `gotham`, `rogue`, `xcode`, `radical`, `coral`, `react`, `react-dark`, `lucent`, `chartreuse-dark`, `minimal`, `material-palenight`, `green`, `noctis-minimus`, `one-dark`, `monokai`, `elegant`, `aqua`, `synthwave-84`, `merko`, `vue`, `tokyo-day`, `high-contrast`, `cobalt`, `material`, `nightowl`, `modern-lilac`, `arctic` and `espresso`). To add one, add an entry to `GRAPH_THEMES` in `src/card/graph/theme.rs`. See [Themes and colors](../themes-and-colors.md).

## API

Every address the server has for the graph. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /graph?username=NAME` | The card as SVG. Takes the parameters above. | No |
| `GET /graph?username=NAME&format=json` | The days the card would draw. | Yes |
| `GET /options?card=graph` | Every option of the graph. | Yes |
| `GET /options?card=graph&option=OPTION` | One option. | Yes |
| `GET /api/calendar?user=NAME` | The contributions of the last year. | Yes |
| `GET /themes?card=graph` | Every theme with its colors. | No |
| `GET /locales?card=graph` | Every translated language. | No |
| `GET /` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`). How to create keys, and the rate limit, are in [API access](../graph-server.md#api-access).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=graph&option=theme"
```

### Options

`/options?card=graph` answers `{"card": "graph", "options": [...]}`. With `option=`, it answers only that option. `OPTION` is any name from the list, such as `theme`, `locale`, `days`, `labels` or `area`.

`option=theme`, each theme with its colors (shortened):

```json
{
  "card": "graph",
  "option": "theme",
  "type": "enum",
  "default": "default",
  "values": [
    {
      "id": "github",
      "name": "GitHub",
      "bg_color": "#293036",
      "border_color": "#ffffff",
      "color": "#ffffff",
      "title_color": "#ffffff",
      "line": "#9ecbff",
      "point": "#f97583",
      "area_color": "#9ecbff"
    }
  ]
}
```

`option=locale` (shortened):

```json
{
  "card": "graph",
  "option": "locale",
  "type": "enum",
  "default": "en",
  "values": [
    { "id": "en", "label": "English" },
    { "id": "hi", "label": "हिन्दी" }
  ]
}
```

A number option such as `option=days`:

```json
{ "card": "graph", "option": "days", "type": "integer", "default": 31, "min": 1, "max": 365, "out_of_range": "error" }
```

### Contribution data

`/graph?username=octocat&format=json&days=3` (made-up numbers):

```json
{
  "user": "octocat",
  "name": "Octo",
  "from": "2026-12-21",
  "to": "2026-12-23",
  "total": 3,
  "days": [
    { "date": "2026-12-21", "count": 2 },
    { "date": "2026-12-22", "count": 1 },
    { "date": "2026-12-23", "count": 0 }
  ]
}
```

`/api/calendar?user=octocat` answers in the same shape, for the last year.

### Errors

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.

## API cost

One GraphQL request for the user. It needs a token because GitHub's GraphQL API refuses anonymous requests.
