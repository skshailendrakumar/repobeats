# Activity card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: activity` is the default card. It shows how busy a repository has been over a period and how that compares with the period before it.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/activity-dark.svg">
  <img alt="Activity card" src="../assets/activity-light.svg">
</picture>

## What it shows

- Contributions header with a day strip
- Issue ratio and pull requests opened
- Pushes
- Charts for issues, pull requests and pushes
- The five most active contributors, as a heat row
- The change against the previous period of the same length

## Usage

A workflow with every option of this card, one step each, is in [examples/activity.yml](../../examples/activity.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    repo: owner/name
    card: activity
    period: 30
    theme: dracula
    filename: activity.svg
```

## Options that matter here

| Option | Notes |
| --- | --- |
| `period` | `7`, `14`, `30`, `90`, `180` or `365` days. Default `30`. |
| `theme` / `colors` | See [Themes and colors](../themes-and-colors.md). |
| `size` | `small` (610px), `medium` (814px), `large` (1221px). |
| `animate` | See [Animation](../animation.md). |
| `max_pages` | Raise it on busy repositories. See [Inputs](../inputs.md). |

## API cost

The card reads commits and issues for the last 730 days (two 365-day windows, so any period can be compared with the one before it), paged at 100 items per request. On busy repositories, pass a token and raise `max_pages` if the step reports a pagination error. See [Tokens](../tokens.md).

## All themes

This card is the one used to show every theme: see the gallery in [Themes and colors](../themes-and-colors.md#theme-gallery).

## Advanced colors

`style_options` (a query string, or URL parameters on the server) sets the background and the color of single parts: `bg_color` (hex, `transparent` or a gradient such as `35,4158d0,c850c0`), `border_color`, `panel_color`, `title_color`, `text_color`, `muted_color`, `primary_color`, `secondary_color` and `tertiary_color`. See [Advanced colors](../themes-and-colors.md#advanced-colors). The web page has the same options in its Advanced section.

```yaml
    style_options: bg_color=35,4158d0,c850c0&title_color=ffffff
```

## Language

`locale=` translates the card's labels. Add it to the card URL on the server, or to `style_options` in the Action. The default is `en`. The server lists the 64 translated codes at `/locales?card=activity`. Codes work as on [Locales](locales.md). Other language codes are drawn in English. Numbers, names and repository text stay as they are.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /activity?repo=owner/name` | The card as SVG. | No |
| `GET /activity?repo=owner/name&format=json` | The data the card is drawn from. | Yes |
| `GET /options?card=activity` | Every option of the card. | Yes |
| `GET /options?card=activity&option=OPTION` | One option, such as `theme`, `locale` or `period`. | Yes |
| `GET /themes?card=activity` | Every theme with its colors. | No |
| `GET /locales?card=activity` | Every translated language. | No |
| `GET /activity` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=activity&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
