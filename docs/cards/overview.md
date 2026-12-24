# Overview card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: overview` is a snapshot of a repository's vital signs.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../assets/overview-nord.svg">
  <img alt="Overview card" src="../assets/overview-light.svg">
</picture>

## What it shows

Stars, forks, open issues, watchers, license, main language, last push, latest release and the repository description.

## Usage

A workflow with every option of this card, one step each, is in [examples/overview.yml](../../examples/overview.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    repo: owner/name
    card: overview
    theme: nord
    filename: overview.svg
```

## Advanced colors

`style_options` (a query string, or URL parameters on the server) sets the background and the color of single parts: `bg_color` (hex, `transparent` or a gradient such as `35,4158d0,c850c0`), `border_color`, `panel_color`, `title_color`, `text_color`, `muted_color`, `primary_color`, `secondary_color` and `tertiary_color`. See [Advanced colors](../themes-and-colors.md#advanced-colors). The web page has the same options in its Advanced section.

```yaml
    style_options: bg_color=35,4158d0,c850c0&title_color=ffffff
```

## Notes

- Uses **2** API requests, so it works well without a token on a single public repository.
- `period` has no effect on this card.
- The SVG contains the repository description, license and latest release tag. If the repository is private and you commit the SVG to a public place, those details become public. See [Tokens and privacy](../tokens.md#what-ends-up-in-the-svg).

## Language

`locale=` translates the card's labels. Add it to the card URL on the server, or to `style_options` in the Action. The default is `en`. The server lists the 64 translated codes at `/locales?card=overview`. Codes work as on [Locales](locales.md). Other language codes are drawn in English. Numbers, names and repository text stay as they are.

Translated cards show the date of the last push (`2026-11-03`) instead of "3 days ago".

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /overview?repo=owner/name` | The card as SVG. | No |
| `GET /overview?repo=owner/name&format=json` | The data the card is drawn from. | Yes |
| `GET /options?card=overview` | Every option of the card. | Yes |
| `GET /options?card=overview&option=OPTION` | One option, such as `theme` or `locale`. | Yes |
| `GET /themes?card=overview` | Every theme with its colors. | No |
| `GET /locales?card=overview` | Every translated language. | No |
| `GET /overview` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=overview&option=theme"
```

`format=json` (made-up numbers):

```json
{"repository":"octocat/hello","generated_at":"2026-12-24T06:26:32Z","description":"Demo repo","stars":120,"forks":14,"open_issues":3,"watchers":9,"license":"MIT","language":"Rust","pushed_at":"2026-01-02T00:00:00Z","latest_release":"v1.2.3"}
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
